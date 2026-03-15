use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    Postgres,
    #[serde(alias = "mysql")]
    MySQL,
    #[serde(alias = "sqlite")]
    SQLite,
    #[serde(alias = "mongodb")]
    MongoDB,
    Redis,
    Elasticsearch,
    S3,
    Amqp,
    Kafka,
    Nats,
    Smtp,
    Memcached,
}

impl ConnectionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::MySQL => "mysql",
            Self::SQLite => "sqlite",
            Self::MongoDB => "mongodb",
            Self::Redis => "redis",
            Self::Elasticsearch => "elasticsearch",
            Self::S3 => "s3",
            Self::Amqp => "amqp",
            Self::Kafka => "kafka",
            Self::Nats => "nats",
            Self::Smtp => "smtp",
            Self::Memcached => "memcached",
        }
    }
}

impl std::fmt::Display for ConnectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: Uuid,
    pub environment_id: Uuid,
    pub name: String,
    pub connection_type: ConnectionType,
    pub config: serde_json::Value,
    pub credential_ref: Option<String>,
    pub tunnel_config: Option<serde_json::Value>,
    pub ssl_config: Option<serde_json::Value>,
    pub proxy_config: Option<serde_json::Value>,
    pub tags: Vec<String>,
    pub sort_order: i32,
    pub read_only: bool,
    pub pinned: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_connected_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateConnection {
    pub environment_id: Uuid,
    pub name: String,
    pub connection_type: ConnectionType,
    pub config: serde_json::Value,
    pub credential_ref: Option<String>,
    pub tunnel_config: Option<serde_json::Value>,
    pub ssl_config: Option<serde_json::Value>,
    pub proxy_config: Option<serde_json::Value>,
    pub tags: Option<Vec<String>>,
    pub read_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConnection {
    pub name: Option<String>,
    pub config: Option<serde_json::Value>,
    pub credential_ref: Option<String>,
    pub tunnel_config: Option<serde_json::Value>,
    pub ssl_config: Option<serde_json::Value>,
    pub proxy_config: Option<serde_json::Value>,
    pub tags: Option<Vec<String>>,
    pub sort_order: Option<i32>,
    pub read_only: Option<bool>,
    pub pinned: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub extra: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub latency_ms: Option<u64>,
    pub server_version: Option<String>,
    pub error: Option<String>,
}
