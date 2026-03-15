use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use rdkafka::{
    config::ClientConfig,
    consumer::{BaseConsumer, Consumer},
};
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct KafkaDriver;

impl KafkaDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_client_config(config: &ConnectionConfig) -> ClientConfig {
        let brokers = Self::get_brokers(config);

        let mut cfg = ClientConfig::new();
        cfg.set("bootstrap.servers", &brokers);
        cfg.set("socket.timeout.ms", "10000");
        cfg.set("metadata.request.timeout.ms", "10000");

        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            cfg.set("security.protocol", "SASL_PLAINTEXT");
            cfg.set("sasl.mechanism", "PLAIN");
            cfg.set("sasl.username", username);
            cfg.set("sasl.password", password);
        }

        cfg
    }

    fn get_brokers(config: &ConnectionConfig) -> String {
        config
            .extra
            .get("bootstrap_servers")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                let host = config.host.as_deref().unwrap_or("localhost");
                let port = config.port.unwrap_or(9092);
                format!("{}:{}", host, port)
            })
    }
}

impl Default for KafkaDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for KafkaDriver {
    fn driver_type(&self) -> &str {
        "kafka"
    }
    fn display_name(&self) -> &str {
        "Apache Kafka"
    }
    fn default_port(&self) -> Option<u16> {
        Some(9092)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["kafka"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let cfg = Self::build_client_config(config);
        let start = Instant::now();

        let result = tokio::task::spawn_blocking(move || {
            let consumer: BaseConsumer = cfg
                .create()
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            consumer
                .fetch_metadata(None, Duration::from_secs(10))
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))?;

        let latency = start.elapsed().as_millis() as u64;
        match result {
            Ok(metadata) => {
                let broker_count = metadata.brokers().len();
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: Some(format!("{} broker(s)", broker_count)),
                    error: None,
                })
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
        let cfg = Self::build_client_config(config);
        let brokers = Self::get_brokers(config);

        let consumer: BaseConsumer = cfg
            .create()
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        // Verify connectivity
        let consumer_arc = Arc::new(consumer);
        let consumer_clone = consumer_arc.clone();
        tokio::task::spawn_blocking(move || {
            consumer_clone
                .fetch_metadata(None, Duration::from_secs(10))
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(Box::new(KafkaConnection {
            consumer: consumer_arc,
            brokers,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        if let Some(stripped) = uri.strip_prefix("kafka://") {
            // kafka://host1:port1,host2:port2
            return Ok(ConnectionConfig {
                host: None,
                port: None,
                database: None,
                username: None,
                password: None,
                extra: serde_json::json!({ "bootstrap_servers": stripped }),
            });
        }

        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let brokers = format!(
            "{}:{}",
            host.as_deref().unwrap_or("localhost"),
            port.unwrap_or(9092)
        );

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username: None,
            password: None,
            extra: serde_json::json!({ "bootstrap_servers": brokers }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        let brokers = Self::get_brokers(config);
        Ok(format!("kafka://{}", brokers))
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![
            ConfigField {
                key: "bootstrap_servers".into(),
                label: "Bootstrap Servers".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: Some("localhost:9092".into()),
                placeholder: Some("host1:9092,host2:9092".into()),
                help_text: None,
            },
            ConfigField {
                key: "username".into(),
                label: "Username (SASL)".into(),
                field_type: ConfigFieldType::Text,
                required: false,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "password".into(),
                label: "Password (SASL)".into(),
                field_type: ConfigFieldType::Password,
                required: false,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct KafkaConnection {
    consumer: Arc<BaseConsumer>,
    brokers: String,
}

#[async_trait]
impl ActiveConnection for KafkaConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let action = parsed
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("metadata");

        match action {
            "metadata" => {
                let consumer = self.consumer.clone();
                let metadata = tokio::task::spawn_blocking(move || {
                    consumer
                        .fetch_metadata(None, Duration::from_secs(10))
                        .map_err(|e| DriverError::QueryFailed(e.to_string()))
                })
                .await
                .map_err(|e| DriverError::Other(e.to_string()))??;

                let duration_ms = start.elapsed().as_millis() as u64;
                let columns = vec![
                    ColumnInfo { name: "topic".to_string(), data_type: "string".to_string() },
                    ColumnInfo { name: "partitions".to_string(), data_type: "integer".to_string() },
                ];

                let rows: Vec<Vec<serde_json::Value>> = metadata
                    .topics()
                    .iter()
                    .map(|t| {
                        vec![
                            serde_json::Value::String(t.name().to_string()),
                            serde_json::json!(t.partitions().len()),
                        ]
                    })
                    .collect();

                let row_count = rows.len();
                Ok(QueryResult { columns, rows, row_count, duration_ms })
            }
            other => Err(DriverError::QueryFailed(format!("Unknown action: {}", other))),
        }
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let consumer = self.consumer.clone();
        let metadata = tokio::task::spawn_blocking(move || {
            consumer
                .fetch_metadata(None, Duration::from_secs(10))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(metadata
            .topics()
            .iter()
            .filter(|t| !t.name().starts_with("__"))
            .map(|t| DatabaseInfo {
                name: t.name().to_string(),
                size_bytes: None,
            })
            .collect())
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        let consumer = self.consumer.clone();
        let metadata = tokio::task::spawn_blocking(move || {
            consumer
                .fetch_metadata(None, Duration::from_secs(10))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(metadata
            .topics()
            .iter()
            .filter(|t| !t.name().starts_with("__"))
            .map(|t| TableInfo {
                name: t.name().to_string(),
                schema: None,
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, _database: &str, topic: &str) -> DriverResult<TableSchema> {
        let topic = topic.to_string();
        let topic_clone = topic.clone();
        let consumer = self.consumer.clone();
        let metadata = tokio::task::spawn_blocking(move || {
            consumer
                .fetch_metadata(Some(&topic_clone), Duration::from_secs(10))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        let topic_meta = metadata
            .topics()
            .iter()
            .find(|t| t.name() == topic.as_str())
            .ok_or_else(|| DriverError::QueryFailed(format!("Topic '{}' not found", topic)))?;

        let partition_count = topic_meta.partitions().len();
        Ok(TableSchema {
            columns: vec![
                TableColumn {
                    name: "partition".to_string(),
                    data_type: "integer".to_string(),
                    nullable: false,
                    default_value: Some(partition_count.to_string()),
                },
                TableColumn {
                    name: "leader".to_string(),
                    data_type: "integer".to_string(),
                    nullable: true,
                    default_value: None,
                },
                TableColumn {
                    name: "replicas".to_string(),
                    data_type: "integer[]".to_string(),
                    nullable: true,
                    default_value: None,
                },
            ],
            indexes: vec![],
            primary_key: None,
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let consumer = self.consumer.clone();
        let metadata = tokio::task::spawn_blocking(move || {
            consumer
                .fetch_metadata(None, Duration::from_secs(10))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        let broker_count = metadata.brokers().len();
        let topic_count = metadata.topics().len();

        Ok(ServerInfo {
            version: "Kafka".to_string(),
            server_type: "Apache Kafka".to_string(),
            extra: serde_json::json!({
                "brokers": self.brokers,
                "broker_count": broker_count,
                "topic_count": topic_count,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let consumer = self.consumer.clone();
        tokio::task::spawn_blocking(move || {
            consumer
                .fetch_metadata(None, Duration::from_secs(5))
                .is_ok()
        })
        .await
        .unwrap_or(false)
    }
}
