use std::collections::HashMap;
use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection, parse_uri};

pub struct SpringBootParser;

impl ConfigParser for SpringBootParser {
    fn name(&self) -> &str { "spring-boot" }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name.starts_with("application")
            && (name.ends_with(".properties") || name.ends_with(".yml") || name.ends_with(".yaml"))
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let source = path.to_string_lossy().to_string();
        let env = spring_env_from_filename(name);

        if name.ends_with(".properties") {
            parse_properties(content, &source, &env)
        } else {
            parse_yaml(content, &source, &env)
        }
    }
}

fn spring_env_from_filename(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("application-") {
        let env = rest.strip_suffix(".yml")
            .or_else(|| rest.strip_suffix(".yaml"))
            .or_else(|| rest.strip_suffix(".properties"))
            .unwrap_or(rest);
        return env.to_string();
    }
    "default".to_string()
}

fn parse_properties(content: &str, source: &str, env: &str) -> Result<Vec<DetectedConnection>, String> {
    let mut props = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            props.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    extract_spring_connections(&props, source, env)
}

fn parse_yaml(content: &str, source: &str, env: &str) -> Result<Vec<DetectedConnection>, String> {
    let doc: serde_yaml::Value = serde_yaml::from_str(content)
        .map_err(|e| format!("YAML parse error: {}", e))?;
    let mut props = HashMap::new();
    flatten_yaml(&doc, String::new(), &mut props);
    extract_spring_connections(&props, source, env)
}

fn flatten_yaml(value: &serde_yaml::Value, prefix: String, out: &mut HashMap<String, String>) {
    match value {
        serde_yaml::Value::Mapping(map) => {
            for (k, v) in map {
                let key = k.as_str().unwrap_or("").to_string();
                let new_prefix = if prefix.is_empty() { key } else { format!("{}.{}", prefix, key) };
                flatten_yaml(v, new_prefix, out);
            }
        }
        serde_yaml::Value::String(s) => { out.insert(prefix, s.clone()); }
        serde_yaml::Value::Number(n) => { out.insert(prefix, n.to_string()); }
        serde_yaml::Value::Bool(b) => { out.insert(prefix, b.to_string()); }
        _ => {}
    }
}

fn extract_spring_connections(
    props: &HashMap<String, String>,
    source: &str,
    env: &str,
) -> Result<Vec<DetectedConnection>, String> {
    let mut connections = Vec::new();

    // spring.datasource.url - JDBC URL
    if let Some(jdbc_url) = props.get("spring.datasource.url") {
        let url = jdbc_url.strip_prefix("jdbc:").unwrap_or(jdbc_url);

        if let Some(components) = parse_uri(url) {
            let username = props.get("spring.datasource.username").cloned()
                .or(components.username);
            let password = props.get("spring.datasource.password").cloned()
                .or(components.password);

            let mut conn = DetectedConnection {
                name: "datasource (spring)".to_string(),
                connection_type: components.connection_type,
                host: components.host,
                port: components.port,
                database: components.database,
                username,
                password,
                uri: Some(jdbc_url.clone()),
                source_file: source.to_string(),
                environment: env.to_string(),
                confidence: 0,
                cloud_service: None,
                extra: serde_json::json!({"framework": "spring_boot"}),
            };
            conn.calculate_confidence();
            connections.push(conn);
        } else {
            // Try to detect type from URL prefix
            let conn_type = if url.starts_with("postgresql:") || url.starts_with("postgres:") {
                Some(ConnectionType::Postgres)
            } else if url.starts_with("mysql:") {
                Some(ConnectionType::MySQL)
            } else if url.starts_with("mongodb:") {
                Some(ConnectionType::MongoDB)
            } else {
                None
            };

            if let Some(ct) = conn_type {
                let mut conn = DetectedConnection {
                    name: "datasource (spring)".to_string(),
                    connection_type: ct,
                    host: None,
                    port: None,
                    database: None,
                    username: props.get("spring.datasource.username").cloned(),
                    password: props.get("spring.datasource.password").cloned(),
                    uri: Some(jdbc_url.clone()),
                    source_file: source.to_string(),
                    environment: env.to_string(),
                    confidence: 0,
                    cloud_service: None,
                    extra: serde_json::json!({"framework": "spring_boot"}),
                };
                conn.calculate_confidence();
                connections.push(conn);
            }
        }
    }

    // spring.redis
    let redis_host = props.get("spring.redis.host")
        .or_else(|| props.get("spring.data.redis.host"));
    if let Some(host) = redis_host {
        let port = props.get("spring.redis.port")
            .or_else(|| props.get("spring.data.redis.port"))
            .and_then(|p| p.parse::<u16>().ok())
            .or(Some(6379));
        let password = props.get("spring.redis.password")
            .or_else(|| props.get("spring.data.redis.password"))
            .cloned();

        let mut conn = DetectedConnection {
            name: "redis (spring)".to_string(),
            connection_type: ConnectionType::Redis,
            host: Some(host.clone()),
            port,
            database: None,
            username: None,
            password,
            uri: None,
            source_file: source.to_string(),
            environment: env.to_string(),
            confidence: 0,
            cloud_service: None,
            extra: serde_json::json!({"framework": "spring_boot"}),
        };
        conn.calculate_confidence();
        connections.push(conn);
    }

    // spring.data.mongodb.uri
    if let Some(mongo_uri) = props.get("spring.data.mongodb.uri") {
        if let Some(components) = parse_uri(mongo_uri) {
            let mut conn = DetectedConnection {
                name: "mongodb (spring)".to_string(),
                connection_type: ConnectionType::MongoDB,
                host: components.host,
                port: components.port,
                database: components.database,
                username: components.username,
                password: components.password,
                uri: Some(mongo_uri.clone()),
                source_file: source.to_string(),
                environment: env.to_string(),
                confidence: 0,
                cloud_service: None,
                extra: serde_json::json!({"framework": "spring_boot"}),
            };
            conn.calculate_confidence();
            connections.push(conn);
        }
    }

    Ok(connections)
}
