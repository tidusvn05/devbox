# Tauri Command API Reference

This document covers every Tauri IPC command exposed by the DevBox backend. Commands are invoked from the frontend using `invoke()` from `@tauri-apps/api/core`, wrapped by the `useTauri()` composable in `app/composables/useTauri.ts`.

All commands return `Result<T, String>` on the Rust side, which maps to `Promise<T>` on the frontend (rejecting with a string error message on failure).

---

## Conventions

- **Parameter names** use `camelCase` on the JS side and are automatically deserialized to `snake_case` on the Rust side by Tauri.
- **UUID parameters** are passed as strings and parsed server-side. Invalid UUIDs produce an error.
- **Optional parameters** should be passed as `null` (not `undefined`) when absent.
- **JSON objects** (`serde_json::Value` on Rust side) are plain JavaScript objects.

---

## Project Commands

Source: `src-tauri/src/commands/project.rs`

### `create_project`

Create a new project.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `name` | `string` | Yes | Project name |
| `description` | `string \| null` | No | Project description |
| `color` | `string \| null` | No | Hex color code (e.g., `"#6366f1"`) |
| `icon` | `string \| null` | No | Icon identifier (e.g., `"zap"`) |
| `directory` | `string \| null` | No | Associated filesystem directory |
| `folder` | `string \| null` | No | Logical folder for grouping projects |

**Returns**: `Project`

```typescript
const project = await invoke<Project>('create_project', {
  name: 'My App',
  description: 'Production services',
  color: '#6366f1',
  icon: 'zap',
  directory: '/home/user/my-app',
  folder: null,
})
```

**Errors**: Propagates database errors as strings.

---

### `get_project`

Retrieve a single project by ID.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Project UUID |

**Returns**: `Project`

**Errors**: Invalid UUID format; project not found.

---

### `list_projects`

List all projects.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| _(none)_ | | | |

**Returns**: `Project[]`

---

### `update_project`

Update an existing project. Only provided fields are modified.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Project UUID |
| `name` | `string \| null` | No | New name |
| `description` | `string \| null` | No | New description |
| `color` | `string \| null` | No | New color |
| `icon` | `string \| null` | No | New icon |
| `directory` | `string \| null` | No | New directory |
| `sortOrder` | `number \| null` | No | Display sort order |
| `folder` | `string \| null` | No | Logical folder |

**Returns**: `Project` (updated)

---

### `delete_project`

Delete a project and all its child environments/connections.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Project UUID |

**Returns**: `void`

---

## Environment Commands

Source: `src-tauri/src/commands/environment.rs`

### `create_environment`

Create a new environment within a project.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectId` | `string` | Yes | Parent project UUID |
| `name` | `string` | Yes | Environment name (e.g., "Production", "Staging") |
| `color` | `string \| null` | No | Hex color code |

**Returns**: `Environment`

```typescript
const env = await invoke<Environment>('create_environment', {
  projectId: '550e8400-e29b-41d4-a716-446655440000',
  name: 'Production',
  color: '#ef4444',
})
```

---

### `list_environments`

List all environments for a project.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectId` | `string` | Yes | Parent project UUID |

**Returns**: `Environment[]`

---

### `update_environment`

Update an environment. Only provided fields are modified.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Environment UUID |
| `name` | `string \| null` | No | New name |
| `color` | `string \| null` | No | New color |
| `sortOrder` | `number \| null` | No | Display sort order |

**Returns**: `Environment` (updated)

---

### `delete_environment`

Delete an environment and all its connections.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Environment UUID |

**Returns**: `void`

---

## Connection Commands

Source: `src-tauri/src/commands/connection.rs`

### `create_connection`

Create a new connection within an environment.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `environmentId` | `string` | Yes | Parent environment UUID |
| `name` | `string` | Yes | Connection name (1-255 chars) |
| `connectionType` | `string` | Yes | One of: `postgres`, `mysql`, `sqlite`, `mongodb`, `redis`, `elasticsearch`, `s3`, `amqp`, `kafka`, `nats`, `smtp`, `memcached` |
| `config` | `object` | Yes | Driver-specific configuration (JSON) |
| `credentialRef` | `string \| null` | No | Reference to keychain credential |
| `tunnelConfig` | `object \| null` | No | SSH tunnel configuration |
| `sslConfig` | `object \| null` | No | SSL/TLS configuration |
| `proxyConfig` | `object \| null` | No | Proxy configuration |
| `tags` | `string[] \| null` | No | Tags for categorization |
| `readOnly` | `boolean \| null` | No | Enable read-only mode (default: false) |

**Returns**: `Connection`

```typescript
const conn = await invoke<Connection>('create_connection', {
  environmentId: '550e8400-e29b-41d4-a716-446655440000',
  name: 'Main Database',
  connectionType: 'postgres',
  config: {
    host: 'localhost',
    port: 5432,
    database: 'myapp',
    username: 'postgres',
    password: 'secret',
  },
  credentialRef: null,
  tunnelConfig: null,
  sslConfig: null,
  proxyConfig: null,
  tags: ['production', 'primary'],
  readOnly: false,
})
```

**Errors**: Empty name; name exceeds 255 characters; invalid connection type; invalid environment UUID; database errors.

---

### `get_connection`

Retrieve a single connection by ID.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Connection UUID |

**Returns**: `Connection`

---

### `list_connections`

List all connections in an environment.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `environmentId` | `string` | Yes | Environment UUID |

**Returns**: `Connection[]`

---

### `update_connection`

Update an existing connection. Only provided fields are modified.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Connection UUID |
| `name` | `string \| null` | No | New name |
| `config` | `object \| null` | No | New driver config |
| `credentialRef` | `string \| null` | No | New credential reference |
| `tunnelConfig` | `object \| null` | No | New tunnel config |
| `sslConfig` | `object \| null` | No | New SSL config |
| `proxyConfig` | `object \| null` | No | New proxy config |
| `tags` | `string[] \| null` | No | New tags |
| `sortOrder` | `number \| null` | No | Display sort order |
| `readOnly` | `boolean \| null` | No | Toggle read-only mode |
| `pinned` | `boolean \| null` | No | Toggle pinned status |

**Returns**: `Connection` (updated)

---

### `delete_connection`

Delete a connection.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Connection UUID |

**Returns**: `void`

---

### `test_connection`

Test connectivity for a saved connection. Measures latency and retrieves server version.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Connection UUID |

**Returns**: `ConnectionTestResult`

```typescript
interface ConnectionTestResult {
  success: boolean
  latency_ms: number | null   // Milliseconds if successful
  server_version: string | null
  error: string | null         // Error message if failed
}
```

---

### `test_connection_config`

Test connectivity using raw configuration (without saving a connection first). Useful for the connection creation form "Test" button.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionType` | `string` | Yes | Driver type string |
| `config` | `object` | Yes | Connection configuration JSON |

**Returns**: `ConnectionTestResult`

```typescript
const result = await invoke<ConnectionTestResult>('test_connection_config', {
  connectionType: 'postgres',
  config: { host: 'localhost', port: 5432, database: 'test', username: 'postgres' },
})
```

---

### `search_connections`

Search connections across name, host, tags, and connection type.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `query` | `string` | Yes | Search query string |
| `projectId` | `string \| null` | No | Scope search to a project |

**Returns**: `Connection[]`

---

### `clone_connection`

Clone a connection to a different environment. Copies all configuration including credentials, tunnel, SSL, proxy, and tags.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Source connection UUID |
| `targetEnvironmentId` | `string` | Yes | Target environment UUID |
| `newName` | `string \| null` | No | Name for the clone (defaults to `"<original> (copy)"`) |

**Returns**: `Connection` (the new clone)

---

### `diagnose_connection`

Run multi-step connection diagnostics: DNS resolution, port reachability, TLS handshake, and authentication.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |

**Returns**: `DiagnosticStep[]`

```typescript
interface DiagnosticStep {
  name: string                  // e.g., "DNS Resolution", "Port Check", "TLS", "Auth"
  status: 'pass' | 'fail' | 'skip'
  detail: string | null         // Human-readable detail
  hint: string | null           // Suggested fix if failed
}
```

---

### `quick_connect`

Create a project, environment, and connection in one step. Finds or creates a "Quick Connections" project with a "Default" environment, then creates the connection inside it.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionType` | `string` | Yes | Driver type string |
| `config` | `object` | Yes | Connection configuration JSON |
| `name` | `string \| null` | No | Connection name (defaults to `"<type> connection"`) |

**Returns**: `{ connection_id: string, project_id: string, environment_id: string }`

```typescript
const result = await invoke('quick_connect', {
  connectionType: 'redis',
  config: { host: 'localhost', port: 6379 },
  name: 'Local Redis',
})
// result.connection_id, result.project_id, result.environment_id
```

---

### `store_credential`

Store a secret (password, API key, etc.) in the OS keychain.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection ID used as the keychain key |
| `secret` | `string` | Yes | The secret value to store |

**Returns**: `void`

---

### `get_driver_schema`

Get the configuration form schema for a driver type. Returns field definitions used to dynamically render the connection form UI.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `driverType` | `string` | Yes | Driver type string (e.g., `"postgres"`) |

**Returns**: `ConfigField[]`

```typescript
interface ConfigField {
  key: string          // Field key (e.g., "host", "port")
  label: string        // Display label
  field_type: 'text' | 'password' | 'number' | 'toggle' | 'filepath' | 'textarea' | { select: string[] }
  required: boolean
  default_value: string | null
  placeholder: string | null
  help_text: string | null
}
```

**Errors**: Unknown driver type.

---

## Query Commands

Source: `src-tauri/src/commands/query.rs`

### `execute_query`

Execute a query against a connection. Uses the connection pool to reuse active connections. Enforces read-only mode if enabled on the connection. Records the query in history.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |
| `query` | `string` | Yes | The query/command to execute |

**Returns**: `QueryResult`

```typescript
interface QueryResult {
  columns: { name: string; data_type: string }[]
  rows: any[][]          // Array of row arrays (positional, matching columns)
  row_count: number
  duration_ms: number
}
```

**Errors**:
- Read-only violation: `"This connection is in read-only mode. Only SELECT, SHOW, DESCRIBE, and EXPLAIN queries are allowed."`
- Connection failures, query syntax errors, or timeout.

```typescript
const result = await invoke<QueryResult>('execute_query', {
  connectionId: '550e8400-e29b-41d4-a716-446655440000',
  query: 'SELECT * FROM users LIMIT 10',
})
```

**Read-only enforcement**: When `read_only` is `true` on the connection, only queries starting with `SELECT`, `SHOW`, `DESCRIBE`, `EXPLAIN`, `DESC`, or `\d` (case-insensitive) are permitted.

---

### `create_saved_query`

Save a query for later reuse.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectId` | `string` | Yes | Project UUID to associate with |
| `connectionType` | `string` | Yes | The connection type this query is for |
| `name` | `string` | Yes | Query name |
| `queryText` | `string` | Yes | The query text |
| `description` | `string \| null` | No | Optional description |

**Returns**: `SavedQuery`

```typescript
interface SavedQuery {
  id: string
  project_id: string
  connection_type: string
  name: string
  query_text: string
  description: string | null
  created_at: string    // ISO 8601
  updated_at: string
}
```

---

### `list_saved_queries`

List all saved queries for a project.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectId` | `string` | Yes | Project UUID |

**Returns**: `SavedQuery[]`

---

### `delete_saved_query`

Delete a saved query.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | `string` | Yes | Saved query UUID |

**Returns**: `void`

---

### `get_query_history`

Retrieve execution history for a connection.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |
| `limit` | `number \| null` | No | Max entries to return (default: 100) |

**Returns**: `QueryHistory[]`

```typescript
interface QueryHistory {
  id: string
  connection_id: string
  query_text: string
  executed_at: string   // ISO 8601
  duration_ms: number | null
  row_count: number | null
  status: string        // "success" or "error"
}
```

---

## Scan Commands

Source: `src-tauri/src/commands/scan.rs`

### `scan_directory`

Scan a directory tree for connection configuration files. Parses `.env` files, `docker-compose.yml`, `database.yml` (Rails), Django `settings.py`, Spring Boot `application.properties`/`yml`, .NET `appsettings.json`, and Wrangler `wrangler.toml`.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `path` | `string` | Yes | Absolute path to directory |

**Returns**: `ScanResult`

```typescript
interface ScanResult {
  detected_connections: DetectedConnectionInfo[]
  scanned_files: number
  errors: string[]
}

interface DetectedConnectionInfo {
  name: string
  connection_type: string
  config: {
    host: string | null
    port: number | null
    database: string | null
    username: string | null
    password: string | null
    uri: string | null
    cloud_service: string | null
  }
  source_file: string
  environment_hint: string | null   // e.g., "local", "production"
  confidence: number                // 0.0 to 1.0
}
```

The scanner:
- Walks up to 5 directories deep (configurable).
- Respects `.gitignore`.
- Skips `node_modules`, `vendor`, `.git`, `__pycache__`, `venv`, `dist`, `build`, `target`, and similar directories.
- Skips files larger than 1 MB.
- Groups related environment variables (e.g., `DB_HOST` + `DB_PORT` + `DB_USER` into one connection).
- Deduplicates connections with the same host/port/database.
- Detects cloud services from hostnames (Supabase, Neon, PlanetScale, Upstash, AWS RDS, MongoDB Atlas, etc.).
- Scans monorepo sub-directories (`packages/`, `apps/`, `services/`).

**Errors**: Path is not a directory.

---

### `scan_file`

Scan a single file for connection configurations.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `path` | `string` | Yes | Absolute path to file |

**Returns**: `ScanResult`

**Errors**: Path is not a file.

---

### `parse_connection_uri`

Parse a connection URI (or pasted .env content, or JSON config) and return detected connection information.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `uri` | `string` | Yes | Connection URI, .env content, or JSON |

**Returns**: `DetectedConnectionInfo`

```typescript
const info = await invoke<DetectedConnectionInfo>('parse_connection_uri', {
  uri: 'postgres://user:pass@db.example.com:5432/mydb',
})
```

Supports URI schemes: `postgres://`, `postgresql://`, `mysql://`, `mongodb://`, `mongodb+srv://`, `redis://`, `rediss://`, `amqp://`, `amqps://`, `nats://`, `kafka://`, `smtp://`, `smtps://`, `s3://`, `sqlite://`, `file://`.

Also accepts:
- `.env` format: `DATABASE_URL=postgres://...`
- JSON with `ConnectionStrings` key (.NET format)

**Errors**: `"Could not detect any connection from the provided input"`

---

## Import/Export Commands

Source: `src-tauri/src/commands/import_export.rs`

### `export_projects`

Export projects as an encrypted binary blob. Optionally includes credentials.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectIds` | `string[]` | Yes | Project UUIDs to export |
| `includeCredentials` | `boolean` | Yes | Whether to include passwords/secrets |
| `password` | `string \| null` | No | Encryption password (required if `includeCredentials` is true) |

**Returns**: `number[]` (byte array of the encrypted export)

---

### `import_projects`

Import projects from an encrypted binary blob.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `data` | `number[]` | Yes | Byte array from `export_projects` |
| `password` | `string \| null` | No | Decryption password (if export was encrypted) |

**Returns**: `ImportResult`

```typescript
interface ImportResult {
  projects_imported: number
  environments_imported: number
  connections_imported: number
  warnings: string[]
}
```

**Errors**: Wrong password; corrupted data; incompatible format version.

---

### `export_json`

Export projects as a plain JSON string (no encryption, no credentials).

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `projectIds` | `string[]` | Yes | Project UUIDs to export |

**Returns**: `string` (JSON)

---

### `import_json`

Import projects from a JSON string.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `json` | `string` | Yes | JSON string from `export_json` |

**Returns**: `ImportResult`

---

## Settings Commands

Source: `src-tauri/src/commands/settings.rs`

### `get_setting`

Get a single setting value by key.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `key` | `string` | Yes | Setting key |

**Returns**: `string | null`

---

### `set_setting`

Set a setting value.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `key` | `string` | Yes | Setting key |
| `value` | `string` | Yes | Setting value |

**Returns**: `void`

---

### `get_all_settings`

Get all settings as a key-value map.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| _(none)_ | | | |

**Returns**: `Record<string, string>`

---

## Tunnel Commands

Source: `src-tauri/src/commands/tunnel.rs`

### `start_tunnel`

Start an SSH tunnel for a connection. Returns the local port number.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |
| `config` | `TunnelConfig` | Yes | SSH tunnel configuration |

**Returns**: `number` (local port)

```typescript
interface TunnelConfig {
  ssh_host: string
  ssh_port: number
  ssh_user: string
  auth_method: SshAuthMethod
  remote_host: string
  remote_port: number
  local_port: number | null     // null = auto-assign
  jump_hosts: JumpHost[]
}

type SshAuthMethod =
  | { type: 'password'; password: string }
  | { type: 'private_key'; key_path: string; passphrase: string | null }
  | { type: 'agent' }

interface JumpHost {
  host: string
  port: number
  user: string
  auth_method: SshAuthMethod
}
```

```typescript
const localPort = await invoke<number>('start_tunnel', {
  connectionId: '550e8400-...',
  config: {
    ssh_host: 'bastion.example.com',
    ssh_port: 22,
    ssh_user: 'deploy',
    auth_method: { type: 'agent' },
    remote_host: 'db.internal',
    remote_port: 5432,
    local_port: null,
    jump_hosts: [],
  },
})
```

---

### `stop_tunnel`

Stop an active SSH tunnel.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |

**Returns**: `void`

---

### `get_tunnel_status`

Get the current status of a tunnel.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `connectionId` | `string` | Yes | Connection UUID |

**Returns**: `TunnelStatus | null`

```typescript
type TunnelStatus = 'disconnected' | 'connecting' | 'connected' | 'reconnecting' | 'failed'
```

Returns `null` if no tunnel has been started for this connection.

---

### `list_tunnels`

List all active tunnels.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| _(none)_ | | | |

**Returns**: `[string, TunnelStatus, number][]` -- Array of tuples: `[connection_id, status, local_port]`

---

## Type Reference

### `Project`

```typescript
interface Project {
  id: string              // UUID
  name: string
  description: string | null
  color: string           // Hex color code
  icon: string | null
  directory: string | null
  sort_order: number
  folder: string | null
  created_at: string      // ISO 8601
  updated_at: string
  last_accessed_at: string | null
}
```

### `Environment`

```typescript
interface Environment {
  id: string              // UUID
  project_id: string      // UUID
  name: string
  color: string | null
  sort_order: number
  created_at: string
  updated_at: string
}
```

### `Connection`

```typescript
interface Connection {
  id: string              // UUID
  environment_id: string  // UUID
  name: string
  connection_type: ConnectionType
  config: object          // Driver-specific JSON
  credential_ref: string | null
  tunnel_config: object | null
  ssl_config: object | null
  proxy_config: object | null
  tags: string[]
  sort_order: number
  read_only: boolean
  pinned: boolean
  created_at: string
  updated_at: string
  last_connected_at: string | null
}

type ConnectionType =
  | 'postgres' | 'mysql' | 'sqlite' | 'mongodb'
  | 'redis' | 'elasticsearch' | 's3' | 'amqp'
  | 'kafka' | 'nats' | 'smtp' | 'memcached'
```

### `ConnectionConfig` (driver config object)

The `config` field on a connection is a JSON object with the following common fields:

```typescript
interface ConnectionConfig {
  host?: string
  port?: number
  database?: string
  username?: string
  password?: string
  extra?: Record<string, any>   // Driver-specific fields (e.g., ssl_mode for Postgres)
}
```

Use `get_driver_schema` to retrieve the exact fields and their types for each driver.
