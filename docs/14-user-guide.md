# DevBox User Guide

This guide covers everything you need to know to use DevBox, the unified environment connection manager for developers. DevBox helps you organize, connect to, and manage all your project databases, caches, message queues, object storage, and other services from a single desktop application.

---

## 1. Getting Started

### 1.1 Installing DevBox

**macOS**

1. Download the `.dmg` file from the [GitHub Releases page](https://github.com/org/devbox/releases):
   - **Apple Silicon (M1/M2/M3/M4):** `DevBox_*_aarch64.dmg`
   - **Intel:** `DevBox_*_x64.dmg`
   - **Universal (recommended):** `DevBox_*_universal.dmg` (runs natively on both)
2. Open the `.dmg` and drag **DevBox.app** into the **Applications** folder.
3. On first launch, macOS Gatekeeper will verify the notarization. Click **Open** if prompted.

**Windows**

1. Download the installer from the [GitHub Releases page](https://github.com/org/devbox/releases):
   - **MSI installer:** `DevBox_*_x64.msi` (recommended, installs to Program Files)
   - **Portable EXE:** `DevBox_*_x64-setup.exe` (no installation required)
2. Run the installer. Windows SmartScreen may show a prompt on first run; click **More info** then **Run anyway**.
3. The MSI installer creates a Start Menu shortcut and registers the `.devbox` file association.

**Linux**

1. Download the package from the [GitHub Releases page](https://github.com/org/devbox/releases):
   - **Debian/Ubuntu:** `DevBox_*_amd64.deb`
   - **AppImage:** `DevBox_*_amd64.AppImage` (runs on any distribution)
2. Install with `sudo dpkg -i DevBox_*.deb` or make the AppImage executable and run it directly.

### 1.2 First Launch and Welcome Screen

When you open DevBox for the first time, you will see the **Welcome Screen** with four options:

| Option | Description |
|--------|-------------|
| **Open a Project Directory** | Point DevBox at a project folder. It will scan `.env` files, `docker-compose.yml`, and framework configs to auto-detect all your connections. |
| **Paste Connection String** | Paste a connection URI from your clipboard (e.g. `postgres://user:pass@host:5432/db`) and DevBox will parse it automatically. |
| **Create Project Manually** | Set up a new project from scratch and add connections by hand. |
| **Import from File** | Import a `.devbox`, `.json`, `.yaml`, or `.env` file. You can also drag and drop files anywhere onto the window. |

### 1.3 Creating Your First Project

1. Click **Create Project Manually** on the welcome screen, or click the **+ New** button at the bottom of the sidebar at any time.
2. Enter a **project name** (must be unique), an optional description, and optionally choose a color label and icon.
3. Optionally associate a **local filesystem path** with the project (the directory where the project source code lives).
4. Click **Create**. Your new project appears in the sidebar and DevBox opens it with the default **Local** environment tab.

---

## 2. Core Concepts

### 2.1 Projects

A **Project** is the top-level organizing concept. It represents a software project or application (e.g. "My SaaS App", "WordPress Site", "Microservice Cluster"). Everything in DevBox is organized under projects.

### 2.2 Environments

Each project contains one or more **Environments**. These represent deployment stages such as `local`, `development`, `staging`, and `production`. Environments are displayed as tabs across the top of the main content area.

DevBox creates default environment templates, but you can create custom environment names as well.

### 2.3 Connections

A **Connection** is a single service endpoint within an environment: a database, a Redis instance, an S3 bucket, a message queue, and so on. Each connection stores all the information needed to connect: host, port, credentials, SSL settings, SSH tunnel configuration, and more.

### 2.4 The Hierarchy

```
Project (e.g. "My SaaS App")
  ├── Environment: Local (green)
  │     ├── PostgreSQL (localhost:5432)
  │     ├── Redis (localhost:6379)
  │     └── MinIO (localhost:9000)
  ├── Environment: Staging (amber)
  │     ├── PostgreSQL (staging-db.example.com)
  │     └── Redis (staging-redis.example.com)
  └── Environment: Production (red)
        ├── PostgreSQL (prod-db.example.com)
        └── Redis (prod-redis.example.com)
```

### 2.5 Environment Color Coding

Environments use color to communicate their risk level at a glance:

| Environment | Default Color | Hex | Visual Treatment |
|-------------|--------------|-----|------------------|
| Local | Green | `#22c55e` | Green tab underline, green badge on connection cards |
| Development | Blue | `#3b82f6` | Blue tab underline, blue badge on connection cards |
| Staging | Amber | `#f59e0b` | Amber tab underline, amber badge on connection cards |
| Production | Red | `#ef4444` | Red tab underline, red badge, shield icon, "PRODUCTION" badge always visible |

You can customize environment colors in project settings.

---

## 3. Managing Projects

### 3.1 Creating a Project

- Click **+ New** at the bottom of the sidebar, or use the command palette (`Cmd/Ctrl + K`) and select "New Project", or use `Cmd/Ctrl + Shift + N`.
- Fill in the project name, optional description, color label, and icon.
- Optionally link a directory path on your filesystem.

### 3.2 Editing a Project

Right-click a project in the sidebar and select **Edit**, or open the project and click the edit icon. You can change the name, description, color, icon, and associated directory path.

### 3.3 Deleting a Project

Right-click a project in the sidebar and select **Delete Project**. DevBox will ask for confirmation. Deleting a project removes all of its environments, connections, and stored credentials permanently.

### 3.4 Project Organization

- Projects are listed in the **left sidebar**, sorted by last-accessed time (most recent first) by default.
- You can **drag to reorder** projects manually.
- You can organize projects into **folders or tag groups**.
- Each project shows a badge with the number of active connections.

### 3.5 Global Search (Cmd+K)

Press `Cmd/Ctrl + K` to open the **Command Palette**. This is a universal search that lets you:

- Search for projects, environments, and connections by name.
- Jump directly to any connection across all projects.
- Access actions like "New Project", "New Connection", "Scan Directory", "Import", "Export", and "Settings".
- View recently accessed connections.

---

## 4. Managing Connections

### 4.1 Adding a Connection Manually

1. Navigate to the desired project and environment tab.
2. Click **+ Add Connection** at the bottom of the connection list, or press `Cmd/Ctrl + N`.
3. Select a **connection type** from the grid: PostgreSQL, MySQL, MongoDB, Redis, Elasticsearch, S3, RabbitMQ, Kafka, SQLite, SMTP, HTTP/REST, GraphQL, gRPC, NATS, Memcached, and more.
4. Fill in the connection form fields (host, port, database, username, password, etc.). Default ports are pre-filled based on the connection type.
5. Optionally configure **SSL/TLS**, **SSH Tunnel**, or **Proxy** settings in the Advanced section.
6. Add **tags** to organize your connections (e.g. `primary`, `read-replica`, `backup`).
7. Click **Test Connection** to verify connectivity before saving.
8. Click **Save**.

### 4.2 Pasting a Connection URI

Instead of filling in fields manually, you can paste a connection URI directly:

1. In the connection form, paste a URI into the "Or paste a connection URI" field:
   ```
   postgres://user:password@host:5432/dbname?sslmode=require
   mysql://user:password@host:3306/dbname
   mongodb+srv://user:password@cluster.mongodb.net/dbname
   redis://user:password@host:6379/0
   amqp://user:password@host:5672/vhost
   ```
2. DevBox auto-detects the connection type and populates all fields from the URI.
3. Review and adjust if needed, then save.

You can also paste directly into the connection list area. Press `Cmd/Ctrl + V` anywhere in the connection list context and DevBox will attempt to parse the clipboard content as a connection URI, `.env` content, or JSON configuration.

### 4.3 Quick Connect Flow

The **Quick Connect** dialog (`app/components/connection/QuickConnectDialog.vue`) provides a streamlined way to go from a connection string to a working connection in seconds:

1. Paste or type a connection URI.
2. DevBox parses it instantly and shows a preview.
3. Click **Connect** to test and save in one step.

### 4.4 Testing Connections

Click **Test Connection** on any connection card or in the connection form. DevBox will:

- Attempt to establish a connection to the service.
- Report success with the measured latency (e.g. "Connected - 12ms").
- Report failure with a diagnostic error message.

### 4.5 Connection Diagnostics

The **Connection Diagnostics** panel (`app/components/connection/ConnectionDiagnostics.vue`) provides detailed troubleshooting information when a connection fails, including:

- DNS resolution status
- TCP connectivity
- SSL/TLS handshake status
- Authentication result
- SSH tunnel status (if applicable)

### 4.6 Connection Status

Each connection card displays a real-time status indicator:

| Status | Display |
|--------|---------|
| Connected | Green dot, latency shown (e.g. "12ms") |
| Disconnected | Gray dot, "Disconnected" label |
| Connecting | Spinning indicator |
| Error | Red dot with error description |

You can enable optional periodic health checks in Settings (disabled by default).

### 4.7 Read-Only Mode

For safety, you can mark any connection as **read-only**. When enabled, DevBox prevents executing write operations (INSERT, UPDATE, DELETE, DROP, etc.) through the query editor.

### 4.8 Tags and Organization

Add custom tags to connections (e.g. `primary`, `read-replica`, `backup`, `shared`). Tags appear as small labels on connection cards and can be used to filter connections within an environment.

---

## 5. Auto-Detection

Auto-detection is a core feature of DevBox. It scans your project directories to find and parse configuration files, then proposes connections for you to review and import.

### 5.1 Scanning a Project Directory

1. Click **Open a Project Directory** on the welcome screen, or right-click a project and select **Scan Directory**, or press `Cmd/Ctrl + Shift + S`.
2. Select the root directory of your project.
3. DevBox recursively scans the directory, skipping `node_modules/`, `vendor/`, `.git/`, and paths listed in `.gitignore`.

### 5.2 What Files Are Detected

DevBox scans for the following file types:

| File Pattern | What DevBox Extracts |
|-------------|---------------------|
| `.env`, `.env.local`, `.env.development`, `.env.staging`, `.env.production`, `.env.dev`, `.env.prod`, `.env.test` | Environment variables containing connection strings and credentials |
| `docker-compose.yml`, `docker-compose.*.yml` | Service definitions with images, ports, and environment variables |
| `config/database.yml` | Rails database configurations |
| `settings.py`, `settings/*.py` | Django database and cache settings |
| `application.properties`, `application-*.yml` | Spring Boot data source configurations |
| `appsettings.json`, `appsettings.*.json` | .NET connection strings |
| `wrangler.toml` | Cloudflare Workers bindings (D1, R2, KV) |

### 5.3 Environment Variable Detection Patterns

DevBox recognizes these common environment variable patterns:

| Variable Pattern | Detected Service |
|-----------------|------------------|
| `DATABASE_URL=postgres://...` | PostgreSQL |
| `DATABASE_URL=mysql://...` | MySQL |
| `MONGODB_URI=mongodb://...` | MongoDB |
| `REDIS_URL=redis://...` / `REDIS_TLS_URL=rediss://...` | Redis |
| `ELASTICSEARCH_URL=http://...` | Elasticsearch |
| `S3_BUCKET` + `AWS_ACCESS_KEY_ID` | AWS S3 |
| `SUPABASE_URL=https://...supabase.co` | Supabase |
| `NEON_DATABASE_URL=postgres://...neon.tech` | NeonDB |
| `CLOUDFLARE_R2_*` | Cloudflare R2 |
| `RABBITMQ_URL=amqp://...` | RabbitMQ |
| `KAFKA_BROKERS=...` | Kafka |
| `SMTP_HOST` + `SMTP_PORT` | SMTP |
| `TURSO_DATABASE_URL=libsql://...` | Turso |
| `DB_HOST` + `DB_PORT` + `DB_USER` + `DB_PASS` + `DB_NAME` | Grouped as a single relational DB connection |

### 5.4 Docker Compose Detection

DevBox maps common Docker images to connection types automatically:

- `postgres:*` maps to PostgreSQL
- `mysql:*` / `mariadb:*` maps to MySQL
- `mongo:*` maps to MongoDB
- `redis:*` / `valkey:*` maps to Redis
- `elasticsearch:*` maps to Elasticsearch
- `rabbitmq:*` maps to RabbitMQ
- `minio/minio` maps to MinIO (S3-compatible)

Port mappings and environment variables from the compose file are extracted to pre-fill connection parameters.

### 5.5 Reviewing and Importing Detected Connections

After scanning, DevBox presents a **Scan Results** dialog showing:

- Detected connections grouped by environment (derived from the source file name, e.g. `.env.staging` becomes the "staging" environment).
- Each connection shows its type, host, and a checkbox for selection.
- A suggested project name (derived from the directory name).

Review the results, uncheck any connections you do not want, adjust the project name, and click **Import Selected**.

### 5.6 Confidence Scoring

DevBox assigns a confidence level to each detected connection based on how clearly the source data identifies the service type and connection parameters. High-confidence detections (e.g. a full `DATABASE_URL` URI) are checked by default. Lower-confidence detections (e.g. partial variable matches) may require manual review.

---

## 6. Working with Connections

### 6.1 SQL Query Editor

For relational database connections (PostgreSQL, MySQL, SQLite), DevBox provides a built-in SQL query editor powered by Monaco Editor (`app/components/query/QueryEditor.vue`):

- **Syntax highlighting** for SQL with auto-completion.
- **Run queries** by pressing `Cmd/Ctrl + Enter` or clicking the Run button.
- **Results table** with row count and execution time, powered by TanStack Table.
- **Export results** to CSV, JSON, or SQL format.
- **Database browser**: view databases, schemas, tables, columns, types, constraints, and indexes.

### 6.2 Running Queries and Viewing Results

1. Open a database connection by clicking on it, then switch to the **Query** tab.
2. Type your SQL in the editor.
3. Press `Cmd/Ctrl + Enter` to execute.
4. Results appear in a scrollable table below the editor, showing row count and execution time (e.g. "247 rows - 34ms").
5. Click **CSV**, **JSON**, or **Copy** to export the results.

### 6.3 Query History and Saved Queries

**Query History** (`app/components/query/QueryHistory.vue`):
- Every query you execute is recorded with a timestamp and execution time.
- Click any history entry to load it back into the editor.
- Search through your history to find past queries.
- History is stored locally and is never included in exports unless explicitly requested.

**Saved Queries**:
- Press `Cmd/Ctrl + S` in the query editor to save a query with a name and optional description.
- Saved queries are scoped to a project (shared across environments), so you can run the same query against local, staging, or production.

### 6.4 Service-Specific Browsers

**Redis Browser**: Browse keys with pattern filters (e.g. `user:*`), view key values with type and TTL information, edit values, set TTLs, and execute Redis commands. View server info including version, memory usage, key count, and connected clients.

**S3/Object Storage Browser**: Browse buckets and objects in a file-manager-like interface, upload and download files, view object metadata, and generate pre-signed URLs.

**MongoDB Browser**: Browse databases and collections, view documents with a JSON viewer, execute queries and aggregation pipelines, and view collection statistics.

**Elasticsearch Browser**: View indices with document counts and sizes, execute Query DSL queries, view cluster health, and inspect mappings.

**Message Queue Browsers** (RabbitMQ, Kafka, NATS): View queues/topics/subjects with message counts, publish test messages, consume or peek at messages, and view consumer groups.

### 6.5 Embedded Terminal

DevBox provides an embedded terminal (`app/components/terminal/EmbeddedTerminal.vue`) powered by xterm.js for CLI-based interaction with any connection.

Open it by clicking the **Terminal** button on a connection card or pressing `Cmd/Ctrl + T`. The terminal is auto-configured with the appropriate CLI tool:

| Connection Type | CLI Tool |
|----------------|----------|
| PostgreSQL | `psql` |
| MySQL | `mysql` |
| MongoDB | `mongosh` |
| Redis | `redis-cli` |
| S3 | `aws s3` |

---

## 7. SSH Tunneling

### 7.1 Setting Up an SSH Tunnel

Many production and staging databases are not directly accessible from your machine. DevBox supports SSH tunneling (local port forwarding) to reach them.

1. Open the connection form (create or edit a connection).
2. In the **Advanced** section, check **SSH Tunnel**.
3. Fill in the SSH configuration:

| Field | Description |
|-------|-------------|
| SSH Host | The hostname or IP of the SSH server (e.g. `bastion.example.com`) |
| SSH Port | Default: 22 |
| SSH Username | Your SSH username |
| Authentication | Choose: **Key file**, **Password**, or **SSH Agent** |
| Key File | Path to your private key (if using key authentication) |
| Local Bind Port | Leave blank for auto-assign, or specify a port |

4. Save the connection. DevBox manages the tunnel lifecycle automatically.

### 7.2 Bastion/Jump Host Configuration

For multi-hop connections (your machine -> bastion -> database), configure the SSH tunnel with the bastion host details. DevBox handles the port forwarding chain so that your connection reaches the target database through the bastion.

The active tunnel status is displayed on the connection card: "SSH Tunnel: Active - via bastion.example.com".

### 7.3 SSH Key Management

- DevBox supports common key formats: **RSA**, **Ed25519**, and **ECDSA** in both OpenSSH and PEM formats.
- Private keys are stored securely in the OS keychain (macOS Keychain / Windows Credential Manager).
- You can also use **SSH Agent forwarding** if your keys are already loaded in your system SSH agent.

### 7.4 Auto-Reconnection

If an SSH tunnel drops, DevBox automatically attempts to reconnect. Tunnel disconnections trigger an in-app notification so you are aware of any interruption.

---

## 8. Import and Export

### 8.1 Export Formats

Open the Export dialog via `Cmd/Ctrl + Shift + E` or through the command palette.

| Format | Extension | Credentials | Description |
|--------|-----------|-------------|-------------|
| DevBox Encrypted Bundle | `.devbox` | Included (encrypted) | AES-256-GCM encrypted bundle. Requires a password to create and to open. Includes all configuration data. |
| JSON | `.json` | Excluded by default | Human-readable JSON. Suitable for version control. |
| YAML | `.yaml` | Excluded by default | Human-readable YAML. Suitable for version control. |
| Env files | `.env` | Included (plain text) | One `.env` file per environment. Standard dotenv format. |

### 8.2 Export Options

The Export dialog lets you choose:

- **Which projects** to export (select one, several, or all).
- **Which environments** within each project.
- **Include credentials** (only available for encrypted exports).
- **Include SSH keys** (only available for encrypted exports).
- **Include saved queries**.

For encrypted exports, you set an encryption password. The encryption key is derived using Argon2id, and the bundle includes a version number and checksum for integrity verification.

### 8.3 Importing Configurations

Open the Import dialog via `Cmd/Ctrl + Shift + I`, through the command palette, or by dragging a file onto the DevBox window.

DevBox can import from:

- **DevBox encrypted bundles** (`.devbox`) -- you will be prompted for the decryption password.
- **JSON/YAML exports** from DevBox.
- **`.env` files** -- parsed the same way as auto-detection.
- **TablePlus export files** (best-effort compatibility).
- **DBeaver connection export files** (best-effort compatibility).

A preview of all items is shown before anything is applied. You can select which items to import and map them to existing projects/environments.

### 8.4 Team Sharing Workflow

1. **Exporter**: Open Export, select the project(s), choose **DevBox Encrypted Bundle**, set a password, and click Export.
2. **Share** the `.devbox` file through your team's secure channel (Slack, email, shared drive, etc.).
3. **Importer**: Open DevBox, drag the `.devbox` file onto the window (or use Import), enter the password, review the preview, and click Import.

### 8.5 Conflict Resolution

When importing into a DevBox instance that already has projects, DevBox detects naming conflicts and prompts you to:

- **Merge** into the existing project (adding new environments/connections).
- **Rename** the imported project.
- **Replace** the existing project entirely.

---

## 9. Security

### 9.1 How Credentials Are Stored

DevBox never stores credentials in plain text on the filesystem. All sensitive data (passwords, API keys, tokens, private key passphrases) is stored in the **OS-native credential store**:

- **macOS**: Keychain Services (via Security Framework)
- **Windows**: Windows Credential Manager (via DPAPI)
- **Linux**: Secret Service API (via libsecret / GNOME Keyring / KDE Wallet)

Non-sensitive configuration (project names, hosts, ports, etc.) is stored in a local SQLite database at:
- macOS: `~/Library/Application Support/com.devbox.app/devbox.db`
- Windows: `%APPDATA%\DevBox\devbox.db`

### 9.2 Master Password (Optional)

You can enable an optional **master password** for an additional layer of encryption:

- When enabled, you must enter the master password each time you launch DevBox.
- The master password is used to derive an encryption key via **Argon2id** (a memory-hard key derivation function).
- The master password itself is never stored anywhere.

### 9.3 Application Lock

DevBox supports an optional application-level lock:

- **Password-based lock**: Require a password to unlock after idle.
- **Biometric unlock**: Touch ID on macOS, Windows Hello on Windows.
- **Auto-lock timeout**: Configurable idle timeout (default: 15 minutes).

### 9.4 Production Safety Features

DevBox includes multiple safeguards for production environments:

- **Visual distinction**: Production environment tabs have a red underline, a "PRODUCTION" badge, and a shield icon on connection cards.
- **Destructive query confirmation**: Running `DROP`, `DELETE`, `TRUNCATE`, or `ALTER` on a production database triggers a confirmation dialog that requires you to type the database name to proceed.
- **Read-only mode**: You can mark production connections as read-only to prevent any write operations.

### 9.5 Clipboard Auto-Clear

When you copy a credential (password, API key, connection URI containing credentials) to the clipboard, DevBox automatically clears the clipboard after **30 seconds**. This timeout is configurable in Settings.

### 9.6 Audit Log

DevBox maintains a local audit log of security-sensitive actions:

- Connection access (which connection, when)
- Credential viewed or copied
- Export performed
- Settings changed

The audit log is stored locally and is never included in exports.

---

## 10. Keyboard Shortcuts

DevBox is designed to be keyboard-first. All primary actions have keyboard shortcuts.

The shortcut system is implemented in `app/composables/useKeyboard.ts`. Shortcuts use `Cmd` on macOS and `Ctrl` on Windows/Linux. The system detects either modifier key.

### Full Shortcut Reference

| Shortcut | Action |
|----------|--------|
| `Cmd/Ctrl + K` | Open global search / command palette |
| `Cmd/Ctrl + N` | New connection |
| `Cmd/Ctrl + Shift + N` | New project |
| `Cmd/Ctrl + T` | New terminal tab |
| `Cmd/Ctrl + W` | Close current tab |
| `Cmd/Ctrl + 1` through `9` | Switch between environment tabs |
| `Cmd/Ctrl + Shift + T` | Test current connection |
| `Cmd/Ctrl + Enter` | Execute query (in query editor) |
| `Cmd/Ctrl + S` | Save current query |
| `Cmd/Ctrl + ,` | Open settings |
| `Cmd/Ctrl + Shift + S` | Scan directory |
| `Cmd/Ctrl + Shift + E` | Export |
| `Cmd/Ctrl + Shift + I` | Import |
| `Cmd/Ctrl + V` | Paste connection string (in connection list context) |

---

## 11. Settings

Access settings via `Cmd/Ctrl + ,` or through the command palette. The settings page is at `app/pages/settings.vue`.

### 11.1 Theme

| Option | Description |
|--------|-------------|
| Light | Light color scheme |
| Dark | Dark color scheme |
| System | Follow your OS light/dark mode preference |

### 11.2 General

- **Startup behavior**: Choose between restoring your last session or showing the home/welcome screen.
- **Language**: English (primary). Vietnamese available as a secondary language. The application is built with i18n support for future languages.

### 11.3 Connection Defaults

- **Default connection timeout**: How long to wait when testing or establishing a connection.
- **Default query result limit**: Maximum number of rows returned by queries.
- **Default SSH tunnel settings**: Pre-fill SSH host, user, and key path for new connections.
- **Default SSL/TLS settings**: Pre-fill SSL mode and CA certificate path.
- **Health check interval**: Set the interval for automatic connection health checks (default: disabled).

### 11.4 Security Settings

- **Auto-lock timeout**: Time before the application locks (default: 15 minutes). Set to "Never" to disable.
- **Master password**: Enable or change your master password.
- **Clipboard auto-clear timeout**: How long before copied credentials are cleared from the clipboard (default: 30 seconds).
- **Biometric unlock**: Enable Touch ID or Windows Hello.

### 11.5 Environment Colors

Customize the default colors assigned to environment names (local, development, staging, production).

### 11.6 Data Management

- **Clear query history**: Remove all stored query history.
- **Clear audit log**: Remove all audit log entries.
- **Reset all settings**: Restore settings to defaults.
- **Delete all data (factory reset)**: Remove all projects, connections, credentials, history, and settings. This is irreversible.
