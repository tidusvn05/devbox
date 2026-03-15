use super::{ConfigParser, DetectedConnection, detect_cloud_service, parse_uri};
use crate::models::ConnectionType;
use std::collections::HashMap;
use std::path::Path;

pub struct EnvParser;

impl ConfigParser for EnvParser {
    fn name(&self) -> &str {
        "EnvParser"
    }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name == ".env" || name.starts_with(".env.")
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let pairs = parse_env_content(content);
        let source = path.to_string_lossy().to_string();
        let env = environment_from_filename(path);
        let mut connections = Vec::new();

        for (key, value) in &pairs {
            // Try URI detection first
            if value.contains("://") {
                if let Some(components) = parse_uri(value) {
                    let cloud = components.host.as_deref().and_then(detect_cloud_service);
                    let mut conn = DetectedConnection {
                        name: format_connection_name(key, &components.connection_type),
                        connection_type: if let Some((_, ct)) = cloud { ct } else { components.connection_type },
                        host: components.host.clone(),
                        port: components.port,
                        database: components.database,
                        username: components.username,
                        password: components.password,
                        uri: Some(value.clone()),
                        source_file: source.clone(),
                        environment: env.clone(),
                        confidence: 0,
                        cloud_service: cloud.map(|(name, _)| name.to_string()),
                        extra: serde_json::json!({"key": key}),
                    };
                    conn.calculate_confidence();
                    conn.confidence = (conn.confidence + 10).min(100);
                    connections.push(conn);
                    continue;
                }
            }

            // Try key-name-based detection
            if let Some((conn_type, field)) = detect_from_key_name(key) {
                let mut conn = DetectedConnection {
                    name: format!("{} (from {})", conn_type, key),
                    connection_type: conn_type,
                    host: if field == "host" { Some(value.clone()) } else { None },
                    port: if field == "port" { value.parse().ok() } else { None },
                    database: if field == "database" { Some(value.clone()) } else { None },
                    username: if field == "username" { Some(value.clone()) } else { None },
                    password: if field == "password" { Some(value.clone()) } else { None },
                    uri: None,
                    source_file: source.clone(),
                    environment: env.clone(),
                    confidence: 0,
                    cloud_service: None,
                    extra: serde_json::json!({"key": key, "field": field}),
                };
                conn.calculate_confidence();
                conn.confidence = (conn.confidence + 10).min(100);
                connections.push(conn);
            }
        }

        Ok(connections)
    }
}

/// Parse .env file content into key-value pairs.
/// Supports: quoted values, multiline (backslash continuation), comments, export prefix,
/// inline comments, variable expansion ($VAR and ${VAR}).
pub fn parse_env_content(content: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut vars: HashMap<String, String> = HashMap::new();
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            i += 1;
            continue;
        }

        // Strip 'export ' prefix
        let line = if let Some(stripped) = line.strip_prefix("export ") {
            stripped.trim()
        } else {
            line
        };

        // Find = sign
        let Some(eq_pos) = line.find('=') else {
            i += 1;
            continue;
        };

        let key = line[..eq_pos].trim().to_string();
        if key.is_empty() {
            i += 1;
            continue;
        }

        let mut value_part = line[eq_pos + 1..].trim().to_string();

        // Handle quoted values
        if value_part.starts_with('"') && value_part.len() > 1 {
            if let Some(end) = value_part[1..].find('"') {
                // Single line double quoted
                value_part = value_part[1..=end].to_string();
            } else {
                // Multiline double quoted
                let mut full_value = value_part[1..].to_string();
                i += 1;
                while i < lines.len() {
                    let next_line = lines[i];
                    if let Some(end_pos) = next_line.find('"') {
                        full_value.push('\n');
                        full_value.push_str(&next_line[..end_pos]);
                        break;
                    } else {
                        full_value.push('\n');
                        full_value.push_str(next_line);
                    }
                    i += 1;
                }
                value_part = full_value;
            }
        } else if value_part.starts_with('\'') && value_part.len() > 1 {
            if let Some(end) = value_part[1..].find('\'') {
                // Single line single quoted
                value_part = value_part[1..=end].to_string();
            } else {
                // Multiline single quoted
                let mut full_value = value_part[1..].to_string();
                i += 1;
                while i < lines.len() {
                    let next_line = lines[i];
                    if let Some(end_pos) = next_line.find('\'') {
                        full_value.push('\n');
                        full_value.push_str(&next_line[..end_pos]);
                        break;
                    } else {
                        full_value.push('\n');
                        full_value.push_str(next_line);
                    }
                    i += 1;
                }
                value_part = full_value;
            }
        } else {
            // Handle backslash continuation for unquoted
            while value_part.ends_with('\\') {
                value_part.pop();
                i += 1;
                if i < lines.len() {
                    value_part.push_str(lines[i].trim());
                }
            }
            // Remove inline comments (# after space)
            if let Some(comment_pos) = value_part.find(" #") {
                value_part = value_part[..comment_pos].trim_end().to_string();
            }
        }

        // Expand variable references
        value_part = expand_variables(&value_part, &vars);

        vars.insert(key.clone(), value_part.clone());
        if !value_part.is_empty() {
            pairs.push((key, value_part));
        }
        i += 1;
    }

    pairs
}

fn expand_variables(value: &str, vars: &HashMap<String, String>) -> String {
    let mut result = String::with_capacity(value.len());
    let chars: Vec<char> = value.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '$' && i + 1 < chars.len() {
            if chars[i + 1] == '{' {
                if let Some(end) = value[i + 2..].find('}') {
                    let var_name = &value[i + 2..i + 2 + end];
                    if let Some(val) = vars.get(var_name) {
                        result.push_str(val);
                    } else {
                        result.push_str(&value[i..i + 3 + end]);
                    }
                    i += 3 + end;
                    continue;
                }
            } else {
                let start = i + 1;
                let mut end = start;
                while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
                    end += 1;
                }
                if end > start {
                    let var_name = &value[start..end];
                    if let Some(val) = vars.get(var_name) {
                        result.push_str(val);
                    } else {
                        result.push_str(&value[i..end]);
                    }
                    i = end;
                    continue;
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }

    result
}

pub fn environment_from_filename(path: &Path) -> String {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or(".env");
    match name {
        ".env" | ".env.local" => "local".to_string(),
        ".env.development" | ".env.dev" => "development".to_string(),
        ".env.staging" | ".env.stage" => "staging".to_string(),
        ".env.production" | ".env.prod" => "production".to_string(),
        ".env.test" => "test".to_string(),
        ".env.preview" => "preview".to_string(),
        _ => {
            let stripped = name.strip_prefix(".env.").unwrap_or(name);
            let stripped = stripped.strip_suffix(".local").unwrap_or(stripped);
            stripped.to_string()
        }
    }
}

fn format_connection_name(key: &str, conn_type: &ConnectionType) -> String {
    let base = key.to_lowercase()
        .replace("_url", "")
        .replace("_uri", "")
        .replace("_dsn", "");
    if base.is_empty() || base == "database" {
        conn_type.to_string()
    } else {
        format!("{} ({})", conn_type, base)
    }
}

/// Detect connection type and field from env var key name
pub fn detect_from_key_name(key: &str) -> Option<(ConnectionType, &'static str)> {
    let upper = key.to_uppercase();

    if upper.ends_with("_URL") || upper.ends_with("_URI") || upper.ends_with("_DSN") {
        return None;
    }

    if upper.starts_with("PG") || upper.starts_with("POSTGRES_") {
        return Some((ConnectionType::Postgres, classify_field_suffix(&upper)));
    }
    if upper.starts_with("MYSQL_") {
        return Some((ConnectionType::MySQL, classify_field_suffix(&upper)));
    }
    if upper.starts_with("MONGO_") || upper.starts_with("MONGODB_") {
        return Some((ConnectionType::MongoDB, classify_field_suffix(&upper)));
    }
    if upper.starts_with("REDIS_") {
        return Some((ConnectionType::Redis, classify_field_suffix(&upper)));
    }
    if upper.starts_with("ELASTICSEARCH_") || upper.starts_with("ELASTIC_") || upper.starts_with("ES_") {
        return Some((ConnectionType::Elasticsearch, classify_field_suffix(&upper)));
    }
    if upper.starts_with("RABBITMQ_") || upper.starts_with("AMQP_") {
        return Some((ConnectionType::Amqp, classify_field_suffix(&upper)));
    }
    if upper.starts_with("KAFKA_") {
        return Some((ConnectionType::Kafka, classify_field_suffix(&upper)));
    }
    if upper.starts_with("NATS_") {
        return Some((ConnectionType::Nats, classify_field_suffix(&upper)));
    }
    if upper.starts_with("SMTP_") || upper.starts_with("MAIL_") || upper.starts_with("EMAIL_") {
        return Some((ConnectionType::Smtp, classify_field_suffix(&upper)));
    }
    if upper.starts_with("MEMCACHED_") || upper.starts_with("MEMCACHE_") {
        return Some((ConnectionType::Memcached, classify_field_suffix(&upper)));
    }
    if upper.starts_with("S3_") || upper.starts_with("AWS_S3_") || upper.starts_with("MINIO_") {
        return Some((ConnectionType::S3, classify_field_suffix(&upper)));
    }
    if upper == "AWS_ACCESS_KEY_ID" {
        return Some((ConnectionType::S3, "username"));
    }
    if upper == "AWS_SECRET_ACCESS_KEY" {
        return Some((ConnectionType::S3, "password"));
    }
    if upper.starts_with("DB_") {
        return Some((ConnectionType::Postgres, classify_field_suffix(&upper)));
    }

    None
}

fn classify_field_suffix(key: &str) -> &'static str {
    if key.ends_with("_HOST") || key.ends_with("HOST") || key.ends_with("_SERVER") {
        "host"
    } else if key.ends_with("_PORT") || key.ends_with("PORT") {
        "port"
    } else if key.ends_with("_DATABASE") || key.ends_with("_DB") || key.ends_with("_NAME") || key.ends_with("_DBNAME") {
        "database"
    } else if key.ends_with("_USER") || key.ends_with("_USERNAME") || key.ends_with("USERNAME") {
        "username"
    } else if key.ends_with("_PASSWORD") || key.ends_with("_PASS") || key.ends_with("PASSWORD") {
        "password"
    } else {
        "extra"
    }
}
