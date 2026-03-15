use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use mongodb::{
    bson::{doc, Document},
    options::ClientOptions,
    Client,
};

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, IndexInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct MongoDriver;

impl MongoDriver {
    pub fn new() -> Self {
        Self
    }

    fn build_connection_string(config: &ConnectionConfig) -> String {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(27017);

        match (&config.username, &config.password) {
            (Some(user), Some(pass)) => {
                let db = config.database.as_deref().unwrap_or("admin");
                format!("mongodb://{}:{}@{}:{}/{}", user, pass, host, port, db)
            }
            (Some(user), None) => {
                format!("mongodb://{}@{}:{}", user, host, port)
            }
            _ => format!("mongodb://{}:{}", host, port),
        }
    }
}

impl Default for MongoDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for MongoDriver {
    fn driver_type(&self) -> &str {
        "mongodb"
    }
    fn display_name(&self) -> &str {
        "MongoDB"
    }
    fn default_port(&self) -> Option<u16> {
        Some(27017)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["mongodb", "mongodb+srv"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let conn_str = Self::build_connection_string(config);
        let start = Instant::now();

        match ClientOptions::parse(&conn_str).await {
            Ok(opts) => match Client::with_options(opts) {
                Ok(client) => {
                    let db = client.database("admin");
                    match db.run_command(doc! { "ping": 1 }).await {
                        Ok(_) => {
                            let latency = start.elapsed().as_millis() as u64;
                            let version = db
                                .run_command(doc! { "buildInfo": 1 })
                                .await
                                .ok()
                                .and_then(|d| d.get_str("version").ok().map(|s| s.to_string()));
                            Ok(ConnectionTestResult {
                                success: true,
                                latency_ms: Some(latency),
                                server_version: version,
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
                Err(e) => Ok(ConnectionTestResult {
                    success: false,
                    latency_ms: None,
                    server_version: None,
                    error: Some(e.to_string()),
                }),
            },
            Err(e) => Ok(ConnectionTestResult {
                success: false,
                latency_ms: None,
                server_version: None,
                error: Some(e.to_string()),
            }),
        }
    }

    async fn connect(&self, config: &ConnectionConfig) -> DriverResult<Box<dyn ActiveConnection>> {
        let conn_str = Self::build_connection_string(config);
        let opts = ClientOptions::parse(&conn_str)
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;
        let client =
            Client::with_options(opts).map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        client
            .database("admin")
            .run_command(doc! { "ping": 1 })
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        let default_db = config.database.clone().unwrap_or_else(|| "admin".to_string());

        Ok(Box::new(MongoConnection {
            client: Arc::new(client),
            default_db,
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        // Parse manually to avoid async in parse_uri
        let url = url::Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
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

        Ok(ConnectionConfig {
            host,
            port,
            database,
            username,
            password,
            extra: serde_json::json!({}),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        Ok(Self::build_connection_string(config))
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
                default_value: Some("27017".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "database".into(),
                label: "Database".into(),
                field_type: ConfigFieldType::Text,
                required: false,
                default_value: Some("admin".into()),
                placeholder: None,
                help_text: None,
            },
            ConfigField {
                key: "username".into(),
                label: "Username".into(),
                field_type: ConfigFieldType::Text,
                required: false,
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

pub struct MongoConnection {
    client: Arc<Client>,
    default_db: String,
}

fn bson_to_json(val: &mongodb::bson::Bson) -> serde_json::Value {
    use mongodb::bson::Bson;
    match val {
        Bson::Null => serde_json::Value::Null,
        Bson::Boolean(b) => serde_json::Value::Bool(*b),
        Bson::Int32(i) => serde_json::json!(i),
        Bson::Int64(i) => serde_json::json!(i),
        Bson::Double(f) => serde_json::json!(f),
        Bson::String(s) => serde_json::Value::String(s.clone()),
        Bson::ObjectId(oid) => serde_json::Value::String(oid.to_hex()),
        Bson::DateTime(dt) => serde_json::Value::String(dt.to_string()),
        Bson::Array(arr) => serde_json::Value::Array(arr.iter().map(bson_to_json).collect()),
        Bson::Document(doc) => {
            let mut map = serde_json::Map::new();
            for (k, v) in doc {
                map.insert(k.clone(), bson_to_json(v));
            }
            serde_json::Value::Object(map)
        }
        other => serde_json::Value::String(other.to_string()),
    }
}

#[async_trait]
impl ActiveConnection for MongoConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let collection_name = parsed
            .get("find")
            .and_then(|v| v.as_str())
            .or_else(|| parsed.get("collection").and_then(|v| v.as_str()))
            .ok_or_else(|| {
                DriverError::QueryFailed(
                    "Query must have 'find' field with collection name".to_string(),
                )
            })?
            .to_string();

        let db_name = parsed
            .get("db")
            .and_then(|v| v.as_str())
            .unwrap_or(&self.default_db)
            .to_string();

        let limit = parsed
            .get("limit")
            .and_then(|v| v.as_i64())
            .unwrap_or(100);

        let filter_doc: Document = if let Some(filter) = parsed.get("filter") {
            mongodb::bson::to_document(filter)
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?
        } else {
            doc! {}
        };

        let collection = self
            .client
            .database(&db_name)
            .collection::<Document>(&collection_name);
        let mut find_opts = mongodb::options::FindOptions::default();
        find_opts.limit = Some(limit);

        let mut cursor = collection
            .find(filter_doc)
            .with_options(find_opts)
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let mut docs: Vec<Document> = vec![];
        loop {
            match cursor.advance().await {
                Ok(true) => {
                    if let Ok(doc) = cursor.deserialize_current() {
                        docs.push(doc);
                    }
                }
                Ok(false) => break,
                Err(e) => return Err(DriverError::QueryFailed(e.to_string())),
            }
        }

        let columns: Vec<ColumnInfo> = if let Some(first_doc) = docs.first() {
            first_doc
                .keys()
                .map(|k| ColumnInfo {
                    name: k.clone(),
                    data_type: "bson".to_string(),
                })
                .collect()
        } else {
            vec![ColumnInfo {
                name: "document".to_string(),
                data_type: "bson".to_string(),
            }]
        };

        let col_count = columns.len();
        let rows: Vec<Vec<serde_json::Value>> = docs
            .iter()
            .map(|doc| {
                if col_count == 0 {
                    vec![]
                } else {
                    columns
                        .iter()
                        .map(|c| {
                            doc.get(&c.name)
                                .map(bson_to_json)
                                .unwrap_or(serde_json::Value::Null)
                        })
                        .collect()
                }
            })
            .collect();

        let row_count = rows.len();
        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let names = self
            .client
            .list_database_names()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        Ok(names
            .into_iter()
            .map(|name| DatabaseInfo {
                name,
                size_bytes: None,
            })
            .collect())
    }

    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>> {
        let db = self.client.database(database);
        let names = db
            .list_collection_names()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;
        Ok(names
            .into_iter()
            .map(|name| TableInfo {
                name,
                schema: Some(database.to_string()),
                row_count: None,
                size_bytes: None,
            })
            .collect())
    }

    async fn describe_table(&self, database: &str, table: &str) -> DriverResult<TableSchema> {
        let db = self.client.database(database);
        let _stats = db.run_command(doc! { "collStats": table }).await.ok();

        Ok(TableSchema {
            columns: vec![TableColumn {
                name: "_id".to_string(),
                data_type: "ObjectId".to_string(),
                nullable: false,
                default_value: None,
            }],
            indexes: vec![IndexInfo {
                name: "_id_".to_string(),
                columns: vec!["_id".to_string()],
                unique: true,
            }],
            primary_key: Some(vec!["_id".to_string()]),
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let db = self.client.database("admin");
        let info = db
            .run_command(doc! { "buildInfo": 1 })
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let version = info.get_str("version").unwrap_or("unknown").to_string();

        Ok(ServerInfo {
            version: version.clone(),
            server_type: "MongoDB".to_string(),
            extra: serde_json::json!({
                "version": version,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        self.client
            .database("admin")
            .run_command(doc! { "ping": 1 })
            .await
            .is_ok()
    }
}
