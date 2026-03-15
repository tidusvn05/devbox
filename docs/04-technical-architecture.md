# Technical Architecture

## 1. Technology Stack

### Core Framework
| Component | Technology | Rationale |
|-----------|-----------|-----------|
| **Desktop Framework** | Tauri 2.x | Small binary (~10 MB), Rust backend, native OS integration, low memory |
| **Backend Language** | Rust | Memory safety, performance, native OS keychain access, async networking |
| **Frontend Framework** | Nuxt 4 + Vue 3 + TypeScript | SSR disabled for desktop, file-based routing, auto-imports |
| **UI Component Library** | NuxtUI 4 + Tailwind CSS 4 | Accessible, themeable, Vue-native component library |
| **State Management** | Composables (singleton pattern) | Module-level refs, no Pinia needed for desktop app |
| **Local Database** | SQLite (via rusqlite) | Embedded, zero-config, reliable, WAL mode for concurrency |

### Rust Crates (Backend)

| Purpose | Crate | Notes |
|---------|-------|-------|
| Async runtime | `tokio` | Industry standard async runtime |
| PostgreSQL | `tokio-postgres` + `native-tls` | Async, TLS support |
| MySQL | `mysql_async` | Async MySQL/MariaDB driver |
| SQLite (user DBs) | `rusqlite` | For connecting to user SQLite files |
| MongoDB | `mongodb` | Official async driver |
| Redis / Valkey | `redis` (crate) | Async, cluster support |
| Elasticsearch | `elasticsearch` | Official Rust client |
| S3-compatible | `aws-sdk-s3` | AWS SDK for Rust |
| SSH | `russh` | Pure Rust SSH2 implementation |
| HTTP client | `reqwest` | For REST APIs, cloud services |
| Serialization | `serde` + `serde_json` + `serde_yaml` | JSON/YAML parsing |
| Encryption | `ring` / `aes-gcm` | AES-256-GCM encryption |
| KDF | `argon2` | Password-based key derivation |
| Keychain | `keyring` | Cross-platform OS keychain access |
| AMQP | `lapin` | RabbitMQ client |
| Kafka | `rdkafka` | Kafka client (librdkafka wrapper) |
| NATS | `async-nats` | NATS client |
| SMTP | `lettre` | SMTP client |
| Env parsing | `dotenvy` | .env file parsing |
| YAML parsing | `serde_yaml` | docker-compose parsing |
| TOML parsing | `toml` | wrangler.toml parsing |
| Logging | `tracing` + `tracing-subscriber` | Structured logging |
| Globbing | `globset` / `ignore` | .gitignore-aware file scanning |

### Frontend Libraries

| Purpose | Library | Notes |
|---------|---------|-------|
| Code editor | Monaco Editor (@monaco-editor/vue) | SQL/query editing with syntax highlighting |
| Terminal | xterm.js | Embedded terminal emulator |
| Table/Grid | TanStack Table (@tanstack/vue-table) | Virtual scrolling for large result sets |
| JSON viewer | vue-json-pretty | MongoDB document viewing |
| Icons | NuxtUI Icons (Lucide) | Built-in with NuxtUI 4 |
| Drag & Drop | VueDraggable / native HTML5 DnD | Project reordering + file drop |
| Keyboard shortcuts | @vueuse/core (useMagicKeys) | Shortcut management |
| Toast notifications | NuxtUI UToast | Built-in with NuxtUI 4 |
| Form validation | Zod + NuxtUI form integration | Type-safe form validation |
| Router | Nuxt file-based routing | Auto-generated from pages/ directory |

---

## 2. System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        DevBox Application                       │
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │                    Frontend (WebView)                      │  │
│  │                                                           │  │
│  │  ┌─────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐  │  │
│  │  │ Project │ │  Env     │ │Connection│ │   Query     │  │  │
│  │  │ Sidebar │ │  Tabs    │ │  Panel   │ │   Editor    │  │  │
│  │  └─────────┘ └──────────┘ └──────────┘ └─────────────┘  │  │
│  │  ┌─────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐  │  │
│  │  │ Terminal│ │  Import/ │ │ Settings │ │  Results    │  │  │
│  │  │  Panel  │ │  Export  │ │  Dialog  │ │  Table      │  │  │
│  │  └─────────┘ └──────────┘ └──────────┘ └─────────────┘  │  │
│  │                                                           │  │
│  │  ┌─────────────────────────────────────────────────────┐  │  │
│  │  │           Zustand Store (State Management)          │  │  │
│  │  └─────────────────────────────────────────────────────┘  │  │
│  └──────────────────────────┬────────────────────────────────┘  │
│                             │ Tauri IPC (invoke / events)       │
│  ┌──────────────────────────┴────────────────────────────────┐  │
│  │                   Backend (Rust Core)                      │  │
│  │                                                           │  │
│  │  ┌─────────────────────────────────────────────────────┐  │  │
│  │  │              Command Layer (Tauri Commands)          │  │  │
│  │  │  project::*, env::*, connection::*, query::*,       │  │  │
│  │  │  import::*, export::*, settings::*, scan::*         │  │  │
│  │  └─────────────────────────┬───────────────────────────┘  │  │
│  │                            │                               │  │
│  │  ┌─────────────────────────┴───────────────────────────┐  │  │
│  │  │                  Service Layer                       │  │  │
│  │  │                                                     │  │  │
│  │  │  ┌──────────────┐ ┌──────────────┐ ┌────────────┐  │  │  │
│  │  │  │  Project     │ │  Scanner     │ │  Security  │  │  │  │
│  │  │  │  Service     │ │  Service     │ │  Service   │  │  │  │
│  │  │  └──────────────┘ └──────────────┘ └────────────┘  │  │  │
│  │  │  ┌──────────────┐ ┌──────────────┐ ┌────────────┐  │  │  │
│  │  │  │  Connection  │ │  Tunnel      │ │  Import/   │  │  │  │
│  │  │  │  Service     │ │  Service     │ │  Export    │  │  │  │
│  │  │  └──────────────┘ └──────────────┘ └────────────┘  │  │  │
│  │  └─────────────────────────┬───────────────────────────┘  │  │
│  │                            │                               │  │
│  │  ┌─────────────────────────┴───────────────────────────┐  │  │
│  │  │                   Data Layer                         │  │  │
│  │  │                                                     │  │  │
│  │  │  ┌──────────────┐ ┌──────────────┐ ┌────────────┐  │  │  │
│  │  │  │  SQLite      │ │  OS Keychain │ │  File      │  │  │  │
│  │  │  │  Repository  │ │  Store       │ │  System    │  │  │  │
│  │  │  └──────────────┘ └──────────────┘ └────────────┘  │  │  │
│  │  │                                                     │  │  │
│  │  │  ┌──────────────────────────────────────────────┐   │  │  │
│  │  │  │         Connection Driver Registry            │   │  │  │
│  │  │  │                                              │   │  │  │
│  │  │  │  ┌────────┐ ┌───────┐ ┌───────┐ ┌───────┐  │   │  │  │
│  │  │  │  │Postgres│ │ MySQL │ │MongoDB│ │ Redis │  │   │  │  │
│  │  │  │  └────────┘ └───────┘ └───────┘ └───────┘  │   │  │  │
│  │  │  │  ┌────────┐ ┌───────┐ ┌───────┐ ┌───────┐  │   │  │  │
│  │  │  │  │Elastic │ │  S3   │ │ AMQP  │ │ SMTP  │  │   │  │  │
│  │  │  │  └────────┘ └───────┘ └───────┘ └───────┘  │   │  │  │
│  │  │  │  ┌────────┐ ┌───────┐ ┌───────┐ ┌───────┐  │   │  │  │
│  │  │  │  │ Kafka  │ │ NATS  │ │SQLite │ │Memcach│  │   │  │  │
│  │  │  │  └────────┘ └───────┘ └───────┘ └───────┘  │   │  │  │
│  │  │  └──────────────────────────────────────────────┘   │  │  │
│  │  └─────────────────────────────────────────────────────┘  │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

---

## 3. Data Model

### Entity Relationship

```
┌──────────────┐       ┌──────────────────┐       ┌──────────────────────┐
│   Project    │ 1───* │   Environment    │ 1───* │     Connection       │
├──────────────┤       ├──────────────────┤       ├──────────────────────┤
│ id (UUID)    │       │ id (UUID)        │       │ id (UUID)            │
│ name         │       │ project_id (FK)  │       │ environment_id (FK)  │
│ description  │       │ name             │       │ name                 │
│ color        │       │ color            │       │ type                 │
│ icon         │       │ sort_order       │       │ config (JSON)        │
│ directory    │       │ created_at       │       │ credential_ref       │
│ sort_order   │       │ updated_at       │       │ tunnel_config (JSON) │
│ folder       │       └──────────────────┘       │ ssl_config (JSON)    │
│ created_at   │                                  │ tags (JSON)          │
│ updated_at   │                                  │ sort_order           │
│ last_accessed│                                  │ created_at           │
└──────────────┘                                  │ updated_at           │
                                                  │ last_connected       │
      ┌──────────────────┐                        └──────────────────────┘
      │   SavedQuery     │                                  │
      ├──────────────────┤                                  │
      │ id (UUID)        │       ┌──────────────────┐       │
      │ project_id (FK)  │       │   QueryHistory   │ *───1 │
      │ connection_id    │       ├──────────────────┤
      │ name             │       │ id (UUID)        │
      │ query_text       │       │ connection_id(FK)│
      │ description      │       │ query_text       │
      │ created_at       │       │ executed_at      │
      │ updated_at       │       │ duration_ms      │
      └──────────────────┘       │ row_count        │
                                 │ status           │
      ┌──────────────────┐       └──────────────────┘
      │    AuditLog      │
      ├──────────────────┤
      │ id (UUID)        │
      │ action           │
      │ entity_type      │
      │ entity_id        │
      │ details (JSON)   │
      │ timestamp        │
      └──────────────────┘
```

### SQLite Schema

```sql
CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    color TEXT DEFAULT '#6366f1',
    icon TEXT,
    directory TEXT,
    sort_order INTEGER DEFAULT 0,
    folder TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_accessed_at TEXT
);

CREATE TABLE environments (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    color TEXT,
    sort_order INTEGER DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(project_id, name)
);

CREATE TABLE connections (
    id TEXT PRIMARY KEY,
    environment_id TEXT NOT NULL REFERENCES environments(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    connection_type TEXT NOT NULL,
    config TEXT NOT NULL,           -- JSON: host, port, database, etc. (non-secret)
    credential_ref TEXT,            -- Reference ID in OS keychain
    tunnel_config TEXT,             -- JSON: SSH tunnel configuration (non-secret)
    ssl_config TEXT,                -- JSON: SSL/TLS settings (non-secret)
    proxy_config TEXT,              -- JSON: Proxy settings
    tags TEXT DEFAULT '[]',         -- JSON array of tag strings
    sort_order INTEGER DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_connected_at TEXT
);

CREATE TABLE saved_queries (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    connection_type TEXT NOT NULL,  -- To show relevant queries per connection type
    name TEXT NOT NULL,
    query_text TEXT NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE query_history (
    id TEXT PRIMARY KEY,
    connection_id TEXT NOT NULL REFERENCES connections(id) ON DELETE CASCADE,
    query_text TEXT NOT NULL,
    executed_at TEXT NOT NULL DEFAULT (datetime('now')),
    duration_ms INTEGER,
    row_count INTEGER,
    status TEXT NOT NULL DEFAULT 'success'  -- 'success', 'error'
);

CREATE TABLE audit_log (
    id TEXT PRIMARY KEY,
    action TEXT NOT NULL,            -- 'connection.access', 'credential.view', 'export', etc.
    entity_type TEXT,                -- 'project', 'environment', 'connection'
    entity_id TEXT,
    details TEXT,                    -- JSON
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Indexes
CREATE INDEX idx_environments_project ON environments(project_id);
CREATE INDEX idx_connections_environment ON connections(environment_id);
CREATE INDEX idx_query_history_connection ON query_history(connection_id);
CREATE INDEX idx_query_history_executed ON query_history(executed_at DESC);
CREATE INDEX idx_audit_log_created ON audit_log(created_at DESC);
CREATE INDEX idx_saved_queries_project ON saved_queries(project_id);
```

---

## 4. Connection Driver Architecture

### Trait Definition

```rust
use async_trait::async_trait;
use serde_json::Value;

#[async_trait]
pub trait ConnectionDriver: Send + Sync {
    /// Unique identifier for this driver type (e.g., "postgres", "mysql")
    fn driver_type(&self) -> &str;

    /// Human-readable display name
    fn display_name(&self) -> &str;

    /// Default port for this connection type
    fn default_port(&self) -> Option<u16>;

    /// URI schemes this driver can handle (e.g., ["postgres", "postgresql"])
    fn uri_schemes(&self) -> Vec<&str>;

    /// Test connectivity and return latency in milliseconds
    async fn test_connection(&self, config: &ConnectionConfig) -> Result<ConnectionTestResult>;

    /// Establish a persistent connection
    async fn connect(&self, config: &ConnectionConfig) -> Result<Box<dyn ActiveConnection>>;

    /// Parse a URI string into a ConnectionConfig
    fn parse_uri(&self, uri: &str) -> Result<ConnectionConfig>;

    /// Build a URI string from a ConnectionConfig
    fn build_uri(&self, config: &ConnectionConfig) -> Result<String>;

    /// Get the configuration form schema (for UI rendering)
    fn config_schema(&self) -> Vec<ConfigField>;
}

#[async_trait]
pub trait ActiveConnection: Send + Sync {
    /// Execute a query and return results
    async fn execute_query(&self, query: &str) -> Result<QueryResult>;

    /// Get database/schema list
    async fn list_databases(&self) -> Result<Vec<DatabaseInfo>>;

    /// Get tables/collections list
    async fn list_tables(&self, database: &str) -> Result<Vec<TableInfo>>;

    /// Get table/collection schema
    async fn describe_table(&self, database: &str, table: &str) -> Result<TableSchema>;

    /// Get server info
    async fn server_info(&self) -> Result<ServerInfo>;

    /// Close the connection
    async fn close(&self) -> Result<()>;

    /// Check if connection is still alive
    async fn is_alive(&self) -> bool;
}
```

### Driver Registry

```rust
pub struct DriverRegistry {
    drivers: HashMap<String, Arc<dyn ConnectionDriver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        let mut registry = Self { drivers: HashMap::new() };

        // Register all built-in drivers
        registry.register(Arc::new(PostgresDriver::new()));
        registry.register(Arc::new(MysqlDriver::new()));
        registry.register(Arc::new(SqliteDriver::new()));
        registry.register(Arc::new(MongoDriver::new()));
        registry.register(Arc::new(RedisDriver::new()));
        registry.register(Arc::new(ElasticsearchDriver::new()));
        registry.register(Arc::new(S3Driver::new()));
        registry.register(Arc::new(AmqpDriver::new()));
        registry.register(Arc::new(KafkaDriver::new()));
        registry.register(Arc::new(NatsDriver::new()));
        registry.register(Arc::new(SmtpDriver::new()));
        registry.register(Arc::new(MemcachedDriver::new()));

        registry
    }

    pub fn detect_from_uri(&self, uri: &str) -> Option<Arc<dyn ConnectionDriver>> {
        // Match URI scheme to registered driver
    }

    pub fn detect_from_env_key(&self, key: &str, value: &str) -> Option<DetectedConnection> {
        // Pattern-match environment variable names and values
    }
}
```

---

## 5. Security Architecture

### Credential Flow

```
┌──────────┐     ┌──────────────┐     ┌──────────────────┐
│  User    │     │   DevBox     │     │   OS Keychain    │
│  Input   │────>│   Backend    │────>│                  │
└──────────┘     │              │     │  macOS Keychain  │
                 │  1. Generate │     │       or         │
                 │     ref ID   │     │  Windows DPAPI   │
                 │              │     │                  │
                 │  2. Store    │     │  Store:          │
                 │     ref in   │     │  Key: devbox/    │
                 │     SQLite   │     │    {ref_id}      │
                 │              │     │  Value: {secret} │
                 │  3. On read, │     │                  │
                 │     fetch by │<────│  Return secret   │
                 │     ref ID   │     │                  │
                 └──────────────┘     └──────────────────┘
```

### Keychain Entry Format

```
Service:  "com.devbox.credentials"
Account:  "{connection_id}"
Data:     JSON {
            "password": "...",
            "ssh_passphrase": "...",
            "api_key": "...",
            "access_key": "...",
            "secret_key": "..."
          }
```

### Encrypted Export Format

```
┌─────────────────────────────────────────┐
│  DevBox Export File (.devbox)            │
├─────────────────────────────────────────┤
│  Header (plaintext):                    │
│    - Magic bytes: "DVBX"               │
│    - Format version: u16               │
│    - Argon2id params:                  │
│        - salt (32 bytes, random)       │
│        - iterations: u32              │
│        - memory_kb: u32              │
│        - parallelism: u32            │
│    - AES-GCM nonce (12 bytes, random)  │
│                                         │
│  Encrypted payload:                     │
│    - AES-256-GCM encrypted JSON        │
│    - Contains projects, environments,   │
│      connections, and credentials       │
│                                         │
│  Footer:                                │
│    - SHA-256 checksum of entire file    │
└─────────────────────────────────────────┘
```

---

## 6. SSH Tunnel Architecture

```
┌──────────────────────────────────────────────────────────┐
│                    Tunnel Manager                         │
│                                                          │
│  ┌────────────────┐  ┌────────────────┐                 │
│  │ Tunnel Pool    │  │ Health Monitor │                 │
│  │                │  │                │                 │
│  │ HashMap<       │  │ - Ping every   │                 │
│  │   ConnId,      │  │   30 seconds   │                 │
│  │   TunnelHandle │  │ - Auto-restart │                 │
│  │ >              │  │   on failure   │                 │
│  └───────┬────────┘  └────────┬───────┘                 │
│          │                    │                          │
│  ┌───────┴────────────────────┴───────┐                 │
│  │          SSH Session               │                 │
│  │                                    │                 │
│  │  Local Port ──> SSH Channel ──>    │                 │
│  │    (auto)      (encrypted)         │                 │
│  │                    │               │                 │
│  │              ┌─────┴─────┐         │                 │
│  │              │ Remote    │         │                 │
│  │              │ Host:Port │         │                 │
│  │              └───────────┘         │                 │
│  └────────────────────────────────────┘                 │
│                                                          │
│  Multi-hop support:                                      │
│  Local ──> Bastion Host ──> Target Host                  │
│                                                          │
│  Reconnection strategy:                                  │
│  - Exponential backoff: 1s, 2s, 4s, 8s, 16s, 30s (max) │
│  - Max retries: 10 (then notify user)                    │
│  - Keepalive interval: 15 seconds                        │
└──────────────────────────────────────────────────────────┘
```

---

## 7. Auto-Detection Pipeline

```
Input (Directory / File / Clipboard)
  │
  ├── Directory Scanner
  │     │
  │     ├── Walk directory (respecting .gitignore)
  │     ├── Find env files: .env, .env.*, docker-compose*.yml
  │     ├── Find config files: database.yml, settings.py, etc.
  │     └── Group by environment (based on filename suffix)
  │
  ├── File Parser (per file type)
  │     │
  │     ├── EnvParser
  │     │     ├── Parse KEY=VALUE pairs
  │     │     ├── Handle quoted values, multiline, comments
  │     │     └── Resolve variable references ($VAR, ${VAR})
  │     │
  │     ├── DockerComposeParser
  │     │     ├── Parse YAML structure
  │     │     ├── Extract service definitions
  │     │     └── Map images to connection types
  │     │
  │     ├── DatabaseYmlParser (Rails)
  │     ├── DjangoSettingsParser
  │     ├── SpringBootParser
  │     ├── DotNetConfigParser
  │     └── WranglerTomlParser
  │
  ├── Connection Detector
  │     │
  │     ├── URI Pattern Matcher
  │     │     └── Match scheme:// patterns to drivers
  │     │
  │     ├── Key Pattern Matcher
  │     │     └── Match env var names to connection types
  │     │
  │     ├── Variable Grouper
  │     │     └── Group related vars (DB_HOST + DB_PORT + ...)
  │     │
  │     └── Cloud Service Detector
  │           └── Detect Supabase, Neon, etc. from URL patterns
  │
  └── Result Presenter
        │
        ├── Deduplicate detected connections
        ├── Assign confidence scores
        ├── Group by environment
        └── Present to user for confirmation
```

---

## 8. Directory Structure

```
devbox/
├── docs/                          # Documentation
├── src-tauri/                     # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── src/
│   │   ├── main.rs                # Entry point
│   │   ├── lib.rs                 # Library root
│   │   ├── commands/              # Tauri command handlers
│   │   │   ├── mod.rs
│   │   │   ├── project.rs
│   │   │   ├── environment.rs
│   │   │   ├── connection.rs
│   │   │   ├── query.rs
│   │   │   ├── scan.rs
│   │   │   ├── import_export.rs
│   │   │   └── settings.rs
│   │   ├── services/              # Business logic
│   │   │   ├── mod.rs
│   │   │   ├── project_service.rs
│   │   │   ├── connection_service.rs
│   │   │   ├── scanner_service.rs
│   │   │   ├── tunnel_service.rs
│   │   │   ├── security_service.rs
│   │   │   └── import_export_service.rs
│   │   ├── drivers/               # Connection drivers
│   │   │   ├── mod.rs
│   │   │   ├── traits.rs          # ConnectionDriver trait
│   │   │   ├── registry.rs        # Driver registry
│   │   │   ├── postgres.rs
│   │   │   ├── mysql.rs
│   │   │   ├── sqlite.rs
│   │   │   ├── mongodb.rs
│   │   │   ├── redis.rs
│   │   │   ├── elasticsearch.rs
│   │   │   ├── s3.rs
│   │   │   ├── amqp.rs
│   │   │   ├── kafka.rs
│   │   │   ├── nats.rs
│   │   │   ├── smtp.rs
│   │   │   └── memcached.rs
│   │   ├── parsers/               # File parsers for auto-detection
│   │   │   ├── mod.rs
│   │   │   ├── env_parser.rs
│   │   │   ├── docker_compose.rs
│   │   │   ├── database_yml.rs
│   │   │   ├── django_settings.rs
│   │   │   ├── spring_boot.rs
│   │   │   ├── dotnet_config.rs
│   │   │   └── wrangler_toml.rs
│   │   ├── db/                    # Local SQLite database
│   │   │   ├── mod.rs
│   │   │   ├── migrations/
│   │   │   └── repository.rs
│   │   ├── security/              # Encryption & keychain
│   │   │   ├── mod.rs
│   │   │   ├── keychain.rs
│   │   │   ├── encryption.rs
│   │   │   └── audit.rs
│   │   ├── tunnel/                # SSH tunnel management
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs
│   │   │   └── health.rs
│   │   └── models/                # Shared data types
│   │       ├── mod.rs
│   │       ├── project.rs
│   │       ├── environment.rs
│   │       ├── connection.rs
│   │       └── query.rs
│   └── icons/                     # Application icons
├── src/                           # Frontend (React + TypeScript)
│   ├── main.tsx                   # Entry point
│   ├── App.tsx                    # Root component
│   ├── components/
│   │   ├── layout/
│   │   │   ├── Sidebar.tsx
│   │   │   ├── MainPanel.tsx
│   │   │   ├── DetailPanel.tsx
│   │   │   └── StatusBar.tsx
│   │   ├── project/
│   │   │   ├── ProjectList.tsx
│   │   │   ├── ProjectCard.tsx
│   │   │   └── ProjectDialog.tsx
│   │   ├── environment/
│   │   │   ├── EnvironmentTabs.tsx
│   │   │   └── EnvironmentDialog.tsx
│   │   ├── connection/
│   │   │   ├── ConnectionList.tsx
│   │   │   ├── ConnectionCard.tsx
│   │   │   ├── ConnectionForm.tsx
│   │   │   ├── ConnectionStatus.tsx
│   │   │   └── ConnectionFromUri.tsx
│   │   ├── query/
│   │   │   ├── QueryEditor.tsx
│   │   │   ├── QueryResults.tsx
│   │   │   └── QueryHistory.tsx
│   │   ├── terminal/
│   │   │   └── EmbeddedTerminal.tsx
│   │   ├── scanner/
│   │   │   ├── ScanDialog.tsx
│   │   │   └── DetectedConnections.tsx
│   │   ├── import-export/
│   │   │   ├── ExportDialog.tsx
│   │   │   └── ImportDialog.tsx
│   │   ├── settings/
│   │   │   └── SettingsDialog.tsx
│   │   └── shared/
│   │       ├── CommandPalette.tsx
│   │       ├── DropZone.tsx
│   │       └── SecretField.tsx
│   ├── hooks/
│   │   ├── useConnection.ts
│   │   ├── useProject.ts
│   │   ├── useTauri.ts
│   │   └── useKeyboard.ts
│   ├── stores/
│   │   ├── projectStore.ts
│   │   ├── connectionStore.ts
│   │   ├── uiStore.ts
│   │   └── settingsStore.ts
│   ├── lib/
│   │   ├── tauri.ts               # Tauri invoke wrappers
│   │   ├── types.ts               # TypeScript type definitions
│   │   └── constants.ts
│   └── styles/
│       └── globals.css
├── package.json
├── tsconfig.json
├── tailwind.config.ts
├── vite.config.ts
└── README.md
```
