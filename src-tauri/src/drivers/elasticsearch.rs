use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use reqwest::{Client, RequestBuilder};
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult,
    ServerInfo, TableColumn, TableInfo, TableSchema,
};

use super::traits::*;

pub struct ElasticsearchDriver;

impl ElasticsearchDriver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ElasticsearchDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for ElasticsearchDriver {
    fn driver_type(&self) -> &str {
        "elasticsearch"
    }
    fn display_name(&self) -> &str {
        "Elasticsearch"
    }
    fn default_port(&self) -> Option<u16> {
        Some(9200)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        // Use elasticsearch-specific schemes to avoid matching any HTTP/HTTPS URL.
        // URI-based detection for Elasticsearch should rely on detect_from_env_key
        // or explicit port/path matching rather than generic HTTP schemes.
        vec!["es", "elasticsearch"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let base_url = build_base_url(config);
        let client = Client::new();
        let start = Instant::now();

        let req = apply_auth(
            client.get(format!("{}/_cluster/health", base_url)),
            config,
        );

        match req.send().await {
            Ok(resp) => {
                let latency = start.elapsed().as_millis() as u64;
                if resp.status().is_success() {
                    let _body: serde_json::Value = resp.json().await.unwrap_or_default();
                    let version = None; // Get version from a separate call if needed
                    Ok(ConnectionTestResult {
                        success: true,
                        latency_ms: Some(latency),
                        server_version: version,
                        error: None,
                    })
                } else {
                    let status = resp.status().to_string();
                    let body = resp.text().await.unwrap_or_default();
                    Ok(ConnectionTestResult {
                        success: false,
                        latency_ms: None,
                        server_version: None,
                        error: Some(format!("HTTP {}: {}", status, body)),
                    })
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
        let base_url = build_base_url(config);
        let client = Client::new();

        // Test the connection
        let req = apply_auth(
            client.get(format!("{}/_cluster/health?timeout=5s", base_url)),
            config,
        );
        req.send()
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        Ok(Box::new(ElasticsearchConnection {
            client: Arc::new(client),
            base_url,
            username: config.username.clone(),
            password: config.password.clone(),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let use_tls = url.scheme() == "https";
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let username = if url.username().is_empty() {
            None
        } else {
            Some(url.username().to_string())
        };
        let password = url.password().map(|s| s.to_string());

        Ok(ConnectionConfig {
            host,
            port,
            database: None,
            username,
            password,
            extra: serde_json::json!({ "use_tls": use_tls }),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        Ok(build_base_url(config))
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
                default_value: Some("9200".into()),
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
            ConfigField {
                key: "use_tls".into(),
                label: "Use TLS".into(),
                field_type: ConfigFieldType::Toggle,
                required: false,
                default_value: Some("false".into()),
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

fn build_base_url(config: &ConnectionConfig) -> String {
    let use_tls = config
        .extra
        .get("use_tls")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let scheme = if use_tls { "https" } else { "http" };
    let host = config.host.as_deref().unwrap_or("localhost");
    let port = config.port.unwrap_or(9200);
    format!("{}://{}:{}", scheme, host, port)
}

fn apply_auth(req: RequestBuilder, config: &ConnectionConfig) -> RequestBuilder {
    if let (Some(user), Some(pass)) = (&config.username, &config.password) {
        req.basic_auth(user, Some(pass))
    } else if let Some(user) = &config.username {
        req.basic_auth(user, None::<&str>)
    } else {
        req
    }
}

pub struct ElasticsearchConnection {
    client: Arc<Client>,
    base_url: String,
    username: Option<String>,
    password: Option<String>,
}

impl ElasticsearchConnection {
    fn apply_auth_inner(&self, req: RequestBuilder) -> RequestBuilder {
        if let (Some(user), Some(pass)) = (&self.username, &self.password) {
            req.basic_auth(user, Some(pass))
        } else if let Some(user) = &self.username {
            req.basic_auth(user, None::<&str>)
        } else {
            req
        }
    }
}

#[async_trait]
impl ActiveConnection for ElasticsearchConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let index = parsed
            .get("index")
            .and_then(|v| v.as_str())
            .unwrap_or("*");

        let search_body = parsed
            .get("body")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({"query": {"match_all": {}}}));

        let url = format!("{}/{}/_search", self.base_url, index);
        let req = self.apply_auth_inner(self.client.post(&url)).json(&search_body);

        let resp = req
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DriverError::QueryFailed(body));
        }

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let hits = body
            .get("hits")
            .and_then(|h| h.get("hits"))
            .and_then(|h| h.as_array())
            .cloned()
            .unwrap_or_default();

        let columns = vec![
            ColumnInfo {
                name: "_index".to_string(),
                data_type: "string".to_string(),
            },
            ColumnInfo {
                name: "_id".to_string(),
                data_type: "string".to_string(),
            },
            ColumnInfo {
                name: "_source".to_string(),
                data_type: "object".to_string(),
            },
        ];

        let rows: Vec<Vec<serde_json::Value>> = hits
            .iter()
            .map(|hit| {
                vec![
                    hit.get("_index")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null),
                    hit.get("_id").cloned().unwrap_or(serde_json::Value::Null),
                    hit.get("_source")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null),
                ]
            })
            .collect();

        let row_count = rows.len();
        Ok(QueryResult {
            columns,
            rows,
            row_count,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        let url = format!("{}/_cat/indices?format=json", self.base_url);
        let req = self.apply_auth_inner(self.client.get(&url));
        let resp = req
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DriverError::QueryFailed(body));
        }

        let indices: Vec<serde_json::Value> = resp
            .json()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(indices
            .iter()
            .filter_map(|idx| idx.get("index").and_then(|n| n.as_str()).map(|name| {
                let size_bytes = idx
                    .get("store.size")
                    .and_then(|s| s.as_str())
                    .and_then(|s| parse_es_size(s));
                DatabaseInfo {
                    name: name.to_string(),
                    size_bytes,
                }
            }))
            .collect())
    }

    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>> {
        let url = format!("{}/_cat/indices/{}*?format=json", self.base_url, database);
        let req = self.apply_auth_inner(self.client.get(&url));
        let resp = req
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DriverError::QueryFailed(body));
        }

        let indices: Vec<serde_json::Value> = resp
            .json()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        Ok(indices
            .iter()
            .filter_map(|idx| idx.get("index").and_then(|n| n.as_str()).map(|name| {
                TableInfo {
                    name: name.to_string(),
                    schema: None,
                    row_count: idx
                        .get("docs.count")
                        .and_then(|v| v.as_str())
                        .and_then(|s| s.parse().ok()),
                    size_bytes: idx
                        .get("store.size")
                        .and_then(|s| s.as_str())
                        .and_then(|s| parse_es_size(s)),
                }
            }))
            .collect())
    }

    async fn describe_table(&self, _database: &str, index: &str) -> DriverResult<TableSchema> {
        let url = format!("{}/{}/_mapping", self.base_url, index);
        let req = self.apply_auth_inner(self.client.get(&url));
        let resp = req
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DriverError::QueryFailed(body));
        }

        let mapping: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let mut columns: Vec<TableColumn> = vec![];

        if let Some(properties) = mapping
            .get(index)
            .and_then(|m| m.get("mappings"))
            .and_then(|m| m.get("properties"))
            .and_then(|p| p.as_object())
        {
            for (field_name, field_def) in properties {
                let data_type = field_def
                    .get("type")
                    .and_then(|t| t.as_str())
                    .unwrap_or("object")
                    .to_string();
                columns.push(TableColumn {
                    name: field_name.clone(),
                    data_type,
                    nullable: true,
                    default_value: None,
                });
            }
        }

        Ok(TableSchema {
            columns,
            indexes: vec![],
            primary_key: Some(vec!["_id".to_string()]),
        })
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        let url = format!("{}/", self.base_url);
        let req = self.apply_auth_inner(self.client.get(&url));
        let resp = req
            .send()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(DriverError::QueryFailed(body));
        }

        let info: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

        let version = info
            .get("version")
            .and_then(|v| v.get("number"))
            .and_then(|n| n.as_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(ServerInfo {
            version: version.clone(),
            server_type: "Elasticsearch".to_string(),
            extra: serde_json::json!({
                "version": version,
                "cluster_name": info.get("cluster_name"),
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let url = format!("{}/_cluster/health?timeout=5s", self.base_url);
        let req = if let (Some(user), Some(pass)) = (&self.username, &self.password) {
            self.client.get(&url).basic_auth(user, Some(pass))
        } else {
            self.client.get(&url)
        };
        req.send().await.map(|r| r.status().is_success()).unwrap_or(false)
    }
}

fn parse_es_size(s: &str) -> Option<u64> {
    // ES size format: "1.5kb", "2.3mb", "1gb" etc.
    let s = s.trim().to_lowercase();
    if s.ends_with("kb") {
        s[..s.len() - 2]
            .trim()
            .parse::<f64>()
            .ok()
            .map(|v| (v * 1024.0) as u64)
    } else if s.ends_with("mb") {
        s[..s.len() - 2]
            .trim()
            .parse::<f64>()
            .ok()
            .map(|v| (v * 1024.0 * 1024.0) as u64)
    } else if s.ends_with("gb") {
        s[..s.len() - 2]
            .trim()
            .parse::<f64>()
            .ok()
            .map(|v| (v * 1024.0 * 1024.0 * 1024.0) as u64)
    } else if s.ends_with('b') {
        s[..s.len() - 1].trim().parse::<u64>().ok()
    } else {
        s.parse::<u64>().ok()
    }
}
