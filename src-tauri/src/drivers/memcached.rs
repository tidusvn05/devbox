use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct MemcachedDriver;

impl MemcachedDriver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MemcachedDriver {
    fn default() -> Self {
        Self::new()
    }
}

async fn connect_tcp(host: &str, port: u16) -> Result<TcpStream, DriverError> {
    let addr = format!("{}:{}", host, port);
    tokio::time::timeout(
        std::time::Duration::from_secs(10),
        TcpStream::connect(&addr),
    )
    .await
    .map_err(|_| DriverError::Timeout(10000))?
    .map_err(|e| DriverError::ConnectionFailed(e.to_string()))
}

async fn send_command(stream: &mut TcpStream, command: &str) -> Result<String, DriverError> {
    let cmd = if command.ends_with("\r\n") {
        command.to_string()
    } else {
        format!("{}\r\n", command)
    };

    stream
        .write_all(cmd.as_bytes())
        .await
        .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

    let mut response = String::new();
    let mut buf = [0u8; 4096];

    // Read until we get a terminal response line
    loop {
        let n = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            stream.read(&mut buf),
        )
        .await
        .map_err(|_| DriverError::Timeout(5000))?
        .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        if n == 0 {
            break;
        }

        let chunk = String::from_utf8_lossy(&buf[..n]).to_string();
        response.push_str(&chunk);

        // Check for terminal responses
        if response.contains("END\r\n")
            || response.contains("ERROR\r\n")
            || response.contains("CLIENT_ERROR")
            || response.contains("SERVER_ERROR")
            || (response.starts_with("VERSION ") && response.ends_with("\r\n"))
            || response.starts_with("STORED\r\n")
            || response.starts_with("NOT_STORED\r\n")
            || response.starts_with("DELETED\r\n")
            || response.starts_with("NOT_FOUND\r\n")
        {
            break;
        }
    }

    Ok(response)
}

#[async_trait]
impl ConnectionDriver for MemcachedDriver {
    fn driver_type(&self) -> &str {
        "memcached"
    }
    fn display_name(&self) -> &str {
        "Memcached"
    }
    fn default_port(&self) -> Option<u16> {
        Some(11211)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["memcached"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(11211);
        let start = Instant::now();

        let mut stream = match connect_tcp(host, port).await {
            Ok(s) => s,
            Err(e) => {
                return Ok(ConnectionTestResult {
                    success: false,
                    latency_ms: None,
                    server_version: None,
                    error: Some(e.to_string()),
                })
            }
        };

        let latency = start.elapsed().as_millis() as u64;
        let response = send_command(&mut stream, "version").await;

        match response {
            Ok(resp) if resp.starts_with("VERSION ") => {
                let version = resp
                    .trim_start_matches("VERSION ")
                    .trim()
                    .to_string();
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: Some(version),
                    error: None,
                })
            }
            Ok(resp) => Ok(ConnectionTestResult {
                success: false,
                latency_ms: None,
                server_version: None,
                error: Some(format!("Unexpected response: {}", resp)),
            }),
            Err(e) => Ok(ConnectionTestResult {
                success: false,
                latency_ms: None,
                server_version: None,
                error: Some(e.to_string()),
            }),
        }
    }

    async fn connect(&self, config: &ConnectionConfig) -> DriverResult<Box<dyn ActiveConnection>> {
        let host = config.host.as_deref().unwrap_or("localhost").to_string();
        let port = config.port.unwrap_or(11211);
        let stream = connect_tcp(&host, port).await?;

        Ok(Box::new(MemcachedConnection {
            stream: Arc::new(Mutex::new(stream)),
            host,
            port,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        // Handle memcached://host:port
        let normalized = if uri.contains("://") {
            uri.to_string()
        } else {
            format!("memcached://{}", uri)
        };

        let url = Url::parse(&normalized).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username: None,
            password: None,
            extra: serde_json::json!({}),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(11211);
        Ok(format!("memcached://{}:{}", host, port))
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
                default_value: Some("11211".into()),
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct MemcachedConnection {
    stream: Arc<Mutex<TcpStream>>,
    #[allow(dead_code)]
    host: String,
    #[allow(dead_code)]
    port: u16,
}

#[async_trait]
impl ActiveConnection for MemcachedConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let mut stream = self.stream.lock().await;
        let response = send_command(&mut *stream, query).await?;
        let duration_ms = start.elapsed().as_millis() as u64;

        let lines: Vec<&str> = response.lines().collect();
        let rows: Vec<Vec<serde_json::Value>> = lines
            .iter()
            .map(|line| vec![serde_json::Value::String(line.to_string())])
            .collect();
        let row_count = rows.len();

        Ok(QueryResult {
            columns: vec![ColumnInfo {
                name: "response".to_string(),
                data_type: "string".to_string(),
            }],
            rows,
            row_count,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        Err(DriverError::NotSupported(
            "Memcached does not have a concept of databases".to_string(),
        ))
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        let mut stream = self.stream.lock().await;
        let response = send_command(&mut *stream, "stats items").await?;

        // Parse slab IDs from "STAT items:N:..." lines
        let mut slab_ids: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        for line in response.lines() {
            if let Some(rest) = line.strip_prefix("STAT items:") {
                if let Some(colon_pos) = rest.find(':') {
                    if let Ok(id) = rest[..colon_pos].parse::<u32>() {
                        slab_ids.insert(id);
                    }
                }
            }
        }

        Ok(slab_ids
            .into_iter()
            .map(|id| TableInfo {
                name: format!("slab_{}", id),
                schema: None,
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, _database: &str, table: &str) -> DriverResult<TableSchema> {
        // table is expected to be "slab_N"
        let slab_id: u32 = table
            .strip_prefix("slab_")
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| {
                DriverError::QueryFailed(format!(
                    "Invalid slab table name '{}'; expected 'slab_N'",
                    table
                ))
            })?;

        let mut stream = self.stream.lock().await;
        let command = format!("stats cachedump {} 100", slab_id);
        let response = send_command(&mut *stream, &command).await?;

        let mut columns: Vec<TableColumn> = vec![];
        for line in response.lines() {
            if let Some(rest) = line.strip_prefix("ITEM ") {
                // ITEM key [size b; exptime s]
                let key = rest.split_whitespace().next().unwrap_or("").to_string();
                columns.push(TableColumn {
                    name: key,
                    data_type: "string".to_string(),
                    nullable: true,
                    default_value: None,
                });
            }
        }

        Ok(TableSchema {
            columns,
            indexes: vec![],
            primary_key: None,
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let mut stream = self.stream.lock().await;
        let response = send_command(&mut *stream, "stats").await?;

        let mut version = "unknown".to_string();
        let mut extra_map = serde_json::Map::new();

        for line in response.lines() {
            if let Some(rest) = line.strip_prefix("STAT ") {
                let parts: Vec<&str> = rest.splitn(2, ' ').collect();
                if parts.len() == 2 {
                    let key = parts[0].to_string();
                    let val = parts[1].to_string();
                    if key == "version" {
                        version = val.clone();
                    }
                    extra_map.insert(key, serde_json::Value::String(val));
                }
            }
        }

        Ok(ServerInfo {
            version,
            server_type: "Memcached".to_string(),
            extra: serde_json::Value::Object(extra_map),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        let mut stream = self.stream.lock().await;
        let _ = stream.shutdown().await;
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let mut stream = self.stream.lock().await;
        send_command(&mut *stream, "version")
            .await
            .map(|r| r.starts_with("VERSION "))
            .unwrap_or(false)
    }
}
