Create a team with 5 teammates to develop and maintain this project in parallel.


## Project Goal

DevBox is a Tauri 2.x cross-platform desktop application that provides developers
with a unified interface to manage all environment connections (databases, caches,
object storage, message queues, cloud services) across multiple projects, organized
by **Project > Environment > Connections**.

Key features:
- **Auto-Detection**: Scan project directories to find `.env`, `docker-compose.yml`,
  and framework config files — auto-detect connection types (PostgreSQL, MySQL, MongoDB,
  Redis, S3, Supabase, NeonDB, etc.) using URI patterns and env variable name matching
- **Smart Input**: Drag & drop `.env` files, paste connection URIs from clipboard,
  or manually configure — minimal user effort
- **Universal Connectivity**: Support 15+ service types — PostgreSQL, MySQL, SQLite,
  MongoDB, Redis, Valkey, Elasticsearch, S3/R2/MinIO, RabbitMQ, Kafka, NATS, SMTP,
  Memcached, plus cloud platforms (Supabase, NeonDB, PlanetScale, Upstash, Turso)
- **Connection Interaction**: SQL query editor (Monaco), key browser (Redis), object
  browser (S3), document viewer (MongoDB), embedded terminal per connection
- **SSH Tunneling & Proxy**: Local port forwarding, bastion/jump host multi-hop,
  SOCKS5 proxy, HTTP proxy — auto-reconnect with exponential backoff
- **Secure Credentials**: OS-native keychain (macOS Keychain / Windows Credential Manager),
  optional master password (Argon2id + AES-256-GCM), credential masking, auto-clear clipboard
- **Import/Export**: Encrypted `.devbox` bundles (AES-256-GCM), JSON/YAML/`.env` exports,
  import from TablePlus/DBeaver (best-effort), conflict resolution UI
- **Production Safety**: Red visual indicators, destructive query confirmation with
  database name typing, environment-aware warnings
- **Cross-Platform**: macOS ARM64, macOS Intel, macOS Universal, Windows x86_64

Architecture: Tauri 2.x (Rust backend) + Nuxt 4 (Vue 3 frontend) desktop app.
Rust handles all connection drivers, SSH tunnels, encryption, OS keychain, SQLite
local storage. Frontend handles UI with NuxtUI 4 + Tailwind CSS 4, state via
composables (singleton pattern with module-level refs), Tauri IPC via `invoke()`.

Stack: Tauri 2.x + Rust backend (tokio, russh, sqlx, keyring, aes-gcm, argon2),
Nuxt 4 + NuxtUI 4 + Vue 3 frontend (Monaco Editor, xterm.js, TanStack Table),
tauri-plugin-store for lightweight persistence, SQLite (rusqlite + WAL) for main data.

Reference: Use /home/dev/anime-hub as starter kit for Tauri + Nuxt 4 project structure,
Tauri command patterns, composable patterns, and build configuration.
Adapt the architecture (SSR disabled, Vite HMR config, Tauri conf structure) to DevBox needs.

Full requirements: see docs/01-product-overview.md through docs/10-glossary.md.


## Teammates

Teammate 1 – Architect & Security Lead (Rust):
  Use Opus.
  Own the core Rust architecture: src-tauri/src/ — lib.rs (Tauri builder, plugin registration,
  state management), models/ (Project, Environment, Connection, Query data types),
  db/ (SQLite schema, migrations, repository layer with WAL mode), security/ (keychain.rs
  for OS-native credential storage via `keyring` crate, encryption.rs for AES-256-GCM +
  Argon2id key derivation, audit.rs for security event logging, memory zeroing via `zeroize`).
  Design and implement the ConnectionDriver trait system (traits.rs) and DriverRegistry
  (registry.rs) — define async trait interface: test_connection, connect, parse_uri,
  build_uri, config_schema. Design the data flow between SQLite (non-secret config) and
  OS keychain (credentials by UUID reference). Design encrypted export format (.devbox):
  file header structure, AES-256-GCM payload, SHA-256 checksum, Argon2id KDF parameters.
  Design SSH tunnel architecture: TunnelManager, connection pooling, auto-reconnect
  with exponential backoff, health monitoring. Design master password flow (optional
  DEK encryption layer). Own security specification enforcement — TLS requirements,
  input validation at command layer, log sanitization (never log secrets), mlock for
  credential memory. Review all teammate PRs for security issues.
  Register new commands in lib.rs generate_handler![].

Teammate 2 – Connection Drivers & Networking Engineer (Rust):
  Use Sonnet.
  Own src-tauri/src/drivers/ — implement all ConnectionDriver trait implementations
  following the architecture defined by Teammate 1: postgres.rs, mysql.rs, sqlite.rs,
  mongodb.rs, redis.rs, elasticsearch.rs, s3.rs, amqp.rs, kafka.rs, nats.rs, smtp.rs,
  memcached.rs. Each driver implements: test_connection (verify connectivity + return
  latency), connect (establish persistent connection), parse_uri / build_uri (connection
  string handling), config_schema (UI form field definitions), and ActiveConnection
  methods (execute_query, list_databases, list_tables, describe_table, server_info).
  Own src-tauri/src/tunnel/ — implement SSH tunnel manager using `russh` crate:
  local port forwarding, bastion/jump host multi-hop, SSH key management (RSA, Ed25519,
  ECDSA), SSH agent integration, host key verification with TOFU (Trust On First Use),
  keepalive (15s interval), auto-reconnect (exponential backoff: 1s→30s max, 10 retries).
  Own src-tauri/src/commands/ — implement all Tauri command handlers: project CRUD,
  environment CRUD, connection CRUD + test, query execution, scan/detect, import/export,
  settings. Handle SOCKS5 and HTTP proxy routing for cloud service connections.
  Handle SSL/TLS configuration per connection (custom CA, client certs, verification modes).
  Follow security patterns from Teammate 1 — never expose credentials to frontend,
  resolve secrets server-side only.

Teammate 3 – Frontend Engineer (Nuxt + Vue):
  Use Sonnet.
  Own app/ — all pages, components, layouts, composables, stores, and UI logic.
  Reference /home/dev/anime-hub for Nuxt 4 + NuxtUI 4 patterns: SSR disabled,
  composable singleton pattern (module-level refs, not Pinia), Tauri invoke() wrappers,
  layouts with sidebar navigation.
  Build pages: index.vue (project library grid), project/[id].vue (environment tabs +
  connection list), connection/[id].vue (connection detail + query editor), settings.vue
  (app preferences), import.vue and export.vue (wizard-style dialogs).
  Build components: layout/Sidebar.vue (project list, search, collapsible, drag-to-reorder),
  layout/MainPanel.vue (environment tabs with color indicators), layout/StatusBar.vue
  (active connections count, tunnel status), project/ProjectCard.vue and ProjectDialog.vue,
  environment/EnvironmentTabs.vue (color-coded, production warning badge),
  connection/ConnectionCard.vue (type icon, status indicator, latency),
  connection/ConnectionForm.vue (type-specific fields, URI paste input, advanced SSH/SSL/proxy sections),
  connection/ConnectionStatus.vue (real-time status badge), query/QueryEditor.vue (Monaco Editor
  with SQL syntax highlighting, auto-completion, Cmd+Enter to execute), query/QueryResults.vue
  (TanStack Table with virtual scrolling, CSV/JSON export), query/QueryHistory.vue,
  terminal/EmbeddedTerminal.vue (xterm.js), scanner/ScanDialog.vue (directory picker +
  progress bar), scanner/DetectedConnections.vue (grouped by environment, confidence badges,
  checkboxes), import-export/ExportDialog.vue (format selection, project checkboxes,
  password input), import-export/ImportDialog.vue (file picker, preview, conflict resolution),
  shared/CommandPalette.vue (Cmd+K global search), shared/DropZone.vue (drag & drop overlay),
  shared/SecretField.vue (masked input with reveal toggle + copy-to-clipboard with 30s auto-clear).
  Build composables: useProject.ts, useConnection.ts, useSettings.ts, useTauri.ts (invoke wrappers),
  useKeyboard.ts (shortcut registration). Build Zustand-style stores with module-level refs.
  Implement drag & drop for .env files, clipboard paste detection (Cmd+V → auto-parse URI),
  dark/light theme with system follow, responsive panel layout (collapsible sidebar, resizable panels).
  Use NuxtUI 4 components (UButton, UInput, USelect, UModal, UTabs, UCard, UBadge, UTooltip,
  UDropdownMenu, etc.) and Tailwind CSS 4 for styling.

Teammate 4 – Auto-Detection & Import/Export Engineer:
  Use Opus.
  Own src-tauri/src/parsers/ — implement all file parsers for the auto-detection pipeline:
  env_parser.rs (parse .env KEY=VALUE with quoted values, multiline, comments, variable
  references $VAR/${VAR}), docker_compose.rs (parse YAML, extract services, map images
  to connection types, extract port mappings + environment credentials),
  database_yml.rs (Rails config/database.yml — map adapters to types, handle ERB references),
  django_settings.rs (parse DATABASES + CACHES dicts, handle os.environ.get()),
  spring_boot.rs (parse JDBC URLs, spring.redis.*, spring.data.mongodb.*),
  dotnet_config.rs (parse ConnectionStrings section, ADO.NET key=value format),
  wrangler_toml.rs (parse [vars], [env.*] sections, [[d1_databases]], [[r2_buckets]]).
  Own src-tauri/src/services/scanner_service.rs — implement directory scanning:
  recursive walk respecting .gitignore (via `ignore` crate), excluded directories list
  (node_modules, vendor, .git, __pycache__, etc.), max depth 5, monorepo detection
  (packages/*, apps/*), file-to-environment mapping by naming convention.
  Implement connection detection: URI pattern matcher (scheme:// → driver), env key name
  matcher (regex patterns), variable grouper (DB_HOST + DB_PORT + ... → single connection),
  cloud service detector (URL domain patterns → Supabase/Neon/etc.), confidence scoring
  (0-100 based on completeness), deduplication (same host+port+db = same connection,
  priority: .env > docker-compose > framework config).
  Own src-tauri/src/services/import_export_service.rs — implement all import/export logic:
  export to .devbox (encrypted bundle with binary header format), JSON, YAML, .env formats;
  import from .devbox (decrypt + validate), JSON/YAML, .env files, TablePlus plist (best-effort),
  DBeaver data-sources.json (best-effort). Handle conflict resolution logic (duplicate project/
  environment/connection detection). Handle version compatibility (forward + backward).
  Build the clipboard parsing pipeline: detect URI → parse, detect .env content → parse,
  detect JSON config → parse.

Teammate 5 – QA & DevOps Engineer:
  Use Sonnet.
  Own testing infrastructure and CI/CD pipeline.
  Write and maintain Rust unit tests for: all ConnectionDriver implementations (test against
  Docker containers — postgres:16, mysql:8, mongo:7, redis:7, elasticsearch:8, rabbitmq:3,
  minio, nats, memcached), SSH tunnel establishment + reconnection, encryption/decryption
  round-trips (AES-256-GCM + Argon2id), keychain store/retrieve/delete operations,
  all parser modules (env, docker-compose, Rails, Django, Spring Boot, .NET, wrangler.toml),
  scanner directory walk + file discovery, connection URI parsing + building,
  import/export round-trip (export → import → verify identical), confidence scoring accuracy.
  Write frontend tests (Vitest + Vue Test Utils): composable CRUD operations, component
  rendering (ConnectionForm field validation, ScanDialog result display, ExportDialog
  option handling), clipboard paste detection, drag & drop event handling.
  Write E2E tests (Playwright): first-launch onboarding flow, directory scan → detected
  connections → import, manual connection create → test → query execution, import/export
  round-trip, keyboard shortcuts (Cmd+K search, Cmd+N new connection).
  Own CI/CD (GitHub Actions): lint (cargo clippy + eslint + prettier), test (cargo test +
  vitest), security audit (cargo audit + npm audit + cargo deny), build matrix
  (macOS ARM64, macOS Intel, macOS Universal, Windows x86_64), code signing
  (Apple Developer ID + notarization, Microsoft Authenticode), auto-update manifest
  generation, release workflow (GitHub Releases + changelog). Own docker-compose.test.yml
  for integration test services. Maintain build scripts in package.json (dev, build,
  build:mac-intel, build:mac-arm, build:mac-universal). Validate cross-platform builds.
  Audit injection/query code for security risks (SQL injection, XSS from external content).
