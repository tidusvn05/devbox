use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use tokio::sync::Mutex;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct RedisDriver;

impl RedisDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_url(config: &ConnectionConfig) -> String {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(6379);
        let db_index = config
            .database
            .as_deref()
            .unwrap_or("0");

        match &config.password {
            Some(pass) => format!("redis://:{}@{}:{}/{}", pass, host, port, db_index),
            None => format!("redis://{}:{}/{}", host, port, db_index),
        }
    }
}

impl Default for RedisDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for RedisDriver {
    fn driver_type(&self) -> &str {
        "redis"
    }
    fn display_name(&self) -> &str {
        "Redis / Valkey"
    }
    fn default_port(&self) -> Option<u16> {
        Some(6379)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["redis", "rediss"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let url = Self::build_url(config);
        let start = Instant::now();
        let client = redis::Client::open(url.as_str())
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
        match client.get_multiplexed_async_connection().await {
            Ok(mut conn) => {
                let latency = start.elapsed().as_millis() as u64;
                let pong: redis::RedisResult<String> = redis::cmd("PING").query_async(&mut conn).await;
                match pong {
                    Ok(response) => Ok(ConnectionTestResult {
                        success: true,
                        latency_ms: Some(latency),
                        server_version: Some(response),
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
        let url = Self::build_url(config);
        let client = redis::Client::open(url.as_str())
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
        let conn = client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
        Ok(Box::new(RedisConnection {
            conn: Arc::new(Mutex::new(conn)),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let password = url.password().map(|s| s.to_string());
        // db index from path
        let database = url
            .path()
            .trim_start_matches('/')
            .split('?')
            .next()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .or_else(|| Some("0".to_string()));

        Ok(ConnectionConfig {
            host,
            port,
            database,
            username: None,
            password,
            extra: serde_json::json!({}),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        Ok(Self::build_url(config))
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
                default_value: Some("6379".into()),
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
                key: "database".into(),
                label: "Database Index".into(),
                field_type: ConfigFieldType::Number,
                required: false,
                default_value: Some("0".into()),
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct RedisConnection {
    conn: Arc<Mutex<redis::aio::MultiplexedConnection>>,
}

#[async_trait]
impl ActiveConnection for RedisConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parts: Vec<&str> = query.split_whitespace().collect();
        if parts.is_empty() {
            return Err(DriverError::QueryFailed("Empty command".to_string()));
        }

        let mut conn = self.conn.lock().await;
        let mut cmd = redis::cmd(parts[0]);
        for arg in &parts[1..] {
            cmd.arg(*arg);
        }

        let result: redis::RedisResult<redis::Value> = cmd.query_async(&mut *conn).await;
        let duration_ms = start.elapsed().as_millis() as u64;

        match result {
            Ok(val) => {
                let json_val = redis_value_to_json(&val);
                Ok(QueryResult {
                    columns: vec![ColumnInfo {
                        name: "result".to_string(),
                        data_type: "string".to_string(),
                    }],
                    rows: vec![vec![json_val]],
                    row_count: 1,
                    duration_ms,
                })
            }
            Err(e) => Err(DriverError::QueryFailed(e.to_string())),
        }
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        // Redis has databases 0-15 by default
        Ok((0u8..=15)
            .map(|i| DatabaseInfo {
                name: format!("db{}", i),
                size_bytes: None,
            })
            .collect())
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        let mut conn = self.conn.lock().await;

        // Use SCAN instead of KEYS * to avoid blocking the Redis server
        let mut cursor: u64 = 0;
        let mut all_keys: Vec<String> = Vec::new();
        let max_keys = 1000usize;

        loop {
            let (next_cursor, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("COUNT")
                .arg(100)
                .query_async(&mut *conn)
                .await
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

            all_keys.extend(keys);
            cursor = next_cursor;

            if cursor == 0 || all_keys.len() >= max_keys {
                break;
            }
        }

        all_keys.truncate(max_keys);
        Ok(all_keys
            .into_iter()
            .map(|name| TableInfo {
                name,
                schema: None,
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, _database: &str, key: &str) -> DriverResult<TableSchema> {
        let mut conn = self.conn.lock().await;
        let key_type: String = redis::cmd("TYPE")
            .arg(key)
            .query_async(&mut *conn)
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut *conn)
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(TableSchema {
            columns: vec![
                TableColumn {
                    name: "key".to_string(),
                    data_type: "string".to_string(),
                    nullable: false,
                    default_value: None,
                },
                TableColumn {
                    name: "type".to_string(),
                    data_type: "string".to_string(),
                    nullable: false,
                    default_value: Some(key_type),
                },
                TableColumn {
                    name: "ttl".to_string(),
                    data_type: "integer".to_string(),
                    nullable: true,
                    default_value: Some(ttl.to_string()),
                },
            ],
            indexes: vec![],
            primary_key: Some(vec!["key".to_string()]),
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let mut conn = self.conn.lock().await;
        let info: String = redis::cmd("INFO")
            .arg("server")
            .query_async(&mut *conn)
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        // Parse version from INFO output
        let version = info
            .lines()
            .find(|l| l.starts_with("redis_version:"))
            .and_then(|l| l.split(':').nth(1))
            .unwrap_or("unknown")
            .trim()
            .to_string();

        Ok(ServerInfo {
            version: version.clone(),
            server_type: "Redis".to_string(),
            extra: serde_json::json!({
                "version": version,
                "info": info,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let mut conn = self.conn.lock().await;
        let result: redis::RedisResult<String> =
            redis::cmd("PING").query_async(&mut *conn).await;
        result.is_ok()
    }
}

fn redis_value_to_json(val: &redis::Value) -> serde_json::Value {
    match val {
        redis::Value::Nil => serde_json::Value::Null,
        redis::Value::Int(i) => serde_json::json!(i),
        redis::Value::BulkString(bytes) => {
            if let Ok(s) = std::str::from_utf8(bytes) {
                serde_json::Value::String(s.to_string())
            } else {
                serde_json::Value::String(format!("<binary {} bytes>", bytes.len()))
            }
        }
        redis::Value::Array(arr) => {
            serde_json::Value::Array(arr.iter().map(redis_value_to_json).collect())
        }
        redis::Value::SimpleString(s) => serde_json::Value::String(s.clone()),
        redis::Value::Okay => serde_json::Value::String("OK".to_string()),
        redis::Value::Map(pairs) => {
            let mut map = serde_json::Map::new();
            for (k, v) in pairs {
                let key = match k {
                    redis::Value::BulkString(b) => String::from_utf8_lossy(b).to_string(),
                    redis::Value::SimpleString(s) => s.clone(),
                    other => format!("{:?}", other),
                };
                map.insert(key, redis_value_to_json(v));
            }
            serde_json::Value::Object(map)
        }
        redis::Value::Boolean(b) => serde_json::Value::Bool(*b),
        redis::Value::Double(f) => serde_json::json!(f),
        redis::Value::BigNumber(n) => serde_json::Value::String(n.to_string()),
        redis::Value::VerbatimString { text, .. } => serde_json::Value::String(text.clone()),
        redis::Value::Set(items) => {
            serde_json::Value::Array(items.iter().map(redis_value_to_json).collect())
        }
        redis::Value::Attribute { data, .. } => redis_value_to_json(data),
        redis::Value::Push { data, .. } => {
            serde_json::Value::Array(data.iter().map(redis_value_to_json).collect())
        }
        redis::Value::ServerError(e) => serde_json::Value::String(format!("{:?}", e)),
    }
}
