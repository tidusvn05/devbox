use std::collections::HashMap;
use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection};

pub struct DockerComposeParser;

impl ConfigParser for DockerComposeParser {
    fn name(&self) -> &str { "docker-compose" }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        (name.starts_with("docker-compose") || name.starts_with("compose"))
            && (name.ends_with(".yml") || name.ends_with(".yaml"))
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let doc: serde_yaml::Value = serde_yaml::from_str(content)
            .map_err(|e| format!("YAML parse error: {}", e))?;
        let source = path.to_string_lossy().to_string();
        let env = environment_from_compose_filename(path);
        let mut connections = Vec::new();

        let services = doc.get("services").and_then(|s| s.as_mapping());
        let Some(services) = services else {
            return Ok(connections);
        };

        for (service_name, service_def) in services {
            let service_name = service_name.as_str().unwrap_or("unknown");
            let image = service_def.get("image").and_then(|i| i.as_str()).unwrap_or("");

            let Some((conn_type, cred_keys)) = detect_image_type(image) else {
                continue;
            };

            let port = extract_published_port(service_def);
            let env_vars = extract_env_vars(service_def);
            let (username, password, database) = extract_credentials(&env_vars, &cred_keys);

            let mut conn = DetectedConnection {
                name: format!("{} ({})", service_name, conn_type),
                connection_type: conn_type,
                host: Some("localhost".to_string()),
                port,
                database,
                username,
                password,
                uri: None,
                source_file: source.clone(),
                environment: env.clone(),
                confidence: 0,
                cloud_service: None,
                extra: serde_json::json!({
                    "service_name": service_name,
                    "image": image,
                }),
            };
            conn.calculate_confidence();
            connections.push(conn);
        }

        Ok(connections)
    }
}

struct CredentialKeys {
    username_keys: &'static [&'static str],
    password_keys: &'static [&'static str],
    database_keys: &'static [&'static str],
}

fn detect_image_type(image: &str) -> Option<(ConnectionType, CredentialKeys)> {
    let image_name = image.split('/').last().unwrap_or(image);
    let base = image_name.split(':').next().unwrap_or(image_name);
    let full_base = image.split(':').next().unwrap_or(image);

    match base {
        "postgres" | "postgis" => Some((ConnectionType::Postgres, CredentialKeys {
            username_keys: &["POSTGRES_USER"],
            password_keys: &["POSTGRES_PASSWORD"],
            database_keys: &["POSTGRES_DB"],
        })),
        "mysql" | "mariadb" => Some((ConnectionType::MySQL, CredentialKeys {
            username_keys: &["MYSQL_USER"],
            password_keys: &["MYSQL_ROOT_PASSWORD", "MYSQL_PASSWORD"],
            database_keys: &["MYSQL_DATABASE"],
        })),
        "mongo" => Some((ConnectionType::MongoDB, CredentialKeys {
            username_keys: &["MONGO_INITDB_ROOT_USERNAME"],
            password_keys: &["MONGO_INITDB_ROOT_PASSWORD"],
            database_keys: &[],
        })),
        "redis" | "valkey" => Some((ConnectionType::Redis, CredentialKeys {
            username_keys: &[],
            password_keys: &["REDIS_PASSWORD"],
            database_keys: &[],
        })),
        "elasticsearch" | "opensearch" => Some((ConnectionType::Elasticsearch, CredentialKeys {
            username_keys: &["ELASTIC_USERNAME"],
            password_keys: &["ELASTIC_PASSWORD"],
            database_keys: &[],
        })),
        "rabbitmq" => Some((ConnectionType::Amqp, CredentialKeys {
            username_keys: &["RABBITMQ_DEFAULT_USER"],
            password_keys: &["RABBITMQ_DEFAULT_PASS"],
            database_keys: &[],
        })),
        "memcached" => Some((ConnectionType::Memcached, CredentialKeys {
            username_keys: &[],
            password_keys: &[],
            database_keys: &[],
        })),
        "nats" => Some((ConnectionType::Nats, CredentialKeys {
            username_keys: &[],
            password_keys: &[],
            database_keys: &[],
        })),
        _ => {
            if full_base == "minio/minio" {
                Some((ConnectionType::S3, CredentialKeys {
                    username_keys: &["MINIO_ROOT_USER", "MINIO_ACCESS_KEY"],
                    password_keys: &["MINIO_ROOT_PASSWORD", "MINIO_SECRET_KEY"],
                    database_keys: &[],
                }))
            } else if full_base.contains("cp-kafka") || full_base.contains("kafka") {
                Some((ConnectionType::Kafka, CredentialKeys {
                    username_keys: &[],
                    password_keys: &[],
                    database_keys: &[],
                }))
            } else {
                None
            }
        }
    }
}

fn extract_published_port(service: &serde_yaml::Value) -> Option<u16> {
    let ports = service.get("ports")?.as_sequence()?;
    for port_mapping in ports {
        if let Some(mapping_str) = port_mapping.as_str() {
            // Format: "host:container" or "host:container/protocol"
            if let Some((host_port, _)) = mapping_str.split_once(':') {
                let port_str = if let Some((_, p)) = host_port.rsplit_once(':') {
                    p
                } else {
                    host_port
                };
                if let Ok(port) = port_str.trim_matches('"').parse::<u16>() {
                    return Some(port);
                }
            }
        } else if let Some(n) = port_mapping.as_u64() {
            // Single port number
            return Some(n as u16);
        }
    }
    None
}

fn extract_env_vars(service: &serde_yaml::Value) -> HashMap<String, String> {
    let mut vars = HashMap::new();

    if let Some(env) = service.get("environment") {
        match env {
            serde_yaml::Value::Mapping(map) => {
                for (k, v) in map {
                    if let (Some(key), Some(val)) = (k.as_str(), yaml_value_to_string(v)) {
                        vars.insert(key.to_string(), val);
                    }
                }
            }
            serde_yaml::Value::Sequence(seq) => {
                for item in seq {
                    if let Some(s) = item.as_str() {
                        if let Some((k, v)) = s.split_once('=') {
                            vars.insert(k.to_string(), v.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    vars
}

fn yaml_value_to_string(v: &serde_yaml::Value) -> Option<String> {
    match v {
        serde_yaml::Value::String(s) => Some(s.clone()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        serde_yaml::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn extract_credentials(
    env_vars: &HashMap<String, String>,
    keys: &CredentialKeys,
) -> (Option<String>, Option<String>, Option<String>) {
    let username = keys.username_keys.iter().find_map(|k| env_vars.get(*k).cloned());
    let password = keys.password_keys.iter().find_map(|k| env_vars.get(*k).cloned());
    let database = keys.database_keys.iter().find_map(|k| env_vars.get(*k).cloned());
    (username, password, database)
}

fn environment_from_compose_filename(path: &Path) -> String {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if let Some(rest) = name.strip_prefix("docker-compose.") {
        let env = rest.strip_suffix(".yml")
            .or_else(|| rest.strip_suffix(".yaml"))
            .unwrap_or(rest);
        if env == "yml" || env == "yaml" || env == "override" {
            return "local".to_string();
        }
        return env.to_string();
    }
    "local".to_string()
}
