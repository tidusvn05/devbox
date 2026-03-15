# How to Add a New Connection Driver

This guide walks through every step required to add a new connection driver to DevBox. The driver system is trait-based: you implement two traits (`ConnectionDriver` and `ActiveConnection`), register the driver in the registry, and add the connection type to the model enum.

---

## Architecture Overview

The driver system consists of:

- **`drivers/traits.rs`** -- Defines the `ConnectionDriver` trait (connection lifecycle) and `ActiveConnection` trait (query execution on an established connection), plus `DriverError` and `ConfigField` types.
- **`drivers/registry.rs`** -- The `DriverRegistry` that holds all registered drivers, provides lookup by type string or URI scheme, and detects connection types from environment variable patterns.
- **`drivers/<name>.rs`** -- One file per driver (e.g., `postgres.rs`, `redis.rs`).
- **`models/connection.rs`** -- The `ConnectionType` enum and `ConnectionConfig` struct.

---

## Step-by-Step Guide

### Step 1: Add the Rust Dependency

If the new driver requires a client library, add it to `src-tauri/Cargo.toml`:

```toml
[dependencies]
# New driver client
my-driver-client = { version = "1.0", features = ["tokio"] }
```

### Step 2: Add the Connection Type Variant

Edit `src-tauri/src/models/connection.rs` and add a new variant to the `ConnectionType` enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    Postgres,
    MySQL,
    SQLite,
    MongoDB,
    Redis,
    Elasticsearch,
    S3,
    Amqp,
    Kafka,
    Nats,
    Smtp,
    Memcached,
    MyNewDriver,        // <-- Add here
}
```

Add the `as_str()` mapping in the same file:

```rust
impl ConnectionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            // ... existing entries ...
            Self::MyNewDriver => "mynewdriver",
        }
    }
}
```

### Step 3: Add the Type to the Command Parser

Edit `src-tauri/src/commands/connection.rs` and add the new type to the `parse_connection_type` function:

```rust
fn parse_connection_type(s: &str) -> Result<ConnectionType, String> {
    match s {
        // ... existing entries ...
        "mynewdriver" => Ok(ConnectionType::MyNewDriver),
        other => Err(format!("Invalid connection type: {}", other)),
    }
}
```

### Step 4: Create the Driver File

Create `src-tauri/src/drivers/mynewdriver.rs`. The file needs two structs:

1. A zero-sized driver struct implementing `ConnectionDriver`
2. An active connection struct implementing `ActiveConnection`

Here is a complete minimal example:

```rust
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use tokio::sync::Mutex;
use url::Url;

use crate::models::{
    ColumnInfo, ConnectionConfig, ConnectionTestResult, DatabaseInfo,
    QueryResult, ServerInfo, TableColumn, TableInfo, TableSchema, IndexInfo,
};

use super::traits::*;

// ---------------------------------------------------------------------------
// Driver struct (stateless, used for connection creation)
// ---------------------------------------------------------------------------

pub struct MyNewDriver;

impl MyNewDriver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MyNewDriver {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionDriver for MyNewDriver {
    fn driver_type(&self) -> &str {
        "mynewdriver"
    }

    fn display_name(&self) -> &str {
        "My New Driver"
    }

    fn default_port(&self) -> Option<u16> {
        Some(12345)
    }

    fn uri_schemes(&self) -> Vec<&str> {
        vec!["mynew", "mynewdriver"]
    }

    async fn test_connection(
        &self,
        config: &ConnectionConfig,
    ) -> DriverResult<ConnectionTestResult> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(12345);
        let start = Instant::now();

        // TODO: Replace with actual connection test
        // Example: try to open a TCP connection or use the client library
        match tokio::net::TcpStream::connect(format!("{}:{}", host, port)).await {
            Ok(_stream) => {
                let latency = start.elapsed().as_millis() as u64;
                Ok(ConnectionTestResult {
                    success: true,
                    latency_ms: Some(latency),
                    server_version: Some("1.0.0".to_string()),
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

    async fn connect(
        &self,
        config: &ConnectionConfig,
    ) -> DriverResult<Box<dyn ActiveConnection>> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(12345);

        // TODO: Replace with actual client connection
        let stream = tokio::net::TcpStream::connect(format!("{}:{}", host, port))
            .await
            .map_err(|e| DriverError::ConnectionFailed(e.to_string()))?;

        Ok(Box::new(MyNewConnection {
            // Store whatever state the active connection needs
            _host: host.to_string(),
        }))
    }

    fn parse_uri(&self, uri: &str) -> DriverResult<ConnectionConfig> {
        let url = Url::parse(uri)
            .map_err(|e| DriverError::UriParseError(e.to_string()))?;

        Ok(ConnectionConfig {
            host: url.host_str().map(|s| s.to_string()),
            port: url.port(),
            database: url.path().trim_start_matches('/')
                .split('?').next()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            username: if url.username().is_empty() {
                None
            } else {
                Some(url.username().to_string())
            },
            password: url.password().map(|s| s.to_string()),
            extra: serde_json::json!({}),
        })
    }

    fn build_uri(&self, config: &ConnectionConfig) -> DriverResult<String> {
        let host = config.host.as_deref().unwrap_or("localhost");
        let port = config.port.unwrap_or(12345);
        Ok(format!("mynew://{}:{}", host, port))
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
                default_value: Some("12345".into()),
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

// ---------------------------------------------------------------------------
// Active connection struct (holds the established connection)
// ---------------------------------------------------------------------------

pub struct MyNewConnection {
    _host: String,
}

#[async_trait]
impl ActiveConnection for MyNewConnection {
    async fn execute_query(&self, query: &str) -> DriverResult<QueryResult> {
        // TODO: Implement actual query execution
        Err(DriverError::NotSupported(
            "Query execution not yet implemented".to_string(),
        ))
    }

    async fn list_databases(&self) -> DriverResult<Vec<DatabaseInfo>> {
        // Return empty if not applicable (e.g., for message brokers)
        Ok(vec![])
    }

    async fn list_tables(&self, _database: &str) -> DriverResult<Vec<TableInfo>> {
        Ok(vec![])
    }

    async fn describe_table(
        &self,
        _database: &str,
        _table: &str,
    ) -> DriverResult<TableSchema> {
        Err(DriverError::NotSupported(
            "Table description not supported".to_string(),
        ))
    }

    async fn server_info(&self) -> DriverResult<ServerInfo> {
        Ok(ServerInfo {
            version: "unknown".to_string(),
            server_type: "MyNewDriver".to_string(),
            extra: serde_json::json!({}),
        })
    }

    async fn close(&self) -> DriverResult<()> {
        // TODO: Close the underlying connection/client
        Ok(())
    }

    async fn is_alive(&self) -> bool {
        // TODO: Ping or health check
        true
    }
}
```

### Step 5: Register the Module

Edit `src-tauri/src/drivers/mod.rs` to add the new module:

```rust
pub mod traits;
pub mod registry;

pub mod postgres;
pub mod mysql;
pub mod sqlite;
pub mod mongodb;
pub mod redis;
pub mod elasticsearch;
pub mod s3;
pub mod amqp;
pub mod kafka;
pub mod nats;
pub mod smtp;
pub mod memcached;
pub mod mynewdriver;    // <-- Add here

pub use traits::*;
pub use registry::DriverRegistry;
```

### Step 6: Register in DriverRegistry

Edit `src-tauri/src/drivers/registry.rs` and add the registration call in `DriverRegistry::new()`:

```rust
impl DriverRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            drivers: HashMap::new(),
        };

        // ... existing registrations ...
        registry.register(Arc::new(memcached::MemcachedDriver::new()));
        registry.register(Arc::new(mynewdriver::MyNewDriver::new()));  // <-- Add here

        registry
    }
}
```

### Step 7: Add URI Scheme Detection in Parsers

If your driver uses a URI scheme, add it to the `parse_uri` function in `src-tauri/src/parsers/mod.rs`:

```rust
pub fn parse_uri(uri: &str) -> Option<UriComponents> {
    let scheme = uri.split("://").next()?;
    let connection_type = match scheme {
        // ... existing entries ...
        "mynew" | "mynewdriver" => ConnectionType::MyNewDriver,
        _ => return None,
    };
    // ... rest of function ...
}
```

### Step 8: Add Environment Variable Detection Patterns

If your driver is commonly configured via environment variables, add detection patterns to the `detect_from_env_key` method in `src-tauri/src/drivers/registry.rs`:

```rust
let patterns: &[(&[&str], &str)] = &[
    // ... existing entries ...
    (&["MYNEWDRIVER_URL", "MYNEWDRIVER_HOST", "MND_"], "mynewdriver"),
];
```

### Step 9: Add Frontend Type

Edit `app/types/connection.ts` and add the new type to the `ConnectionType` union:

```typescript
export type ConnectionType =
  | 'postgres' | 'mysql' | 'sqlite' | 'mongodb'
  | 'redis' | 'elasticsearch' | 's3' | 'amqp'
  | 'kafka' | 'nats' | 'smtp' | 'memcached'
  | 'mynewdriver'    // <-- Add here
```

### Step 10: Add Tests

Create tests in `src-tauri/src/drivers/mynewdriver.rs` (inline unit tests) and/or in `src-tauri/tests/driver_integration_tests.rs`.

**Unit tests** (at the bottom of the driver file):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uri() {
        let driver = MyNewDriver::new();
        let config = driver.parse_uri("mynew://user:pass@host:12345/mydb").unwrap();
        assert_eq!(config.host.as_deref(), Some("host"));
        assert_eq!(config.port, Some(12345));
        assert_eq!(config.database.as_deref(), Some("mydb"));
        assert_eq!(config.username.as_deref(), Some("user"));
        assert_eq!(config.password.as_deref(), Some("pass"));
    }

    #[test]
    fn test_build_uri() {
        let driver = MyNewDriver::new();
        let config = ConnectionConfig {
            host: Some("myhost".to_string()),
            port: Some(12345),
            database: None,
            username: None,
            password: None,
            extra: serde_json::json!({}),
        };
        let uri = driver.build_uri(&config).unwrap();
        assert_eq!(uri, "mynew://myhost:12345");
    }

    #[test]
    fn test_config_schema() {
        let driver = MyNewDriver::new();
        let schema = driver.config_schema();
        assert!(!schema.is_empty());
        assert!(schema.iter().any(|f| f.key == "host"));
        assert!(schema.iter().any(|f| f.key == "port"));
    }

    #[test]
    fn test_driver_metadata() {
        let driver = MyNewDriver::new();
        assert_eq!(driver.driver_type(), "mynewdriver");
        assert_eq!(driver.default_port(), Some(12345));
        assert!(!driver.uri_schemes().is_empty());
    }
}
```

**Integration tests** (add to `src-tauri/tests/driver_integration_tests.rs`):

```rust
#[tokio::test]
async fn test_mynewdriver_connection() {
    let url = std::env::var("TEST_MYNEWDRIVER_URL").unwrap_or_default();
    if url.is_empty() {
        eprintln!("Skipping: TEST_MYNEWDRIVER_URL not set");
        return;
    }

    let driver = devbox_lib::drivers::mynewdriver::MyNewDriver::new();
    let config = driver.parse_uri(&url).unwrap();
    let result = driver.test_connection(&config).await.unwrap();
    assert!(result.success, "Connection failed: {:?}", result.error);
}
```

### Step 11 (Optional): Add Docker Test Service

If a Docker image is available, add the service to `docker-compose.test.yml`:

```yaml
  mynewdriver:
    image: mynewdriver/server:latest
    ports:
      - "12345:12345"
    healthcheck:
      test: ["CMD-SHELL", "echo healthy"]
      interval: 5s
      timeout: 5s
      retries: 10
```

And add the corresponding service container and environment variable to `.github/workflows/ci.yml` in the `test-rust` job.

---

## Completeness Checklist

Use this checklist to verify your new driver is fully integrated:

- [ ] **Cargo.toml**: Client library dependency added
- [ ] **`ConnectionType` enum**: New variant added in `models/connection.rs`
- [ ] **`ConnectionType::as_str()`**: Mapping added
- [ ] **`parse_connection_type()`**: Entry added in `commands/connection.rs`
- [ ] **Driver file**: Created at `drivers/<name>.rs` with:
  - [ ] `ConnectionDriver` trait implemented (all 9 methods)
  - [ ] `ActiveConnection` trait implemented (all 7 methods)
  - [ ] `new()` constructor
  - [ ] `Default` impl
- [ ] **`drivers/mod.rs`**: Module declaration added
- [ ] **`DriverRegistry::new()`**: Registration call added in `registry.rs`
- [ ] **`parsers/mod.rs` `parse_uri()`**: URI scheme(s) added
- [ ] **`registry.rs` `detect_from_env_key()`**: Env var patterns added
- [ ] **Frontend `ConnectionType`**: Type string added in `app/types/connection.ts`
- [ ] **Unit tests**: URI parsing, URI building, config schema, driver metadata
- [ ] **Integration tests**: Connection test with real server (behind env var gate)
- [ ] **Docker test service**: Added to `docker-compose.test.yml` (if applicable)
- [ ] **CI configuration**: Service container added to `.github/workflows/ci.yml` (if applicable)

---

## Key Design Decisions

### `DriverResult<T>` and `DriverError`

All driver methods return `DriverResult<T>` (alias for `Result<T, DriverError>`). The `DriverError` enum has these variants:

| Variant | When to Use |
|---------|-------------|
| `ConnectionFailed(String)` | TCP connect, TLS handshake, or initial connection errors |
| `QueryFailed(String)` | Query syntax errors, execution failures, timeouts during query |
| `AuthFailed(String)` | Invalid credentials |
| `UriParseError(String)` | Malformed URI in `parse_uri()` |
| `NotSupported(String)` | Operation not applicable to this driver (e.g., `list_tables` on a message broker) |
| `Timeout(u64)` | Operation-level timeout (milliseconds) |
| `Other(String)` | Anything else |

### `test_connection` Return Convention

`test_connection` should return `Ok(ConnectionTestResult { success: false, ... })` for expected failures (wrong password, host unreachable) rather than `Err(...)`. Only return `Err` for unexpected/internal errors. This allows the frontend to display both the failure reason and any partial information (e.g., latency up to the point of failure).

### Non-Database Drivers

Not all drivers are databases. Message brokers (AMQP, Kafka, NATS), object stores (S3), and email servers (SMTP) still implement `ActiveConnection`, but many methods return `DriverError::NotSupported` or empty results:

- `list_databases()` -- return `Ok(vec![])` or list topics/queues/buckets
- `list_tables()` -- return `Ok(vec![])` or list within a namespace
- `describe_table()` -- return `NotSupported`
- `execute_query()` -- interpret as a driver-specific command (e.g., publish message, list keys, etc.)

### `ConfigField` and `config_schema()`

The `config_schema()` method returns `Vec<ConfigField>` that the frontend uses to dynamically render the connection form. Available field types:

| `ConfigFieldType` | Rendered As |
|-------------------|-------------|
| `Text` | Text input |
| `Password` | Password input (masked) |
| `Number` | Numeric input |
| `Toggle` | Boolean toggle/checkbox |
| `Select(Vec<String>)` | Dropdown with options |
| `FilePath` | File picker |
| `TextArea` | Multi-line text area |

Every driver should at minimum include `host` and `port` fields (or equivalent). Always provide `default_value` for the port field matching `default_port()`.
