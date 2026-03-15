use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection, parse_uri};

pub struct DotNetConfigParser;

impl ConfigParser for DotNetConfigParser {
    fn name(&self) -> &str { "dotnet-config" }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name.starts_with("appsettings") && name.ends_with(".json")
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let doc: serde_json::Value = serde_json::from_str(content)
            .map_err(|e| format!("JSON parse error: {}", e))?;
        let source = path.to_string_lossy().to_string();
        let env = dotnet_env_from_filename(path);
        let mut connections = Vec::new();

        let conn_strings = doc.get("ConnectionStrings")
            .and_then(|v| v.as_object());

        let Some(conn_strings) = conn_strings else {
            return Ok(connections);
        };

        for (name, value) in conn_strings {
            let conn_str = match value.as_str() {
                Some(s) => s,
                None => continue,
            };

            if let Some(mut conn) = parse_connection_string(conn_str, name, &source, &env) {
                conn.calculate_confidence();
                connections.push(conn);
            }
        }

        Ok(connections)
    }
}

fn dotnet_env_from_filename(path: &Path) -> String {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == "appsettings.json" {
        return "default".to_string();
    }
    if let Some(rest) = name.strip_prefix("appsettings.") {
        let env = rest.strip_suffix(".json").unwrap_or(rest);
        return env.to_lowercase();
    }
    "default".to_string()
}

fn parse_connection_string(conn_str: &str, name: &str, source: &str, env: &str) -> Option<DetectedConnection> {
    // Try ADO.NET format: Key=Value;Key=Value
    if conn_str.contains('=') && conn_str.contains(';') {
        return parse_ado_net(conn_str, name, source, env);
    }

    // Try simple host:port (Redis)
    if let Some((host, port_str)) = conn_str.split_once(':') {
        if let Ok(port) = port_str.trim().parse::<u16>() {
            return Some(DetectedConnection {
                name: format!("{} (dotnet)", name),
                connection_type: ConnectionType::Redis,
                host: Some(host.to_string()),
                port: Some(port),
                database: None,
                username: None,
                password: None,
                uri: None,
                source_file: source.to_string(),
                environment: env.to_string(),
                confidence: 50,
                cloud_service: None,
                extra: serde_json::json!({"framework": "dotnet"}),
            });
        }
    }

    // Try URI format
    if let Some(components) = parse_uri(conn_str) {
        return Some(DetectedConnection {
            name: format!("{} (dotnet)", name),
            connection_type: components.connection_type,
            host: components.host,
            port: components.port,
            database: components.database,
            username: components.username,
            password: components.password,
            uri: Some(conn_str.to_string()),
            source_file: source.to_string(),
            environment: env.to_string(),
            confidence: 0,
            cloud_service: None,
            extra: serde_json::json!({"framework": "dotnet"}),
        });
    }

    None
}

fn parse_ado_net(conn_str: &str, name: &str, source: &str, env: &str) -> Option<DetectedConnection> {
    let mut host = None;
    let mut port = None;
    let mut database = None;
    let mut username = None;
    let mut password = None;
    let mut conn_type = None;

    for part in conn_str.split(';') {
        let part = part.trim();
        if part.is_empty() { continue; }

        let (key, value) = match part.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => continue,
        };

        let key_lower = key.to_lowercase();
        match key_lower.as_str() {
            "host" | "server" | "data source" | "addr" | "address" => {
                if let Some((h, p)) = value.split_once(',') {
                    host = Some(h.to_string());
                    port = p.parse().ok();
                    conn_type = Some(ConnectionType::MySQL);
                } else if let Some((h, _instance)) = value.split_once('\\') {
                    host = Some(h.to_string());
                } else {
                    host = Some(value.to_string());
                }
            }
            "port" => { port = value.parse().ok(); }
            "database" | "initial catalog" => { database = Some(value.to_string()); }
            "user id" | "uid" | "username" | "user" => { username = Some(value.to_string()); }
            "password" | "pwd" => { password = Some(value.to_string()); }
            _ => {}
        }
    }

    let detected_type = conn_type.unwrap_or_else(|| {
        let lower = conn_str.to_lowercase();
        if lower.contains("npgsql") || lower.contains("postgres") {
            ConnectionType::Postgres
        } else if lower.contains("mysql") {
            ConnectionType::MySQL
        } else if lower.contains("mongodb") {
            ConnectionType::MongoDB
        } else {
            ConnectionType::Postgres
        }
    });

    Some(DetectedConnection {
        name: format!("{} (dotnet)", name),
        connection_type: detected_type,
        host,
        port,
        database,
        username,
        password,
        uri: None,
        source_file: source.to_string(),
        environment: env.to_string(),
        confidence: 0,
        cloud_service: None,
        extra: serde_json::json!({"framework": "dotnet", "connection_string": conn_str}),
    })
}
