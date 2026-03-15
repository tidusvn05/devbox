use std::time::Instant;

use async_trait::async_trait;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::SmtpTransport;
use lettre::Transport;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult, ServerInfo,
    TableInfo, TableSchema,
};

use super::traits::*;

pub struct SmtpDriver;

impl SmtpDriver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SmtpDriver {
    fn default() -> Self {
        Self::new()
    }
}

fn build_transport(config: &ConnectionConfig) -> Result<SmtpTransport, DriverError> {
    let host = config.host.as_deref().unwrap_or("localhost");
    let port = config.port.unwrap_or(587);
    let use_tls = config
        .extra
        .get("use_tls")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let builder = if use_tls && port == 465 {
        SmtpTransport::relay(host).map_err(|e| DriverError::ConnectionFailed(e.to_string()))?
    } else {
        SmtpTransport::starttls_relay(host)
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?
    };

    let transport = if let (Some(user), Some(pass)) = (&config.username, &config.password) {
        let creds = Credentials::new(user.clone(), pass.clone());
        builder.credentials(creds).port(port).build()
    } else {
        builder.port(port).build()
    };

    Ok(transport)
}

#[async_trait]
impl ConnectionDriver for SmtpDriver {
    fn driver_type(&self) -> &str {
        "smtp"
    }
    fn display_name(&self) -> &str {
        "SMTP"
    }
    fn default_port(&self) -> Option<u16> {
        Some(587)
    }
    fn uri_schemes(&self) -> Vec<&str> {
        vec!["smtp", "smtps"]
    }

    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult> {
        let config = config.clone();
        let start = Instant::now();

        let result = tokio::task::spawn_blocking(move || {
            let transport = build_transport(&config)?;
            transport
                .test_connection()
                .map_err(|e| DriverError::ConnectionFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))?;

        let latency = start.elapsed().as_millis() as u64;
        match result {
            Ok(success) => Ok(ConnectionTestResult {
                success,
                latency_ms: Some(latency),
                server_version: None,
                error: if success {
                    None
                } else {
                    Some("Connection test returned false".to_string())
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
        let config_clone = config.clone();
        // Verify transport builds successfully
        tokio::task::spawn_blocking(move || build_transport(&config_clone))
            .await
            .map_err(|e| DriverError::Other(e.to_string()))??;

        Ok(Box::new(SmtpConnection {
            host: config.host.clone().unwrap_or_else(|| "localhost".to_string()),
            port: config.port.unwrap_or(587),
            username: config.username.clone(),
            password: config.password.clone(),
            use_tls: config
                .extra
                .get("use_tls")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri).map_err(|e| DriverError::UriParseError(e.to_string()))?;
        let host = url.host_str().map(|s| s.to_string());
        let port = url.port();
        let use_tls = url.scheme() == "smtps";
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
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(587);
        let use_tls = config
            .extra
            .get("use_tls")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let scheme = if use_tls { "smtps" } else { "smtp" };

        let auth = match (&config.username, &config.password) {
            (Some(u), Some(p)) => format!("{}:{}@", u, p),
            (Some(u), None) => format!("{}@", u),
            _ => String::new(),
        };

        Ok(format!("{}://{}{}:{}", scheme, auth, host, port))
    }

    fn config_schema(&self) -> Vec<ConfigField> {
        vec![
            ConfigField {
                key: "host".into(),
                label: "Host".into(),
                field_type: ConfigFieldType::Text,
                required: true,
                default_value: None,
                placeholder: Some("smtp.example.com".into()),
                help_text: None,
            },
            ConfigField {
                key: "port".into(),
                label: "Port".into(),
                field_type: ConfigFieldType::Number,
                required: true,
                default_value: Some("587".into()),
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
                default_value: Some("true".into()),
                placeholder: None,
                help_text: None,
            },
        ]
    }
}

pub struct SmtpConnection {
    host: String,
    port: u16,
    username: Option<String>,
    password: Option<String>,
    use_tls: bool,
}

impl SmtpConnection {
    fn make_config(&self) -> ConnectionConfig {
        ConnectionConfig {
            host: Some(self.host.clone()),
            port: Some(self.port),
            database: None,
            username: self.username.clone(),
            password: self.password.clone(),
            extra: serde_json::json!({ "use_tls": self.use_tls }),
        }
    }
}

#[async_trait]
impl ActiveConnection for SmtpConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        use lettre::{message::header::ContentType, Message};

        let start = Instant::now();
        let parsed: serde_json::Value = serde_json::from_str(query)
            .map_err(|e| DriverError::QueryFailed(format!("Invalid JSON query: {}", e)))?;

        let to = parsed
            .get("to")
            .and_then(|v| v.as_str())
            .ok_or_else(|| DriverError::QueryFailed("Missing 'to' field".to_string()))?
            .to_string();
        let subject = parsed
            .get("subject")
            .and_then(|v| v.as_str())
            .unwrap_or("Test Email")
            .to_string();
        let body = parsed
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("This is a test email from DevBox.")
            .to_string();
        let from = parsed
            .get("from")
            .and_then(|v| v.as_str())
            .or_else(|| self.username.as_deref())
            .unwrap_or("devbox@localhost")
            .to_string();

        let config = self.make_config();

        let result = tokio::task::spawn_blocking(move || {
            let email = Message::builder()
                .from(
                    from.parse()
                        .map_err(|e: lettre::address::AddressError| {
                            DriverError::QueryFailed(e.to_string())
                        })?,
                )
                .to(to
                    .parse()
                    .map_err(|e: lettre::address::AddressError| {
                        DriverError::QueryFailed(e.to_string())
                    })?)
                .subject(subject)
                .header(ContentType::TEXT_PLAIN)
                .body(body)
                .map_err(|e| DriverError::QueryFailed(e.to_string()))?;

            let transport = build_transport(&config)?;
            transport
                .send(&email)
                .map_err(|e| DriverError::QueryFailed(e.to_string()))
        })
        .await
        .map_err(|e| DriverError::Other(e.to_string()))??;

        let duration_ms = start.elapsed().as_millis() as u64;
        Ok(QueryResult {
            columns: vec![ColumnInfo {
                name: "status".to_string(),
                data_type: "string".to_string(),
            }],
            rows: vec![vec![serde_json::Value::String(format!(
                "Sent: {}",
                result.message().collect::<Vec<_>>().join(", ")
            ))]],
            row_count: 1,
            duration_ms,
        })
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        Err(DriverError::NotSupported(
            "SMTP does not support listing databases".to_string(),
        ))
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        Err(DriverError::NotSupported(
            "SMTP does not support listing tables".to_string(),
        ))
    }

    async fn describe_table(&self, _database: &str, _table: &str) -> DriverResult<TableSchema> {
        Err(DriverError::NotSupported(
            "SMTP does not support table schemas".to_string(),
        ))
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        Ok(ServerInfo {
            version: "SMTP".to_string(),
            server_type: "SMTP".to_string(),
            extra: serde_json::json!({
                "host": self.host,
                "port": self.port,
                "use_tls": self.use_tls,
            }),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        let config = self.make_config();
        tokio::task::spawn_blocking(move || {
            build_transport(&config)
                .ok()
                .and_then(|t| t.test_connection().ok())
                .unwrap_or(false)
        })
        .await
        .unwrap_or(false)
    }
}
