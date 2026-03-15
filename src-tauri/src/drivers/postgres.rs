use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use native_tls::TlsConnector;
use postgres_native_tls::MakeTlsConnector;
use tokio::sync::Mutex;
use tokio_postgres::{Client, NoTls};
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult, ServerInfo,
    TableColumn, TableInfo, TableSchema, IndexInfo,
};

use super::traits::*;

pub struct PostgresDriver;

impl PostgresDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_connect_string(config: &ConnectionConfig) -> String {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(5432);
        let database = config.database.as_deref().unwrap_or("postgres");
        let user = config.username.as_deref().unwrap_or("postgres");

        let ssl_mode = config
            .extra
            .get("ssl_mode")
            .and_then(|v| v.as_str())
            .unwrap_or("prefer");

        let mut s = format!(
            "host={} port={} dbname={} user={} sslmode={}",
            host, port, database, user, ssl_mode
        );
        if let Some(pw) = &config.password {
            // Escape backslashes and single quotes per libpq conventions
            let escaped = pw.replace('\\', "\\\\").replace('\'', "\\'");
            s.push_str(&format!(" password='{}'", escaped));
        }
        if let Some(app) = config.extra.get("application_name").and_then(|v| v.as_str()) {
            s.push_str(&format!(" application_name={}", app));
        }
        s
    }
}

impl Default for PostgresDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for PostgresDriver {
    fn driver_type(&self) -> &str {
        "postgres"
    }
    fn display_name(&self) -> &str {
        "PostgreSQL"
    }
    fn default_port(&self) -> Option<u16> {
        Some(5432)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["postgres", "postgresql"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let connect_str = Self::build_connect_string(config);
        let start = Instant::now();

        let ssl_mode = config
            .extra
            .get("ssl_mode")
            .and_then(|v| v.as_str())
            .unwrap_or("prefer");

        let use_tls = !(ssl_mode == "disable" || ssl_mode == "allow" || ssl_mode == "prefer");

        let connect_result: Result<Client, tokio_postgres::Error> = if use_tls {
            let tls = TlsConnector::builder()
                .danger_accept_invalid_certs(ssl_mode == "require")
                .build()
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            let connector = MakeTlsConnector::new(tls);
            match tokio_postgres::connect(&connect_str, connector).await {
                Ok((client, connection)) => {
                    tokio::spawn(async move { let _ = connection.await; });
                    Ok(client)
                }
                Err(e) => Err(e),
            }
        } else {
            match tokio_postgres::connect(&connect_str, NoTls).await {
                Ok((client, connection)) => {
                    tokio::spawn(async move { let _ = connection.await; });
                    Ok(client)
                }
                Err(e) => Err(e),
            }
        };

        match connect_result {
            Ok(client) => {
                let latency = start.elapsed().as_millis() as u64;
                let row = client
                    .query_one("SELECT version()", &[])
                    .await
                    .map_err(|e: tokio_postgres::Error| DriverError::QueryFailed(e.to_string()))?;
                let version: String = row.get(0);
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
        let connect_str = Self::build_connect_string(config);

        let ssl_mode = config
            .extra
            .get("ssl_mode")
            .and_then(|v| v.as_str())
            .unwrap_or("prefer");

        let use_tls = !(ssl_mode == "disable" || ssl_mode == "allow" || ssl_mode == "prefer");

        let client = if use_tls {
            let tls = TlsConnector::builder()
                .danger_accept_invalid_certs(ssl_mode == "require")
                .build()
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            let connector = MakeTlsConnector::new(tls);
            let (client, connection) = tokio_postgres::connect(&connect_str, connector)
                .await
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            tokio::spawn(async move { let _ = connection.await; });
            client
        } else {
            let (client, connection) = tokio_postgres::connect(&connect_str, NoTls)
                .await
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
            tokio::spawn(async move { let _ = connection.await; });
            client
        };

        Ok(Box::new(PostgresConnection {
            client: Arc::new(Mutex::new(client)),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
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
        let port = config.port.unwrap_or(5432);
        let database = config.database.as_deref().unwrap_or("postgres");
        let user = config.username.as_deref().unwrap_or("postgres");

        let auth = if let Some(pw) = &config.password {
            format!("{}:{}", user, pw)
        } else {
            user.to_string()
        };

        let mut uri = format!("postgres://{}@{}:{}/{}", auth, host, port, database);

        let mut params: Vec<String> = vec![];
        if let Some(ssl) = config.extra.get("ssl_mode").and_then(|v| v.as_str()) {
            params.push(format!("sslmode={}", ssl));
        }
        if !params.is_empty() {
            uri.push('?');
            uri.push_str(&params.join("&"));
        }

        Ok(uri)
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![
            ConfigField {
                key: "host".into(),
                label: "Host".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: Some("localhost".into()),
                placeholder: Some("localhost".into()),
                help_text: None,
            },
            ConfigField {
                key: "port".into(),
                label: "Port".into(),
                field_type: ConfigFieldType::Number,
                required: true,
                default_value: Some("5432".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "database".into(),
                label: "Database".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: Some("mydb".into()),
                help_text: None,
            },
            ConfigField {
                key: "username".into(),
                label: "Username".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: Some("postgres".into()),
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
                key: "ssl_mode".into(),
                label: "SSL Mode".into(),
                field_type: ConfigFieldType::Select(vec![
                    "disable".into(),
                    "allow".into(),
                    "prefer".into(),
                    "require".into(),
                    "verify-ca".into(),
                    "verify-full".into(),
                ]),
                required: false,
                default_value: Some("prefer".into()),
                placeholder: None,
                help_text: Some("SSL connection mode".into()),
            },
        ]
    }
}

pub struct PostgresConnection {
    client: Arc<Mutex<Client>>,
}

#[async_trait]
impl ActiveConnection for PostgresConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let client = self.client.lock().await;
        let start = Instant::now();
        let rows = client
            .query(query, &[])
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        let columns: Vec<ColumnInfo> = if let Some(first) = rows.first() {
            first
                .columns()
                .iter()
                .map(|c| ColumnInfo {
                    name: c.name().to_string(),
                    data_type: format!("{:?}", c.type_()),
                })
                .collect()
        } else {
            vec![]
        };

        let row_count = rows.len();
        let result_rows: Vec<Vec<serde_json::Value>> = rows
            .iter()
            .map(|row| {
                row.columns()
                    .iter()
                    .enumerate()
                    .map(|(i, col)| pg_value_to_json(row, i, col.type_()))
                    .collect()
            })
            .collect();

        Ok(QueryResult {
            columns,
            rows: result_rows,
            row_count,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let client = self.client.lock().await;
        let rows = client
            .query(
                "SELECT datname, pg_database_size(datname) FROM pg_database WHERE datistemplate = false ORDER BY datname",
                &[],
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(rows
            .iter()
            .map(|row| {
                let name: String = row.get(0);
                let size: Option<i64> = row.try_get(1).ok();
                DatabaseInfo {
                    name,
                    size_bytes: size.map(|s| s as u64),
                }
            })
            .collect())
    }

    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>> {
        let client = self.client.lock().await;
        let rows = client
            .query(
                "SELECT schemaname, tablename, \
                 pg_total_relation_size(quote_ident(schemaname)||'.'||quote_ident(tablename)) \
                 FROM pg_tables \
                 WHERE schemaname NOT IN ('pg_catalog', 'information_schema') \
                 ORDER BY schemaname, tablename",
                &[],
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let _ = database; // Connected to current DB

        Ok(rows
            .iter()
            .map(|row| {
                let schema: String = row.get(0);
                let name: String = row.get(1);
                let size: Option<i64> = row.try_get(2).ok();
                TableInfo {
                    name,
                    schema: Some(schema),
                    row_count: None,
                    size_bytes: size.map(|s| s as u64),
                }
            })
            .collect())
    }

    async fn describe_table(&self, _database: &str, table: &str) -> DriverResult<TableSchema> {
        let client = self.client.lock().await;

        let (schema, table_name) = if table.contains('.') {
            let parts: Vec<&str> = table.splitn(2, '.').collect();
            (parts[0].to_string(), parts[1].to_string())
        } else {
            ("public".to_string(), table.to_string())
        };

        let col_rows = client
            .query(
                "SELECT column_name, data_type, is_nullable, column_default \
                 FROM information_schema.columns \
                 WHERE table_schema = $1 AND table_name = $2 \
                 ORDER BY ordinal_position",
                &[&schema, &table_name],
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let columns = col_rows
            .iter()
            .map(|row| {
                let nullable: String = row.get(2);
                TableColumn {
                    name: row.get(0),
                    data_type: row.get(1),
                    nullable: nullable == "YES",
                    default_value: row.get(3),
                }
            })
            .collect();

        let idx_rows = client
            .query(
                "SELECT i.relname, array_agg(a.attname ORDER BY k.n), ix.indisunique \
                 FROM pg_index ix \
                 JOIN pg_class t ON t.oid = ix.indrelid \
                 JOIN pg_class i ON i.oid = ix.indexrelid \
                 JOIN pg_namespace n ON n.oid = t.relnamespace \
                 JOIN LATERAL unnest(ix.indkey) WITH ORDINALITY AS k(attnum, n) ON TRUE \
                 JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = k.attnum \
                 WHERE n.nspname = $1 AND t.relname = $2 \
                 GROUP BY i.relname, ix.indisunique",
                &[&schema, &table_name],
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let indexes = idx_rows
            .iter()
            .map(|row| {
                let columns_arr: Vec<String> = row.get(1);
                IndexInfo {
                    name: row.get(0),
                    columns: columns_arr,
                    unique: row.get(2),
                }
            })
            .collect();

        let pk_rows = client
            .query(
                "SELECT kcu.column_name \
                 FROM information_schema.table_constraints tc \
                 JOIN information_schema.key_column_usage kcu \
                     ON tc.constraint_name = kcu.constraint_name \
                     AND tc.table_schema = kcu.table_schema \
                 WHERE tc.constraint_type = 'PRIMARY KEY' \
                     AND tc.table_schema = $1 AND tc.table_name = $2 \
                 ORDER BY kcu.ordinal_position",
                &[&schema, &table_name],
            )
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let primary_key: Vec<String> = pk_rows.iter().map(|row| row.get(0)).collect();

        Ok(TableSchema {
            columns,
            indexes,
            primary_key: if primary_key.is_empty() {
                None
            } else {
                Some(primary_key)
            },
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let client = self.client.lock().await;
        let row = client
            .query_one("SELECT version(), current_database(), current_user", &[])
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        let version: String = row.get(0);
        let database: String = row.get(1);
        let user: String = row.get(2);
        Ok(ServerInfo {
            version: version.clone(),
            server_type: "PostgreSQL".to_string(),
            extra: serde_json::json!({
                "database": database,
                "user": user,
                "full_version": version,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let client = self.client.lock().await;
        client.query_one("SELECT 1", &[]).await.is_ok()
    }
}

fn pg_value_to_json(
    row: &tokio_postgres::Row,
    idx: usize,
    _type_: &tokio_postgres::types::Type,
) -> serde_json::Value {
    use tokio_postgres::types::Type;

    match _type_ {
        &Type::BOOL => row
            .try_get::<_, bool>(idx)
            .map(|v| serde_json::Value::Bool(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::INT2 => row
            .try_get::<_, i16>(idx)
            .map(|v| serde_json::json!(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::INT4 => row
            .try_get::<_, i32>(idx)
            .map(|v| serde_json::json!(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::INT8 => row
            .try_get::<_, i64>(idx)
            .map(|v| serde_json::json!(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::FLOAT4 => row
            .try_get::<_, f32>(idx)
            .map(|v| serde_json::json!(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::FLOAT8 => row
            .try_get::<_, f64>(idx)
            .map(|v| serde_json::json!(v))
            .unwrap_or(serde_json::Value::Null),
        &Type::JSON | &Type::JSONB => row
            .try_get::<_, serde_json::Value>(idx)
            .unwrap_or(serde_json::Value::Null),
        _ => row
            .try_get::<_, String>(idx)
            .map(|v| serde_json::Value::String(v))
            .unwrap_or(serde_json::Value::Null),
    }
}
