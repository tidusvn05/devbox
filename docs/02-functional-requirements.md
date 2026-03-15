# Functional Requirements

## FR-1: Project Management

### FR-1.1: Create Project
- The system SHALL allow users to create a new project with a name, optional description, optional color label, and optional icon.
- The system SHALL validate that project names are unique within the application.
- The system SHALL allow users to associate a local filesystem path with a project.

### FR-1.2: Edit Project
- The system SHALL allow users to rename, change description, color, icon, and associated path of an existing project.

### FR-1.3: Delete Project
- The system SHALL allow users to delete a project.
- The system SHALL prompt for confirmation before deletion.
- The system SHALL delete all associated environments, connections, and stored credentials upon project deletion.

### FR-1.4: Project Organization
- The system SHALL display projects in a sidebar list, sorted by last-accessed time (most recent first) by default.
- The system SHALL support user-defined ordering (drag to reorder).
- The system SHALL support project grouping by user-defined folders/tags.
- The system SHALL display a badge or indicator showing the number of active connections per project.

### FR-1.5: Project Search
- The system SHALL provide a global search (keyboard shortcut: `Cmd/Ctrl + K`) to find projects, environments, and connections by name.

---

## FR-2: Environment Management

### FR-2.1: Create Environment
- The system SHALL allow users to create environments within a project (e.g., `local`, `development`, `staging`, `production`).
- The system SHALL provide default environment templates: `local`, `development`, `staging`, `production`.
- The system SHALL allow custom environment names.
- The system SHALL allow users to assign a color to each environment for visual distinction.

### FR-2.2: Environment Indicators
- The system SHALL display a visual indicator (color-coded tab or badge) for each environment.
- The system SHALL use distinct default colors: green for local, blue for staging, red for production.
- The system SHALL display a warning icon when switching to a production environment.

### FR-2.3: Environment Cloning
- The system SHALL allow users to clone an environment, duplicating all connection configurations (but not credentials) to a new environment.

### FR-2.4: Delete Environment
- The system SHALL allow users to delete an environment and all its connections.
- The system SHALL require confirmation, especially for production environments (double confirmation).

---

## FR-3: Connection Management

### FR-3.1: Supported Connection Types

The system SHALL support the following connection types:

#### Relational Databases
| Service | Protocol | Default Port |
|---------|----------|-------------|
| PostgreSQL | `postgres://` | 5432 |
| MySQL / MariaDB | `mysql://` | 3306 |
| SQLite | File path | N/A |

#### NoSQL Databases
| Service | Protocol | Default Port |
|---------|----------|-------------|
| MongoDB | `mongodb://` / `mongodb+srv://` | 27017 |
| Redis | `redis://` / `rediss://` | 6379 |
| Valkey | `redis://` (compatible) | 6379 |
| Elasticsearch | `http://` / `https://` | 9200 |

#### Cloud Database Services
| Service | Protocol | Connection Method |
|---------|----------|------------------|
| Supabase | `postgres://` | Direct connection / API |
| NeonDB | `postgres://` | Connection string with SNI |
| PlanetScale | `mysql://` | Connection string |
| Upstash | `redis://` / REST API | Connection string / HTTP |
| Turso (LibSQL) | `libsql://` | Connection string |

#### Object Storage
| Service | Protocol | Connection Method |
|---------|----------|------------------|
| AWS S3 | HTTPS | Access Key + Secret Key |
| Cloudflare R2 | S3-compatible | Access Key + Secret Key + Account ID |
| MinIO | S3-compatible | Access Key + Secret Key + Endpoint |
| Google Cloud Storage | HTTPS | Service Account JSON |
| DigitalOcean Spaces | S3-compatible | Access Key + Secret Key + Region |

#### Message Queues
| Service | Protocol | Default Port |
|---------|----------|-------------|
| RabbitMQ | `amqp://` / `amqps://` | 5672 |
| Apache Kafka | `kafka://` | 9092 |
| NATS | `nats://` | 4222 |

#### Other Services
| Service | Protocol | Default Port |
|---------|----------|-------------|
| SMTP | `smtp://` / `smtps://` | 587 / 465 |
| HTTP/REST API | `http://` / `https://` | 80 / 443 |
| GraphQL | `http://` / `https://` | 80 / 443 |
| gRPC | `grpc://` | Various |
| Memcached | `memcached://` | 11211 |

### FR-3.2: Create Connection
- The system SHALL allow users to create a connection by selecting the connection type and filling in configuration fields.
- The system SHALL provide type-specific forms with appropriate fields (host, port, username, password, database name, SSL options, etc.).
- The system SHALL validate connection parameters before saving.
- The system SHALL support a "Test Connection" action that verifies connectivity and displays latency.

### FR-3.3: Connection from URI
- The system SHALL allow users to create a connection by pasting a connection URI/DSN string.
- The system SHALL auto-detect the connection type from the URI scheme.
- The system SHALL parse the URI and populate all configuration fields automatically.
- Supported URI formats:
  ```
  postgres://user:password@host:5432/dbname?sslmode=require
  mysql://user:password@host:3306/dbname
  mongodb+srv://user:password@cluster.mongodb.net/dbname
  redis://user:password@host:6379/0
  amqp://user:password@host:5672/vhost
  ```

### FR-3.4: Edit Connection
- The system SHALL allow users to modify any connection parameter.
- The system SHALL re-validate after changes.

### FR-3.5: Delete Connection
- The system SHALL allow users to delete a connection and its associated credentials.

### FR-3.6: Duplicate Connection
- The system SHALL allow users to duplicate a connection to the same or different environment.

### FR-3.7: Connection Status
- The system SHALL display real-time connection status: `connected`, `disconnected`, `error`, `connecting`.
- The system SHALL support manual "Test Connection" for on-demand verification.
- The system SHALL support optional periodic health checks (configurable interval, default: disabled).

### FR-3.8: Connection Tags
- The system SHALL allow users to tag connections with custom labels (e.g., `primary`, `read-replica`, `backup`).

---

## FR-4: Auto-Detection & Smart Input

### FR-4.1: Directory Scanning
- The system SHALL allow users to select a project directory for automatic environment detection.
- The system SHALL recursively scan for environment files:
  - `.env`, `.env.local`, `.env.development`, `.env.staging`, `.env.production`
  - `.env.dev`, `.env.prod`, `.env.test`
  - `docker-compose.yml`, `docker-compose.*.yml`
  - `config/database.yml` (Rails)
  - `settings.py` / `settings/*.py` (Django)
  - `application.properties` / `application-*.yml` (Spring Boot)
  - `appsettings.json` / `appsettings.*.json` (.NET)
  - `wrangler.toml` (Cloudflare Workers)
- The system SHALL NOT scan directories listed in `.gitignore` or `node_modules/`, `vendor/`, `.git/`.
- The system SHALL map discovered files to environments based on naming convention.

### FR-4.2: Environment Variable Parsing
- The system SHALL parse environment variables and detect connection strings using pattern matching.
- Detection patterns SHALL include:

| Pattern | Detected Service |
|---------|-----------------|
| `DATABASE_URL=postgres://...` | PostgreSQL |
| `DATABASE_URL=mysql://...` | MySQL |
| `MONGODB_URI=mongodb://...` | MongoDB |
| `MONGO_URL=mongodb+srv://...` | MongoDB |
| `REDIS_URL=redis://...` | Redis |
| `REDIS_TLS_URL=rediss://...` | Redis (TLS) |
| `ELASTICSEARCH_URL=http://...` | Elasticsearch |
| `S3_BUCKET=...` + `AWS_ACCESS_KEY_ID=...` | AWS S3 |
| `SUPABASE_URL=https://...supabase.co` | Supabase |
| `NEON_DATABASE_URL=postgres://...neon.tech` | NeonDB |
| `CLOUDFLARE_R2_*` | Cloudflare R2 |
| `RABBITMQ_URL=amqp://...` | RabbitMQ |
| `KAFKA_BROKERS=...` | Kafka |
| `SMTP_HOST=...` + `SMTP_PORT=...` | SMTP |
| `TURSO_DATABASE_URL=libsql://...` | Turso |
| Key contains `DB_HOST`, `DB_PORT`, `DB_USER`, `DB_PASS`, `DB_NAME` | Grouped as relational DB |

- The system SHALL group related variables (e.g., `DB_HOST` + `DB_PORT` + `DB_USER` + `DB_PASS` + `DB_NAME`) into a single connection configuration.
- The system SHALL present detected connections to the user for review before saving.

### FR-4.3: Docker Compose Parsing
- The system SHALL parse `docker-compose.yml` files to detect service definitions.
- The system SHALL extract connection parameters from service configurations (image, ports, environment variables).
- The system SHALL map common Docker images to connection types:
  - `postgres:*` → PostgreSQL
  - `mysql:*` / `mariadb:*` → MySQL
  - `mongo:*` → MongoDB
  - `redis:*` / `valkey:*` → Redis / Valkey
  - `elasticsearch:*` / `opensearchproject/opensearch:*` → Elasticsearch
  - `rabbitmq:*` → RabbitMQ
  - `minio/minio` → MinIO (S3-compatible)

### FR-4.4: Drag & Drop
- The system SHALL accept drag-and-drop of `.env` files, `docker-compose.yml` files, and directories onto the application window.
- The system SHALL accept drag-and-drop of files onto a specific project or environment to associate detected connections accordingly.

### FR-4.5: Clipboard Input
- The system SHALL provide a "Paste from Clipboard" action (keyboard shortcut: `Cmd/Ctrl + V` in connection creation context).
- The system SHALL auto-detect and parse:
  - Single connection URI strings.
  - Multi-line environment variable blocks (e.g., content of a `.env` file).
  - JSON configuration blocks.
- The system SHALL present parsed results for user confirmation.

### FR-4.6: Manual Entry
- The system SHALL always provide manual connection entry as a fallback.
- The system SHALL provide connection type templates with pre-filled default ports and common configurations.

---

## FR-5: Connection Interaction

### FR-5.1: Quick Actions per Connection Type

#### Relational Databases (PostgreSQL, MySQL, SQLite)
- View list of databases and schemas.
- View list of tables with row counts.
- View table structure (columns, types, constraints, indexes).
- Execute SQL queries with syntax highlighting and auto-completion.
- View and export query results (CSV, JSON, SQL).
- View active connections / running queries.

#### MongoDB
- View list of databases and collections.
- View collection documents with JSON viewer.
- Execute queries / aggregation pipelines.
- View collection statistics (document count, size).

#### Redis / Valkey
- Browse keys with pattern filter (e.g., `user:*`).
- View key value, type, and TTL.
- Execute Redis commands.
- View server info and memory usage.
- View keyspace statistics.

#### Elasticsearch
- View indices with document counts and size.
- Execute queries (Query DSL).
- View cluster health and node status.
- View mappings.

#### Object Storage (S3, R2, MinIO, GCS)
- Browse buckets and objects.
- Upload and download files.
- View object metadata.
- Generate pre-signed URLs.
- View bucket policies.

#### Message Queues (RabbitMQ, Kafka, NATS)
- View queues / topics / subjects with message counts.
- Publish test messages.
- Consume / peek messages.
- View consumer groups (Kafka).

#### SMTP
- Send test email.
- Verify connection and authentication.

### FR-5.2: Integrated Terminal
- The system SHALL provide an embedded terminal per connection for CLI-based interaction.
- The system SHALL auto-configure the terminal with connection-specific CLI tools:
  - `psql` for PostgreSQL
  - `mysql` for MySQL
  - `mongosh` for MongoDB
  - `redis-cli` for Redis
  - `aws s3` for S3

### FR-5.3: Query History
- The system SHALL maintain a query history per connection.
- The system SHALL allow users to search, re-execute, and bookmark queries.
- Query history SHALL be stored locally and never included in exports unless explicitly requested.

### FR-5.4: Saved Queries
- The system SHALL allow users to save frequently used queries with a name and optional description.
- Saved queries SHALL be scoped to a project (shared across environments) to enable running the same query against different environments.

---

## FR-6: Networking & Tunneling

### FR-6.1: SSH Tunneling
- The system SHALL support SSH tunnel (local port forwarding) for any connection.
- Configuration fields:
  - SSH Host
  - SSH Port (default: 22)
  - SSH Username
  - Authentication method: password, private key file, SSH agent
  - Private key passphrase (if applicable)
  - Local bind port (auto-assign or manual)
  - Jump host / bastion host (multi-hop)
- The system SHALL manage tunnel lifecycle: start, stop, auto-reconnect on failure.
- The system SHALL display tunnel status and forwarded port information.

### FR-6.2: SSH Key Management
- The system SHALL allow users to import SSH private keys.
- The system SHALL store SSH private keys securely in the OS keychain.
- The system SHALL support SSH agent forwarding as an authentication method.
- The system SHALL support common key formats: RSA, Ed25519, ECDSA (OpenSSH and PEM formats).

### FR-6.3: SOCKS Proxy
- The system SHALL support routing connections through a SOCKS5 proxy.
- Configuration fields:
  - Proxy host
  - Proxy port
  - Proxy authentication (optional)

### FR-6.4: HTTP Proxy
- The system SHALL support HTTP/HTTPS proxy for cloud service connections.
- The system SHALL support proxy authentication.
- The system SHALL respect system-level proxy settings as default.

### FR-6.5: SSL/TLS Configuration
- The system SHALL support SSL/TLS connections for all applicable connection types.
- Configuration options:
  - Enable/disable SSL
  - SSL mode (e.g., `require`, `verify-ca`, `verify-full` for PostgreSQL)
  - Custom CA certificate file
  - Client certificate and key files
  - Skip certificate verification (with security warning)

### FR-6.6: Connection Pooling
- The system SHALL maintain connection pools to avoid repeated handshakes.
- Pool size SHALL be configurable per connection (default: 1 idle connection).
- The system SHALL auto-close idle connections after a configurable timeout.

---

## FR-7: Security & Credential Management

### FR-7.1: OS Keychain Integration
- The system SHALL store all sensitive data (passwords, API keys, tokens, private key passphrases) in the OS-native credential store:
  - **macOS**: Keychain Services (via Security Framework)
  - **Windows**: Windows Credential Manager (via DPAPI)
- The system SHALL NOT store any credentials in plain text on the filesystem.

### FR-7.2: Application Lock
- The system SHALL support an optional application-level lock:
  - Password-based lock.
  - Biometric unlock (Touch ID on macOS, Windows Hello).
  - Auto-lock after configurable idle timeout (default: 15 minutes).

### FR-7.3: Master Password
- The system SHALL support an optional master password for additional encryption.
- When enabled, the master password SHALL be required to unlock the credential store at application startup.
- The master password SHALL NOT be stored anywhere — it SHALL be used to derive an encryption key (using Argon2id KDF).

### FR-7.4: Credential Display
- The system SHALL mask credentials by default in the UI (show as `••••••••`).
- The system SHALL provide a "reveal" toggle to temporarily show credentials.
- The system SHALL provide a "copy to clipboard" action that auto-clears the clipboard after 30 seconds.

### FR-7.5: Audit Log
- The system SHALL maintain a local audit log of security-sensitive actions:
  - Connection access (who connected to what, when)
  - Credential viewed/copied
  - Export performed
  - Settings changed
- The audit log SHALL be stored locally and never exported.

---

## FR-8: Import & Export

### FR-8.1: Export Configuration
- The system SHALL support exporting project configurations in the following formats:
  - **DevBox Encrypted Bundle** (`.devbox`) — AES-256-GCM encrypted, includes all configurations.
  - **JSON** (plain text, credentials excluded by default).
  - **YAML** (plain text, credentials excluded by default).
  - **`.env` file format** (per environment).

### FR-8.2: Export Options
- The system SHALL allow users to select:
  - Which projects to export (one, multiple, or all).
  - Which environments within selected projects.
  - Whether to include credentials (only for encrypted exports).
  - Whether to include SSH keys (only for encrypted exports).
  - Whether to include saved queries.

### FR-8.3: Encrypted Export
- Encrypted exports SHALL use AES-256-GCM encryption.
- The encryption key SHALL be derived from a user-provided password using Argon2id.
- The export file SHALL include a version number for forward compatibility.
- The export file SHALL include a checksum for integrity verification.

### FR-8.4: Import Configuration
- The system SHALL support importing from:
  - DevBox encrypted bundles (`.devbox`).
  - Plain JSON/YAML exports.
  - `.env` files.
  - TablePlus export files (best-effort).
  - DBeaver connection export files (best-effort).
- The system SHALL present a preview of imported items before applying.
- The system SHALL handle merge conflicts (duplicate project/environment names) by prompting the user.

### FR-8.5: Partial Import
- The system SHALL allow users to select which items to import from an export file.
- The system SHALL allow users to map imported projects/environments to existing ones.

---

## FR-9: User Interface

### FR-9.1: Layout
- The system SHALL use a three-panel layout:
  - **Left panel**: Project list (collapsible sidebar).
  - **Center panel**: Environment tabs with connection list.
  - **Right panel / Bottom panel**: Connection details, query editor, or terminal (togglable).

### FR-9.2: Themes
- The system SHALL support light and dark themes.
- The system SHALL support "follow system" theme setting.

### FR-9.3: Keyboard Shortcuts
- The system SHALL provide comprehensive keyboard shortcuts:
  - `Cmd/Ctrl + K`: Global search
  - `Cmd/Ctrl + N`: New connection
  - `Cmd/Ctrl + T`: New terminal tab
  - `Cmd/Ctrl + W`: Close current tab
  - `Cmd/Ctrl + 1-9`: Switch between environments
  - `Cmd/Ctrl + Shift + T`: Test current connection
  - `Cmd/Ctrl + Enter`: Execute query
  - `Cmd/Ctrl + S`: Save current query
  - `Cmd/Ctrl + ,`: Open settings
  - `Cmd/Ctrl + Shift + E`: Export
  - `Cmd/Ctrl + Shift + I`: Import

### FR-9.4: Tabs & Multi-Window
- The system SHALL support tabbed interface for multiple open connections.
- The system SHALL support detaching tabs into separate windows.
- The system SHALL remember window positions and open tabs across sessions.

### FR-9.5: Notifications
- The system SHALL display in-app notifications for:
  - Connection failures.
  - SSH tunnel disconnections.
  - Health check failures.
  - Import/Export completion.

### FR-9.6: Localization
- The system SHALL support English as the primary language.
- The system SHALL be designed with i18n support for future language additions.
- The system SHOULD support Vietnamese as a secondary language.

---

## FR-10: Settings & Preferences

### FR-10.1: General Settings
- Default environment colors.
- Auto-lock timeout.
- Clipboard auto-clear timeout.
- Health check interval.
- Theme selection.
- Language selection.
- Startup behavior (restore last session, show home screen).

### FR-10.2: Connection Defaults
- Default SSH tunnel settings.
- Default SSL/TLS settings.
- Default connection timeout.
- Default query result limit.

### FR-10.3: Data Management
- Clear query history.
- Clear audit log.
- Reset all settings.
- Delete all data (factory reset).
