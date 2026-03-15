use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use tokio::sync::Mutex;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, IndexInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

/// Sanitize a SQL identifier by removing double quotes to prevent injection.
fn sanitize_identifier(name: &str) -> String {
    name.replace('"', "")
}

pub struct SqliteDriver;

impl SqliteDriver {
    pub fn new() -> Self {
        Self
    }

    fn get_path(config: &ConnectionConfig) -> String {
        // Check extra["path"] first, then fall back to database field
        if let Some(path) = config.extra.get("path").and_then(|v| v.as_str()) {
            path.to_string()
        } else {
            config.database.clone().unwrap_or_else(|| ":memory:".to_string())
        }
    }
}

impl Default for SqliteDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for SqliteDriver {
    fn driver_type(&self) -> &str {
        "sqlite"
    }
    fn display_name(&self) -> &str {
        "SQLite"
    }
    fn default_port(&self) -> Option<u16> {
        None
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["sqlite", "file"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let path = Self::get_path(config);
        let start = Instant::now();
        let result = tokio::task::spawn_blocking(move || {
            let conn = rusqlite::Connection::open(&path)
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            let result: rusqlite::Result<String> =
                conn.query_row("PRAGMA integrity_check", [], |row| row.get(0));
            result.map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))?;

        let latency = start.elapsed().as_millis() as u64;
        match result {
            Ok(status) => Ok(ConnectionTestResult {
                success: status == "ok",
                latency_ms: Some(latency),
                server_version: None,
                error: if status == "ok" {
                    None
                } else {
                    Some(status)
                },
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
        let path = Self::get_path(config);
        let conn = tokio::task::spawn_blocking(move || {
            rusqlite::Connection::open(&path)
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(Box::new(SqliteConnection {
            conn: Arc::new(Mutex::new(conn)),
            path: Self::get_path(config),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let path = if let Some(stripped) = uri.strip_prefix("sqlite://") {
            stripped.to_string()
        } else if let Some(stripped) = uri.strip_prefix("file:") {
            stripped.to_string()
        } else {
            uri.to_string()
        };

        Ok(ConnectionConfig {
            host: None,
            port: None,
            database: Some(path.clone()),
            username: None,
            password: None,
            extra: serde_json::json!({ "path": path }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        let path = Self::get_path(config);
        Ok(format!("sqlite://{}", path))
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![ConfigField {
            key: "path".into(),
            label: "Database File".into(),
            field_type: ConfigFieldType::FilePath,
            required: true,
            default_value: None,
            placeholder: Some("/path/to/db.sqlite".into()),
            help_text: Some("Path to the SQLite database file".into()),
        }]
    }
}

pub struct SqliteConnection {
    conn: Arc<Mutex<rusqlite::Connection>>,
    path: String,
}

fn rusqlite_value_to_json(val: rusqlite::types::ValueRef) -> serde_json::Value {
    match val {
        rusqlite::types::ValueRef::Null => serde_json::Value::Null,
        rusqlite::types::ValueRef::Integer(i) => serde_json::json!(i),
        rusqlite::types::ValueRef::Real(f) => serde_json::json!(f),
        rusqlite::types::ValueRef::Text(t) => {
            serde_json::Value::String(String::from_utf8_lossy(t).into_owned())
        }
        rusqlite::types::ValueRef::Blob(b) => {
            let hex_str: String = b.iter().map(|byte| format!("{:02x}", byte)).collect();
            serde_json::Value::String(format!("0x{}", hex_str))
        }
    }
}

#[async_trait]
impl ActiveConnection for SqliteConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let query = query.to_string();
        let conn = self.conn.clone();
        let start = Instant::now();

        let result = tokio::task::spawn_blocking(move || {
            let conn = conn.blocking_lock();
            let mut stmt = conn
                .prepare(&query)
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

            let col_names: Vec<String> = stmt
                .column_names()
                .into_iter()
                .map(|s| s.to_string())
                .collect();

            let col_count = col_names.len();
            let columns: Vec<ColumnInfo> = col_names
                .iter()
                .map(|name| ColumnInfo {
                    name: name.clone(),
                    data_type: "text".to_string(),
                })
                .collect();

            let rows: Vec<Vec<serde_json::Value>> = stmt
                .query_map([], |row| {
                    let vals: Vec<serde_json::Value> = (0..col_count)
                        .map(|i| rusqlite_value_to_json(row.get_ref_unwrap(i)))
                        .collect();
                    Ok(vals)
                })
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?
                .filter_map(|r| r.ok())
                .collect();

            let row_count = rows.len();
            Ok::<_, DriverError>((columns, rows, row_count))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        let duration_ms = start.elapsed().as_millis() as u64;
        Ok(QueryResult {
            columns: result.0,
            rows: result.1,
            row_count: result.2,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let filename = Path::new(&self.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&self.path)
            .to_string();
        Ok(vec![DatabaseInfo {
            name: filename,
            size_bytes: std::fs::metadata(&self.path).ok().map(|m| m.len()),
        }])
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        let conn = self.conn.clone();
        let tables = tokio::task::spawn_blocking(move || {
            let conn = conn.blocking_lock();
            let mut stmt = conn
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name",
                )
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
            let rows: Vec<String> = stmt
                .query_map([], |row| row.get(0))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?
                .filter_map(|r| r.ok())
                .collect();
            Ok::<_, DriverError>(rows)
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(tables
            .into_iter()
            .map(|name| TableInfo {
                name,
                schema: None,
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, _database: &str, table: &str) -> DriverResult<TableSchema> {
        let table = table.to_string();
        let conn = self.conn.clone();

        tokio::task::spawn_blocking(move || {
            let conn = conn.blocking_lock();

            // PRAGMA table_info
            let mut stmt = conn
                .prepare(&format!("PRAGMA table_info(\"{}\")", sanitize_identifier(&table)))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

            let mut primary_key_cols: Vec<String> = vec![];
            let columns: Vec<TableColumn> = stmt
                .query_map([], |row| {
                    let name: String = row.get(1)?;
                    let data_type: String = row.get(2)?;
                    let not_null: i64 = row.get(3)?;
                    let default_value: Option<String> = row.get(4)?;
                    let pk: i64 = row.get(5)?;
                    Ok((name, data_type, not_null, default_value, pk))
                })
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?
                .filter_map(|r| r.ok())
                .map(|(name, data_type, not_null, default_value, pk)| {
                    if pk > 0 {
                        primary_key_cols.push(name.clone());
                    }
                    TableColumn {
                        name,
                        data_type,
                        nullable: not_null == 0,
                        default_value,
                    }
                })
                .collect();

            // PRAGMA index_list
            let mut idx_stmt = conn
                .prepare(&format!("PRAGMA index_list(\"{}\")", sanitize_identifier(&table)))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

            let index_entries: Vec<(i64, String, bool)> = idx_stmt
                .query_map([], |row| {
                    let seq: i64 = row.get(0)?;
                    let name: String = row.get(1)?;
                    let unique: bool = row.get::<_, i64>(2)? != 0;
                    Ok((seq, name, unique))
                })
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?
                .filter_map(|r| r.ok())
                .collect();

            let mut indexes: Vec<IndexInfo> = vec![];
            for (_seq, idx_name, unique) in index_entries {
                let mut col_stmt = conn
                    .prepare(&format!("PRAGMA index_info(\"{}\")", sanitize_identifier(&idx_name)))
                    .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
                let cols: Vec<String> = col_stmt
                    .query_map([], |row| {
                        let col_name: String = row.get(2)?;
                        Ok(col_name)
                    })
                    .map_err(|e| DriverError::QueryFailed(e.to_string()))?
                    .filter_map(|r| r.ok())
                    .collect();
                indexes.push(IndexInfo {
                    name: idx_name,
                    columns: cols,
                    unique,
                });
            }

            Ok::<_, DriverError>(TableSchema {
                columns,
                indexes,
                primary_key: if primary_key_cols.is_empty() {
                    None
                } else {
                    Some(primary_key_cols)
                },
            })
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))?
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let conn = self.conn.clone();
        let path = self.path.clone();
        let version = tokio::task::spawn_blocking(move || {
            let conn = conn.blocking_lock();
            let version: String = conn
                .query_row("SELECT sqlite_version()", [], |row| row.get(0))
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
            Ok::<_, DriverError>(version)
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(ServerInfo {
            version: version.clone(),
            server_type: "SQLite".to_string(),
            extra: serde_json::json!({
                "path": path,
                "sqlite_version": version,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let conn = self.conn.clone();
        tokio::task::spawn_blocking(move || {
            let conn = conn.blocking_lock();
            conn.execute("SELECT 1", []).is_ok()
        })
        .await
        .unwrap_or(false)
    }
}
