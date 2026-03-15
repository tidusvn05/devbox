use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection, detect_cloud_service, parse_uri};

pub struct WranglerTomlParser;

impl ConfigParser for WranglerTomlParser {
    fn name(&self) -> &str { "wrangler-toml" }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name == "wrangler.toml"
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let doc: toml::Value = toml::from_str(content)
            .map_err(|e| format!("TOML parse error: {}", e))?;
        let source = path.to_string_lossy().to_string();
        let mut connections = Vec::new();

        // Parse [vars] section - default environment
        if let Some(vars) = doc.get("vars").and_then(|v| v.as_table()) {
            connections.extend(parse_vars(vars, &source, "default"));
        }

        // Parse [[d1_databases]]
        if let Some(d1_dbs) = doc.get("d1_databases").and_then(|v| v.as_array()) {
            for db in d1_dbs {
                let db_name = db.get("database_name").and_then(|v| v.as_str()).unwrap_or("d1");
                let binding = db.get("binding").and_then(|v| v.as_str()).unwrap_or("DB");
                let db_id = db.get("database_id").and_then(|v| v.as_str()).unwrap_or("");

                let mut conn = DetectedConnection {
                    name: format!("{} (D1)", db_name),
                    connection_type: ConnectionType::SQLite,
                    host: None,
                    port: None,
                    database: Some(db_name.to_string()),
                    username: None,
                    password: None,
                    uri: None,
                    source_file: source.clone(),
                    environment: "default".to_string(),
                    confidence: 0,
                    cloud_service: Some("Cloudflare D1".to_string()),
                    extra: serde_json::json!({
                        "binding": binding,
                        "database_id": db_id,
                        "platform": "cloudflare",
                    }),
                };
                conn.calculate_confidence();
                connections.push(conn);
            }
        }

        // Parse [[r2_buckets]]
        if let Some(r2_buckets) = doc.get("r2_buckets").and_then(|v| v.as_array()) {
            for bucket in r2_buckets {
                let bucket_name = bucket.get("bucket_name").and_then(|v| v.as_str()).unwrap_or("r2");
                let binding = bucket.get("binding").and_then(|v| v.as_str()).unwrap_or("BUCKET");

                let mut conn = DetectedConnection {
                    name: format!("{} (R2)", bucket_name),
                    connection_type: ConnectionType::S3,
                    host: None,
                    port: None,
                    database: Some(bucket_name.to_string()),
                    username: None,
                    password: None,
                    uri: None,
                    source_file: source.clone(),
                    environment: "default".to_string(),
                    confidence: 0,
                    cloud_service: Some("Cloudflare R2".to_string()),
                    extra: serde_json::json!({
                        "binding": binding,
                        "platform": "cloudflare",
                    }),
                };
                conn.calculate_confidence();
                connections.push(conn);
            }
        }

        // Parse [env.*] sections
        if let Some(envs) = doc.get("env").and_then(|v| v.as_table()) {
            for (env_name, env_config) in envs {
                if let Some(vars) = env_config.get("vars").and_then(|v| v.as_table()) {
                    connections.extend(parse_vars(vars, &source, env_name));
                }
            }
        }

        Ok(connections)
    }
}

fn parse_vars(vars: &toml::map::Map<String, toml::Value>, source: &str, env: &str) -> Vec<DetectedConnection> {
    let mut connections = Vec::new();

    for (key, value) in vars {
        let val_str = match value.as_str() {
            Some(s) => s,
            None => continue,
        };

        if let Some(components) = parse_uri(val_str) {
            let cloud = components.host.as_deref().and_then(detect_cloud_service);
            let mut conn = DetectedConnection {
                name: format!("{} (wrangler)", key.to_lowercase()),
                connection_type: if let Some((_, ct)) = cloud { ct } else { components.connection_type },
                host: components.host.clone(),
                port: components.port,
                database: components.database,
                username: components.username,
                password: components.password,
                uri: Some(val_str.to_string()),
                source_file: source.to_string(),
                environment: env.to_string(),
                confidence: 0,
                cloud_service: cloud.map(|(name, _)| name.to_string()),
                extra: serde_json::json!({"key": key, "platform": "cloudflare"}),
            };
            conn.calculate_confidence();
            conn.confidence = (conn.confidence + 10).min(100);
            connections.push(conn);
        }
    }

    connections
}
