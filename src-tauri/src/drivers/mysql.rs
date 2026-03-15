use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use mysql_async::{prelude::Queryable, Opts, Pool, Value as MysqlValue};
use tokio::sync::Mutex;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, IndexInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

/// Sanitize a SQL identifier by removing backticks to prevent SQL injection.
fn sanitize_identifier(name: &str) -> String {
    name.replace('`', "")
}

pub struct MysqlDriver;

impl MysqlDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_opts(config: &ConnectionConfig) -> Opts {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(3306);
        let database = config.database.as_deref().unwrap_or("");
        let user = config.username.as_deref().unwrap_or("root");

        let mut url = format!("mysql://{}@{}:{}/{}", user, host, port, database);
        if let Some(pw) = &config.password {
            url = format!("mysql://{}:{}@{}:{}/{}", user, pw, host, port, database);
        }

        Opts::from_url(&url).unwrap_or_else(|_| {
            mysql_async::OptsBuilder::default()
                .ip_or_hostname(host)
                .tcp_port(port)
                .user(Some(user))
                .db_name(Some(database))
                .into()
        })
    }
}

impl Default for MysqlDriver {
    fn default() -> Self {
        Self::new()
    }
}

fn mysql_value_to_json(val: MysqlValue) -> serde_json::Value {
    match val {
        MysqlValue::NULL => serde_json::Value::Null,
        MysqlValue::Bytes(b) => {
            if let Ok(s) = String::from_utf8(b.clone()) {
                serde_json::Value::String(s)
            } else {
                let hex_str: String = b.iter().map(|byte| format!("{:02x}", byte)).collect();
                serde_json::Value::String(format!("0x{}", hex_str))
            }
        }
        MysqlValue::Int(i) => serde_json::json!(i),
        MysqlValue::UInt(u) => serde_json::json!(u),
        MysqlValue::Float(f) => serde_json::json!(f),
        MysqlValue::Double(d) => serde_json::json!(d),
        MysqlValue::Date(year, month, day, hour, min, sec, _micro) => {
            serde_json::Value::String(format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                year, month, day, hour, min, sec
            ))
        }
        MysqlValue::Time(neg, days, hours, min, sec, _micro) => {
            let sign = if neg { "-" } else { "" };
            serde_json::Value::String(format!(
                "{}{}:{:02}:{:02}",
                sign,
                days * 24 + hours as u32,
                min,
                sec
            ))
        }
    }
}

#[async_trait]
impl ConnectionDriver for MysqlDriver {
    fn driver_type(&self) -> &str {
        "mysql"
    }
    fn display_name(&self) -> &str {
        "MySQL / MariaDB"
    }
    fn default_port(&self) -> Option<u16> {
        Some(3306)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["mysql", "mariadb"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let opts = Self::build_opts(config);
        let start = Instant::now();
        let pool = Pool::new(opts);
        match pool.get_conn().await {
            Ok(mut conn) => {
                let latency = start.elapsed().as_millis() as u64;
                let rows: Vec<(String,)> = conn
                    .exec("SELECT version()", ())
                    .await
                    .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
                let version = rows.into_iter().next().map(|(v,)| v);
                let _ = pool.disconnect().await;
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: version,
                    error: None,
                })
            }
            Err(e) => {
                let _ = pool.disconnect().await;
                Ok(ConnectionTestResult {
                    success: false,
                    latency_ms: None,
                    server_version: None,
                    error: Some(e.to_string()),
                })
            }
        }
    }

    async fn connect(&self, config: &ConnectionConfig) -> DriverResult<Box<dyn ActiveConnection>> {
        let opts = Self::build_opts(config);
        let pool = Pool::new(opts);
        let conn = pool
            .get_conn()
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
        Ok(Box::new(MysqlConnection {
            conn: Arc::new(Mutex::new(conn)),
            pool,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        // Normalize mariadb:// -> mysql://
        let normalized = if uri.starts_with("mariadb://") {
            uri.replacen("mariadb://", "mysql://", 1)
        } else {
            uri.to_string()
        };
        let url = Url::parse(&normalized).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let database = url
            .path()
            .trim_start_matches('/')
            .split('?')
            .next()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        let username = if url.username().is_empty() {
            None
        } else {
            Some(url.username().to_string())
        };
        let password = url.password().map(|s| s.to_string());

        let mut extra = serde_json::json!({});
        for (k, v) in url.query_pairs() {
            extra[k.as_ref()] = serde_json::Value::String(v.into_owned());
        }

        Ok(ConnectionConfig {
            host,
            port,
            database,
            username,
            password,
            extra,
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(3306);
        let database = config.database.as_deref().unwrap_or("");
        let user = config.username.as_deref().unwrap_or("root");

        let auth = if let Some(pw) = &config.password {
            format!("{}:{}", user, pw)
        } else {
            user.to_string()
        };

        Ok(format!("mysql://{}@{}:{}/{}", auth, host, port, database))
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
                default_value: Some("3306".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "database".into(),
                label: "Database".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "username".into(),
                label: "Username".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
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
        ]
    }
}

pub struct MysqlConnection {
    conn: Arc<Mutex<mysql_async::Conn>>,
    pool: Pool,
}

#[async_trait]
impl ActiveConnection for MysqlConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let mut conn = self.conn.lock().await;
        let start = Instant::now();

        let result = conn
            .exec_iter(query, ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let columns_meta: Vec<mysql_async::Column> = result.columns_ref().to_vec();
        let columns: Vec<ColumnInfo> = columns_meta
            .iter()
            .map(|c| ColumnInfo {
                name: c.name_str().to_string(),
                data_type: format!("{:?}", c.column_type()),
            })
            .collect();

        let raw_rows: Vec<Vec<MysqlValue>> = result
            .map_and_drop(|row| row.unwrap())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;
        let row_count = raw_rows.len();
        let rows: Vec<Vec<serde_json::Value>> = raw_rows
            .into_iter()
            .map(|row| row.into_iter().map(mysql_value_to_json).collect())
            .collect();

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let mut conn = self.conn.lock().await;
        let rows: Vec<(String,)> = conn
            .exec("SHOW DATABASES", ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|(name,)| DatabaseInfo {
                name,
                size_bytes: None,
            })
            .collect())
    }

    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>> {
        let mut conn = self.conn.lock().await;
        let query = format!("SHOW TABLES FROM `{}`", sanitize_identifier(database));
        let rows: Vec<(String,)> = conn
            .exec(&query, ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|(name,)| TableInfo {
                name,
                schema: Some(database.to_string()),
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, database: &str, table: &str) -> DriverResult<TableSchema> {
        let mut conn = self.conn.lock().await;

        let desc_query = format!("DESCRIBE `{}`.`{}`", sanitize_identifier(database), sanitize_identifier(table));
        let desc_rows: Vec<mysql_async::Row> = conn
            .exec(&desc_query, ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let mut primary_key_cols: Vec<String> = vec![];
        let columns: Vec<TableColumn> = desc_rows
            .into_iter()
            .map(|row| {
                let name: String = row.get(0).unwrap_or_default();
                let data_type: String = row.get(1).unwrap_or_default();
                let nullable_str: String = row.get(2).unwrap_or_default();
                let key_str: String = row.get(3).unwrap_or_default();
                let default_val: Option<String> = row.get(4);
                let nullable = nullable_str.to_uppercase() == "YES";
                if key_str == "PRI" {
                    primary_key_cols.push(name.clone());
                }
                TableColumn {
                    name,
                    data_type,
                    nullable,
                    default_value: default_val,
                }
            })
            .collect();

        let idx_query = format!("SHOW INDEX FROM `{}`.`{}`", sanitize_identifier(database), sanitize_identifier(table));
        let idx_rows: Vec<mysql_async::Row> = conn
            .exec(&idx_query, ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let mut index_map: std::collections::HashMap<String, (bool, Vec<(u32, String)>)> =
            std::collections::HashMap::new();
        for row in idx_rows {
            let non_unique: i64 = row.get(1).unwrap_or(1);
            let key_name: String = row.get(2).unwrap_or_default();
            let seq_in_index: u32 = row.get(3).unwrap_or(1);
            let col_name: String = row.get(4).unwrap_or_default();
            let entry = index_map
                .entry(key_name)
                .or_insert((non_unique == 0, vec![]));
            entry.1.push((seq_in_index, col_name));
        }

        let mut indexes: Vec<IndexInfo> = index_map
            .into_iter()
            .map(|(name, (unique, mut cols))| {
                cols.sort_by_key(|(seq, _)| *seq);
                IndexInfo {
                    name,
                    columns: cols.into_iter().map(|(_, c)| c).collect(),
                    unique,
                }
            })
            .collect();
        indexes.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(TableSchema {
            columns,
            indexes,
            primary_key: if primary_key_cols.is_empty() {
                None
            } else {
                Some(primary_key_cols)
            },
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let mut conn = self.conn.lock().await;
        let rows: Vec<(String, String)> = conn
            .exec("SELECT version(), @@hostname", ())
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        let (version, hostname) = rows.into_iter().next().unwrap_or_default();
        Ok(ServerInfo {
            version: version.clone(),
            server_type: "MySQL".to_string(),
            extra: serde_json::json!({
                "hostname": hostname,
                "full_version": version,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        let _ = self.pool.clone().disconnect().await;
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let mut conn = self.conn.lock().await;
        conn.exec_drop("SELECT 1", ()).await.is_ok()
    }
}
