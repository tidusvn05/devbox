use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct NatsDriver;

impl NatsDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_nats_url(config: &ConnectionConfig) -> String {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(4222);
        let token = config
            .extra
            .get("token")
            .and_then(|v| v.as_str())
            .or_else(|| config.password.as_deref());

        match token {
            Some(t) => format!("nats://{}@{}:{}", t, host, port),
            None => format!("nats://{}:{}", host, port),
        }
    }
}

impl Default for NatsDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for NatsDriver {
    fn driver_type(&self) -> &str {
        "nats"
    }
    fn display_name(&self) -> &str {
        "NATS"
    }
    fn default_port(&self) -> Option<u16> {
        Some(4222)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["nats", "tls"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let url = Self::build_nats_url(config);
        let token = config
            .extra
            .get("token")
            .and_then(|v| v.as_str())
            .or_else(|| config.password.as_deref())
            .map(|s| s.to_string());

        let start = Instant::now();
        let result = if let Some(tok) = token {
            async_nats::ConnectOptions::new()
                .token(tok)
                .connect(&url)
                .await
        } else {
            async_nats::connect(&url).await
        };

        match result {
            Ok(client) => {
                let latency = start.elapsed().as_millis() as u64;
                let server_info = client.server_info();
                let version = server_info.version.clone();
                let _ = client.drain().await;
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: Some(version),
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
        let url = Self::build_nats_url(config);
        let token = config
            .extra
            .get("token")
            .and_then(|v| v.as_str())
            .or_else(|| config.password.as_deref())
            .map(|s| s.to_string());

        let client = if let Some(tok) = token {
            async_nats::ConnectOptions::new()
                .token(tok)
                .connect(&url)
                .await
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?
        } else {
            async_nats::connect(&url)
                .await
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?
        };

        Ok(Box::new(NatsConnection {
            client: Arc::new(client),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        // Token can appear as username in the URI: nats://token@host:port
        let token = if !url.username().is_empty() {
            Some(url.username().to_string())
        } else {
            url.password().map(|s| s.to_string())
        };

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username: None,
            password: None,
            extra: serde_json::json!({
                "token": token,
            }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        Ok(Self::build_nats_url(config))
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
                default_value: Some("4222".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "token".into(),
                label: "Auth Token".into(),
                field_type: ConfigFieldType::Password,
                required: false,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct NatsConnection {
    client: Arc<async_nats::Client>,
}

#[async_trait]
impl ActiveConnection for NatsConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let action = parsed
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("publish");

        let subject = parsed
            .get("subject")
            .and_then(|v| v.as_str())
            .ok_or_else(|| DriverError::QueryFailed("Missing 'subject' field".to_string()))?
            .to_string();

        let payload_str = parsed
            .get("payload")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        match action {
            "publish" => {
                self.client
                    .publish(subject, payload_str.into())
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
            "request" => {
                let timeout_ms = parsed
                    .get("timeout_ms")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(5000);

                let response = tokio::time::timeout(
                    std::time::Duration::from_millis(timeout_ms),
                    self.client.request(subject, payload_str.into()),
                )
                .await
                .map_err(|_| DriverError::Timeout(timeout_ms))?
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

                let duration_ms = start.elapsed().as_millis() as u64;
                let response_str = String::from_utf8_lossy(&response.payload).to_string();

                Ok(QueryResult {
                    columns: vec![ColumnInfo {
                        name: "response".to_string(),
                        data_type: "string".to_string(),
                    }],
                    rows: vec![vec![serde_json::Value::String(response_str)]],
                    row_count: 1,
                    duration_ms,
                })
            }
            other => Err(DriverError::QueryFailed(format!("Unknown action: {}", other))),
        }
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        use futures::StreamExt;
        let js = async_nats::jetstream::new((*self.client).clone());
        let mut streams_iter = js.streams();
        let mut names: Vec<String> = vec![];

        while let Some(result) = streams_iter.next().await {
            match result {
                Ok(info) => names.push(info.config.name.clone()),
                Err(_) => break,
            }
        }

        if names.is_empty() {
            Ok(vec![DatabaseInfo {
                name: "default".to_string(),
                size_bytes: None,
            }])
        } else {
            Ok(names
                .into_iter()
                .map(|name| DatabaseInfo {
                    name,
                    size_bytes: None,
                })
                .collect())
        }
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        use futures::StreamExt;
        let js = async_nats::jetstream::new((*self.client).clone());
        let mut streams_iter = js.streams();
        let mut tables: Vec<TableInfo> = vec![];

        while let Some(result) = streams_iter.next().await {
            match result {
                Ok(info) => {
                    for subject in &info.config.subjects {
                        tables.push(TableInfo {
                            name: subject.clone(),
                            schema: Some(info.config.name.clone()),
                            row_count: Some(info.state.messages),
                            size_bytes: Some(info.state.bytes),
                        });
                    }
                }
                Err(_) => break,
            }
        }
        Ok(tables)
    }

    async fn describe_table(&self, _database: &str, stream_name: &str) -> DriverResult<TableSchema> {
        let js = async_nats::jetstream::new((*self.client).clone());
        let stream = js
            .get_stream(stream_name)
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let info = stream.cached_info().clone();
        let subjects = info.config.subjects.join(", ");

        Ok(TableSchema {
            columns: vec![
                TableColumn {
                    name: "name".to_string(),
                    data_type: "string".to_string(),
                    nullable: false,
                    default_value: Some(stream_name.to_string()),
                },
                TableColumn {
                    name: "subjects".to_string(),
                    data_type: "string".to_string(),
                    nullable: false,
                    default_value: Some(subjects),
                },
                TableColumn {
                    name: "messages".to_string(),
                    data_type: "integer".to_string(),
                    nullable: false,
                    default_value: Some(info.state.messages.to_string()),
                },
            ],
            indexes: vec![],
            primary_key: None,
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let info = self.client.server_info();
        Ok(ServerInfo {
            version: info.version.clone(),
            server_type: "NATS".to_string(),
            extra: serde_json::json!({
                "server_id": info.server_id,
                "server_name": info.server_name,
                "version": info.version,
                "go": info.go,
                "host": info.host,
                "port": info.port,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        let _ = self.client.drain().await;
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        self.client.flush().await.is_ok()
    }
}
