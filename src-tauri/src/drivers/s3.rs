use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use aws_sdk_s3::{
    config::{Builder, Credentials, Region},
    Client,
};
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct S3Driver;

impl S3Driver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for S3Driver {
    fn default() -> Self {
        Self::new()
    }
}

fn build_s3_client(config: &ConnectionConfig) -> Client {
    let access_key = config
        .extra
        .get("access_key")
        .and_then(|v| v.as_str())
        .or_else(|| config.username.as_deref())
        .unwrap_or("")
        .to_string();
    let secret_key = config
        .extra
        .get("secret_key")
        .and_then(|v| v.as_str())
        .or_else(|| config.password.as_deref())
        .unwrap_or("")
        .to_string();
    let region = config
        .extra
        .get("region")
        .and_then(|v| v.as_str())
        .unwrap_or("us-east-1")
        .to_string();
    let endpoint_url = config
        .extra
        .get("endpoint")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let creds = Credentials::new(access_key, secret_key, None, None, "devbox");
    let mut builder = Builder::new()
        .region(Region::new(region))
        .credentials_provider(creds);

    if let Some(endpoint) = endpoint_url {
        builder = builder.endpoint_url(endpoint).force_path_style(true);
    }

    Client::from_conf(builder.build())
}

#[async_trait]
impl ConnectionDriver for S3Driver {
    fn driver_type(&self) -> &str {
        "s3"
    }
    fn display_name(&self) -> &str {
        "S3 / MinIO"
    }
    fn default_port(&self) -> Option<u16> {
        Some(9000)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["s3"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let client = build_s3_client(config);
        let start = Instant::now();
        match client.list_buckets().send().await {
            Ok(_) => {
                let latency = start.elapsed().as_millis() as u64;
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: None,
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
        let client = build_s3_client(config);
        // Verify connectivity
        client
            .list_buckets()
            .send()
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        let endpoint = config
            .extra
            .get("endpoint")
            .and_then(|v| v.as_str())
            .unwrap_or("https://s3.amazonaws.com")
            .to_string();
        let region = config
            .extra
            .get("region")
            .and_then(|v| v.as_str())
            .unwrap_or("us-east-1")
            .to_string();

        Ok(Box::new(S3Connection {
            client: Arc::new(client),
            endpoint,
            region,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        // Handle s3://bucket/key format
        if let Some(stripped) = uri.strip_prefix("s3://") {
            let parts: Vec<&str> = stripped.splitn(2, '/').collect();
            let bucket = parts.first().map(|s| s.to_string());
            return Ok(ConnectionConfig {
                host: None,
                port: None,
                database: bucket.clone(),
                username: None,
                password: None,
                extra: serde_json::json!({
                    "bucket": bucket,
                    "region": "us-east-1",
                }),
            });
        }

        // Handle https://endpoint format
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let endpoint = uri.to_string();

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username: {
                let u = url.username();
                if u.is_empty() { None } else { Some(u.to_string()) }
            },
            password: url.password().map(|s| s.to_string()),
            extra: serde_json::json!({
                "endpoint": endpoint,
                "region": "us-east-1",
            }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        if let Some(bucket) = &config.database {
            return Ok(format!("s3://{}", bucket));
        }
        if let Some(endpoint) = config.extra.get("endpoint").and_then(|v| v.as_str()) {
            return Ok(endpoint.to_string());
        }
        Ok("s3://".to_string())
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![
            ConfigField {
                key: "endpoint".into(),
                label: "Endpoint URL".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: Some("https://s3.amazonaws.com".into()),
                help_text: None,
            },
            ConfigField {
                key: "region".into(),
                label: "Region".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: Some("us-east-1".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "access_key".into(),
                label: "Access Key".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "secret_key".into(),
                label: "Secret Key".into(),
                field_type: ConfigFieldType::Password,
                required: true,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "bucket".into(),
                label: "Bucket".into(),
                field_type: ConfigFieldType::Text,
                required: false,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct S3Connection {
    client: Arc<Client>,
    endpoint: String,
    region: String,
}

#[async_trait]
impl ActiveConnection for S3Connection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let action = parsed
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => {
                let bucket = parsed
                    .get("bucket")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| DriverError::QueryFailed("Missing 'bucket' field".to_string()))?
                    .to_string();
                let prefix = parsed
                    .get("prefix")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                let mut req = self.client.list_objects_v2().bucket(&bucket);
                if let Some(p) = prefix {
                    req = req.prefix(p);
                }

                let resp = req
                    .send()
                    .await
                    .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

                let duration_ms = start.elapsed().as_millis() as u64;
                let objects = resp.contents();

                let columns = vec![
                    ColumnInfo { name: "key".to_string(), data_type: "string".to_string() },
                    ColumnInfo { name: "size".to_string(), data_type: "integer".to_string() },
                    ColumnInfo { name: "last_modified".to_string(), data_type: "datetime".to_string() },
                ];

                let rows: Vec<Vec<serde_json::Value>> = objects
                    .iter()
                    .map(|obj| {
                        vec![
                            obj.key().map(|k| serde_json::Value::String(k.to_string())).unwrap_or(serde_json::Value::Null),
                            obj.size().map(|s| serde_json::json!(s)).unwrap_or(serde_json::Value::Null),
                            obj.last_modified().map(|t| serde_json::Value::String(t.to_string())).unwrap_or(serde_json::Value::Null),
                        ]
                    })
                    .collect();

                let row_count = rows.len();
                Ok(QueryResult { columns, rows, row_count, duration_ms })
            }
            "head" | "stat" => {
                let bucket = parsed
                    .get("bucket")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| DriverError::QueryFailed("Missing 'bucket' field".to_string()))?
                    .to_string();
                let key = parsed
                    .get("key")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| DriverError::QueryFailed("Missing 'key' field".to_string()))?
                    .to_string();

                let resp = self
                    .client
                    .head_object()
                    .bucket(&bucket)
                    .key(&key)
                    .send()
                    .await
                    .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

                let duration_ms = start.elapsed().as_millis() as u64;
                let columns = vec![
                    ColumnInfo { name: "content_type".to_string(), data_type: "string".to_string() },
                    ColumnInfo { name: "content_length".to_string(), data_type: "integer".to_string() },
                    ColumnInfo { name: "last_modified".to_string(), data_type: "datetime".to_string() },
                ];
                let rows = vec![vec![
                    resp.content_type().map(|s| serde_json::Value::String(s.to_string())).unwrap_or(serde_json::Value::Null),
                    resp.content_length().map(|l| serde_json::json!(l)).unwrap_or(serde_json::Value::Null),
                    resp.last_modified().map(|t| serde_json::Value::String(t.to_string())).unwrap_or(serde_json::Value::Null),
                ]];

                Ok(QueryResult { columns, rows, row_count: 1, duration_ms })
            }
            other => Err(DriverError::QueryFailed(format!("Unknown action: {}", other))),
        }
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let resp = self
            .client
            .list_buckets()
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(resp
            .buckets()
            .iter()
            .map(|b| DatabaseInfo {
                name: b.name().unwrap_or("").to_string(),
                size_bytes: None,
            })
            .collect())
    }

    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>> {
        let resp = self
            .client
            .list_objects_v2()
            .bucket(database)
            .max_keys(1000)
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(resp
            .contents()
            .iter()
            .map(|obj| TableInfo {
                name: obj.key().unwrap_or("").to_string(),
                schema: Some(database.to_string()),
                row_count: None,
                size_bytes: obj.size().map(|s| s as u64),
            })
            .collect())
    }

    async fn describe_table(&self, database: &str, key: &str) -> DriverResult<TableSchema> {
        let resp = self
            .client
            .head_object()
            .bucket(database)
            .key(key)
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let content_type = resp.content_type().unwrap_or("").to_string();
        let content_length = resp.content_length().unwrap_or(0);

        Ok(TableSchema {
            columns: vec![
                TableColumn {
                    name: "key".to_string(),
                    data_type: "string".to_string(),
                    nullable: false,
                    default_value: Some(key.to_string()),
                },
                TableColumn {
                    name: "content_type".to_string(),
                    data_type: "string".to_string(),
                    nullable: true,
                    default_value: Some(content_type),
                },
                TableColumn {
                    name: "content_length".to_string(),
                    data_type: "integer".to_string(),
                    nullable: true,
                    default_value: Some(content_length.to_string()),
                },
            ],
            indexes: vec![],
            primary_key: Some(vec!["key".to_string()]),
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        Ok(ServerInfo {
            version: "S3".to_string(),
            server_type: "S3".to_string(),
            extra: serde_json::json!({
                "endpoint": self.endpoint,
                "region": self.region,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        self.client.list_buckets().send().await.is_ok()
    }
}
