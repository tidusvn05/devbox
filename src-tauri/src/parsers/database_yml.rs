use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection};

pub struct DatabaseYmlParser;

impl ConfigParser for DatabaseYmlParser {
    fn name(&self) -> &str { "database-yml" }

    fn can_parse(&self, path: &Path) -> bool {
        // Match config/database.yml or config/database.yaml
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        (name == "database.yml" || name == "database.yaml")
            && path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("config")
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let doc: serde_yaml::Value = serde_yaml::from_str(content)
            .map_err(|e| format!("YAML parse error: {}", e))?;
        let source = path.to_string_lossy().to_string();
        let mut connections = Vec::new();

        let mapping = match doc.as_mapping() {
            Some(m) => m,
            None => return Ok(connections),
        };

        for (env_key, config) in mapping {
            let env_name = env_key.as_str().unwrap_or("unknown");
            let config = match config.as_mapping() {
                Some(c) => c,
                None => continue,
            };

            let adapter = config.iter()
                .find(|(k, _)| k.as_str() == Some("adapter"))
                .and_then(|(_, v)| v.as_str());

            let conn_type = match adapter {
                Some("postgresql") | Some("postgres") | Some("postgis") => ConnectionType::Postgres,
                Some("mysql2") | Some("mysql") => ConnectionType::MySQL,
                Some("sqlite3") | Some("sqlite") => ConnectionType::SQLite,
                _ => continue,
            };

            let url = get_string(config, "url");
            let has_erb = url.as_ref().map_or(false, |u| u.contains("<%"));

            let host = get_string(config, "host");
            let port = config.iter()
                .find(|(k, _)| k.as_str() == Some("port"))
                .and_then(|(_, v)| {
                    v.as_u64().map(|n| n as u16)
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                });
            let database = get_string(config, "database");
            let username = get_string(config, "username");
            let password = get_string(config, "password");

            let mut conn = DetectedConnection {
                name: format!("{} (rails)", env_name),
                connection_type: conn_type,
                host,
                port,
                database,
                username,
                password,
                uri: if has_erb { None } else { url },
                source_file: source.clone(),
                environment: env_name.to_string(),
                confidence: 0,
                cloud_service: None,
                extra: serde_json::json!({
                    "framework": "rails",
                    "has_erb": has_erb,
                }),
            };
            conn.calculate_confidence();
            if has_erb {
                conn.confidence = conn.confidence.saturating_sub(20).max(30);
            }
            connections.push(conn);
        }

        Ok(connections)
    }
}

fn get_string(mapping: &serde_yaml::Mapping, key: &str) -> Option<String> {
    mapping.iter()
        .find(|(k, _)| k.as_str() == Some(key))
        .and_then(|(_, v)| match v {
            serde_yaml::Value::String(s) => {
                if s.contains("<%") { None } else { Some(s.clone()) }
            }
            serde_yaml::Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
}
