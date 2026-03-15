use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::models::{ConnectionConfig, ConnectionTestResult, DatabaseInfo, QueryResult, ServerInfo, TableInfo, TableSchema};

/// Describes a configuration field for UI form rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigField {
    pub key: String,
    pub label: String,
    pub field_type: ConfigFieldType,
    pub required: bool,
    pub default_value: Option<String>,
    pub placeholder: Option<String>,
    pub help_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConfigFieldType {
    Text,
    Password,
    Number,
    Toggle,
    Select(Vec<String>),
    FilePath,
    TextArea,
}

/// Error type used across drivers.
pub type DriverResult<T> = Result<T, DriverError>;

#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Query execution failed: {0}")]
    QueryFailed(String),
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    #[error("URI parse error: {0}")]
    UriParseError(String),
    #[error("Not supported: {0}")]
    NotSupported(String),
    #[error("Timeout after {0}ms")]
    Timeout(u64),
    #[error("{0}")]
    Other(String),
}

/// Trait that all connection drivers must implement.
#[async_trait]
pub trait ConnectionDriver: Send + Sync {
    /// Unique identifier for this driver type (e.g., "postgres", "mysql").
    fn driver_type(&self) -> &str;

    /// Human-readable display name.
    fn display_name(&self) -> &str;

    /// Default port for this connection type.
    fn default_port(&self) -> Option<u16>;

    /// URI schemes this driver can handle (e.g., ["postgres", "postgresql"]).
    fn uri_schemes(&self) -> Vec<&str>;

    /// Test connectivity and return latency in milliseconds.
    async fn test_connection(&self, config: &ConnectionConfig) -> DriverResult<ConnectionTestResult>;

    /// Establish a persistent connection.
    async fn connect(&self, config: &ConnectionConfig) -> DriverResult<Box<dyn ActiveConnection>>;

    /// Parse a URI string into a ConnectionConfig.
    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig>;

    /// Build a URI string from a ConnectionConfig.
    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String>;

    /// Get the configuration form schema (for UI rendering).
    fn config_schema(&self) -> Vec<ConfigField>;
}

/// Trait for an active, established connection.
#[async_trait]
pub trait ActiveConnection: Send + Sync {
    /// Execute a query and return results.
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult>;

    /// Get database/schema list.
    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>>;

    /// Get tables/collections list.
    async fn list_tables(&self, database: &str) -> DriverResult<Vec<TableInfo>>;

    /// Get table/collection schema.
    async fn describe_table(&self, database: &str, table: &str) -> DriverResult<TableSchema>;

    /// Get server info.
    async fn server_info(&self) -> DriverResult<ServerInfo>;

    /// Close the connection.
    async fn close(&self) -> DriverResult<()>;

    /// Check if connection is still alive.
    async fn is_alive(&self) -> bool;
}
