use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use lapin::{Connection, ConnectionProperties};
use tokio::sync::Mutex;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableInfo, TableSchema,
};

use super::traits::*;

pub struct AmqpDriver;

impl AmqpDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_amqp_uri(config: &ConnectionConfig) -> String {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(5672);
        let user = config.username.as_deref().unwrap_or("guest");
        let pass = config.password.as_deref().unwrap_or("guest");
        let vhost = config
            .extra
            .get("vhost")
            .and_then(|v| v.as_str())
            .unwrap_or("/");
        // URL-encode the vhost (/ -> %2F)
        let vhost_encoded = vhost.replace('/', "%2F");
        format!("amqp://{}:{}@{}:{}/{}", user, pass, host, port, vhost_encoded)
    }
}

impl Default for AmqpDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for AmqpDriver {
    fn driver_type(&self) -> &str {
        "amqp"
    }
    fn display_name(&self) -> &str {
        "RabbitMQ (AMQP)"
    }
    fn default_port(&self) -> Option<u16> {
        Some(5672)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["amqp", "amqps"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let uri = Self::build_amqp_uri(config);
        let start = Instant::now();

        match Connection::connect(&uri, ConnectionProperties::default()).await {
            Ok(conn) => {
                let latency = start.elapsed().as_millis() as u64;
                // Create a channel to verify full connectivity
                let channel_result = conn.create_channel().await;
                let _ = conn.close(0, "test complete").await;
                match channel_result {
                    Ok(_) => Ok(ConnectionTestResult {
                        success: true,
                        latency_ms: Some(latency),
                        server_version: None,
                        error: None,
                    }),
                    Err(e) => Ok(ConnectionTestResult {
                        success: false,
                        latency_ms: None,
                        server_version: None,
                        error: Some(e.to_string()),
                    }),
                }
            }
            Err(e) => Ok(ConnectionTestResult {
                success: false,
                latency_ms: None,
                server_version: None,
                error: Some(e.to_string()),
            }),
        }
    }

    async fn connect(&self, config: &ConnectionConfig) -> DriverResult<Box<dyn ActiveConnection>> {
        let uri = Self::build_amqp_uri(config);
        let conn = Connection::connect(&uri, ConnectionProperties::default())
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        let vhost = config
            .extra
            .get("vhost")
            .and_then(|v| v.as_str())
            .unwrap_or("/")
            .to_string();

        Ok(Box::new(AmqpConnection {
            connection: Arc::new(Mutex::new(conn)),
            vhost,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let username = if url.username().is_empty() {
            None
        } else {
            Some(url.username().to_string())
        };
        let password = url.password().map(|s| s.to_string());
        // vhost is the path, URL-decoded
        let vhost = url
            .path()
            .trim_start_matches('/')
            .split('?')
            .next()
            .map(|s| {
                // URL-decode %2F back to /
                if s.is_empty() {
                    "/".to_string()
                } else {
                    s.replace("%2F", "/").replace("%2f", "/")
                }
            })
            .unwrap_or_else(|| "/".to_string());

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username,
            password,
            extra: serde_json::json!({ "vhost": vhost }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        Ok(Self::build_amqp_uri(config))
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![
            ConfigField {
                key: "host".into(),
                label: "Host".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: Some("localhost".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "port".into(),
                label: "Port".into(),
                field_type: ConfigFieldType::Number,
                required: true,
                default_value: Some("5672".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "username".into(),
                label: "Username".into(),
                field_type: ConfigFieldType::Text,
                required: false,
                default_value: Some("guest".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "password".into(),
                label: "Password".into(),
                field_type: ConfigFieldType::Password,
                required: false,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "vhost".into(),
                label: "Virtual Host".into(),
                field_type: ConfigFieldType::Text,
                required: false,
                default_value: Some("/".into()),
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct AmqpConnection {
    connection: Arc<Mutex<Connection>>,
    vhost: String,
}

#[async_trait]
impl ActiveConnection for AmqpConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let exchange = parsed
            .get("exchange")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let routing_key = parsed
            .get("routing_key")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let body = parsed
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .as_bytes()
            .to_vec();

        let conn = self.connection.lock().await;
        let channel = conn
            .create_channel()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        channel
            .basic_publish(
                &exchange,
                &routing_key,
                lapin::options::BasicPublishOptions::default(),
                &body,
                lapin::BasicProperties::default(),
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(QueryResult {
            columns: vec![ColumnInfo {
                name: "status".to_string(),
                data_type: "string".to_string(),
            }],
            rows: vec![vec![serde_json::Value::String("published".to_string())]],
            row_count: 1,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        // AMQP doesn't have a "list vhosts" command without HTTP API
        Ok(vec![DatabaseInfo {
            name: self.vhost.clone(),
            size_bytes: None,
        }])
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        // Cannot list queues without management HTTP API
        Ok(vec![])
    }

    async fn describe_table(&self, _database: &str, _table: &str) -> DriverResult<TableSchema> {
        Err(DriverError::NotSupported(
            "Queue inspection requires RabbitMQ Management HTTP API".to_string(),
        ))
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let conn = self.connection.lock().await;
        let status = conn.status();
        let vhost = status.vhost().to_string();

        Ok(ServerInfo {
            version: "AMQP 0.9.1".to_string(),
            server_type: "RabbitMQ".to_string(),
            extra: serde_json::json!({
                "product": "RabbitMQ",
                "vhost": vhost,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        let conn = self.connection.lock().await;
        let _ = conn.close(0, "closing").await;
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let conn = self.connection.lock().await;
        conn.status().connected()
    }
}
