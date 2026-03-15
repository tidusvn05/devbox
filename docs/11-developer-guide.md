# Developer Setup & Guide

This document covers everything needed to build, run, and contribute to DevBox -- a Tauri 2 desktop application with a Nuxt 3 frontend and Rust backend for managing developer environment connections.

---

## 1. Prerequisites

### Required Tooling

| Tool | Version | Purpose |
|------|---------|---------|
| **Node.js** | >= 18 | Nuxt/Vite toolchain |
| **Bun** | >= 1.0 (recommended) | Package manager & script runner. npm/pnpm also work but all `package.json` scripts assume `bun`. |
| **Rust** | >= 1.77.2 (see `rust-version` in `Cargo.toml`) | Tauri backend |
| **Tauri CLI** | 2.x (`@tauri-apps/cli`) | Installed as a devDependency; accessed via `bun tauri:dev` |

### Platform-Specific Dependencies

#### Linux (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  patchelf \
  libssl-dev
```

The `rdkafka` crate requires `cmake` for its `cmake-build` feature:

```bash
sudo apt-get install -y cmake
```

#### macOS

Install Xcode Command Line Tools:

```bash
xcode-select --install
```

No additional system libraries are required on macOS. The `cmake` build dependency for `rdkafka` can be installed via Homebrew:

```bash
brew install cmake
```

#### Windows

- Install [Microsoft Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload.
- Install [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (usually pre-installed on Windows 10+).
- Install CMake from https://cmake.org/download/ or via `winget install Kitware.CMake`.

---

## 2. Environment Setup

### Step-by-Step from Clone to Running

```bash
# 1. Clone the repository
git clone <repo-url> devbox
cd devbox

# 2. Install frontend dependencies
bun install

# 3. Verify Rust toolchain
rustup show           # Should show stable >= 1.77.2
cargo --version

# 4. Start the development server (frontend + backend)
bun run tauri:dev
```

`tauri:dev` does the following (configured in `src-tauri/tauri.conf.json`):
1. Runs `bun run dev` as the `beforeDevCommand`, which starts the Nuxt dev server on `http://localhost:3000`.
2. Compiles and launches the Tauri Rust backend, which opens a WebView window pointed at the dev server.

### Environment Variables

Vite exposes variables prefixed with `VITE_` or `TAURI_` to the frontend (configured in `nuxt.config.ts`).

For integration tests, the CI workflow sets the following environment variables. You can mirror these locally when running `cargo test`:

| Variable | Example Value |
|----------|---------------|
| `TEST_POSTGRES_URL` | `postgres://test:test@localhost:5432/test` |
| `TEST_MYSQL_URL` | `mysql://test:test@localhost:3306/test` |
| `TEST_MONGO_URL` | `mongodb://test:test@localhost:27017` |
| `TEST_REDIS_URL` | `redis://localhost:6379` |
| `TEST_AMQP_URL` | `amqp://guest:guest@localhost:5672` |
| `TEST_NATS_URL` | `nats://localhost:4222` |
| `TEST_MEMCACHED_URL` | `memcache://localhost:11211` |
| `TEST_ELASTICSEARCH_URL` | `http://localhost:9200` |
| `TEST_MINIO_URL` | `http://localhost:9000` |
| `TEST_MINIO_ACCESS_KEY` | `minioadmin` |
| `TEST_MINIO_SECRET_KEY` | `minioadmin` |

---

## 3. Project Structure

```
devbox/
├── app/                          # Nuxt 3 frontend (compatibility version 4)
│   ├── app.vue                   # Root application component
│   ├── app.config.ts             # Nuxt app configuration
│   ├── assets/css/main.css       # Global CSS (Tailwind)
│   ├── components/               # Vue single-file components
│   │   ├── connection/           # ConnectionForm, ConnectionCard, QuickConnectDialog, etc.
│   │   ├── environment/          # EnvironmentTabs
│   │   ├── import-export/        # ExportDialog, ImportDialog
│   │   ├── layout/               # Sidebar, StatusBar
│   │   ├── project/              # ProjectDialog, ProjectCard
│   │   ├── query/                # QueryEditor (Monaco), QueryResults, QueryHistory
│   │   ├── scanner/              # ScanDialog, DetectedConnections
│   │   ├── shared/               # CommandPalette, DropZone, SecretField
│   │   └── terminal/             # EmbeddedTerminal (xterm.js)
│   ├── composables/              # Vue composables (singleton pattern)
│   │   ├── useTauri.ts           # Central Tauri IPC wrapper (invoke calls)
│   │   ├── useProject.ts         # Project state management
│   │   ├── useConnection.ts      # Connection state management
│   │   ├── useConnectionUtils.ts # Connection helper utilities
│   │   ├── useEnvironmentUtils.ts# Environment helper utilities
│   │   ├── useQuery.ts           # Query execution & history
│   │   ├── useScanner.ts         # Directory scanner state
│   │   ├── useSettings.ts        # App settings state
│   │   ├── useImportExport.ts    # Import/export operations
│   │   ├── useKeyboard.ts        # Keyboard shortcut handling
│   │   └── useUtils.ts           # General utilities
│   ├── layouts/                  # Nuxt layouts
│   ├── pages/                    # File-based routing
│   │   ├── index.vue             # Main dashboard
│   │   ├── settings.vue          # Settings page
│   │   ├── project/[id].vue      # Project detail page
│   │   └── connection/[id].vue   # Connection detail / query page
│   ├── types/                    # TypeScript type definitions
│   │   ├── connection.ts         # Connection, ConnectionType, ConfigField, etc.
│   │   ├── project.ts            # Project, Environment types
│   │   ├── query.ts              # QueryResult, SavedQuery, DiagnosticStep, etc.
│   │   ├── scanner.ts            # ScanResult, DetectedConnectionInfo
│   │   ├── settings.ts           # Settings types
│   │   └── import-export.ts      # ImportResult, ExportOptions
│   └── utils/                    # Pure utility functions
├── src-tauri/                    # Rust / Tauri backend
│   ├── Cargo.toml                # Rust dependencies & crate configuration
│   ├── tauri.conf.json           # Tauri window, build, and security configuration
│   ├── build.rs                  # Tauri build script
│   ├── icons/                    # Application icons for all platforms
│   ├── src/
│   │   ├── main.rs               # Binary entry point (calls lib::run)
│   │   ├── lib.rs                # Application bootstrap: Tauri builder, state setup, command registration
│   │   ├── commands/             # Tauri IPC command handlers (one file per domain)
│   │   │   ├── mod.rs
│   │   │   ├── project.rs        # CRUD for projects
│   │   │   ├── environment.rs    # CRUD for environments
│   │   │   ├── connection.rs     # CRUD, test, search, clone, diagnose, quick connect
│   │   │   ├── query.rs          # Execute queries, saved queries, history
│   │   │   ├── scan.rs           # Directory/file scanning, URI parsing
│   │   │   ├── import_export.rs  # Binary & JSON import/export
│   │   │   ├── settings.rs       # Key-value settings store
│   │   │   └── tunnel.rs         # SSH tunnel management
│   │   ├── db/                   # SQLite persistence layer
│   │   │   ├── mod.rs            # Database struct (rusqlite, WAL mode, migrations)
│   │   │   ├── repository.rs     # Repository pattern for all entities
│   │   │   └── migrations/       # SQL migration files
│   │   ├── drivers/              # Connection driver abstraction
│   │   │   ├── mod.rs            # Module re-exports
│   │   │   ├── traits.rs         # ConnectionDriver + ActiveConnection traits, DriverError
│   │   │   ├── registry.rs       # DriverRegistry (registration, URI/env detection)
│   │   │   ├── postgres.rs       # PostgreSQL driver
│   │   │   ├── mysql.rs          # MySQL / MariaDB driver
│   │   │   ├── sqlite.rs         # SQLite driver
│   │   │   ├── mongodb.rs        # MongoDB driver
│   │   │   ├── redis.rs          # Redis / Valkey driver
│   │   │   ├── elasticsearch.rs  # Elasticsearch driver
│   │   │   ├── s3.rs             # S3-compatible storage driver
│   │   │   ├── amqp.rs           # RabbitMQ / AMQP driver
│   │   │   ├── kafka.rs          # Apache Kafka driver
│   │   │   ├── nats.rs           # NATS messaging driver
│   │   │   ├── smtp.rs           # SMTP email driver
│   │   │   └── memcached.rs      # Memcached driver
│   │   ├── models/               # Data models (serde-serializable structs & enums)
│   │   │   ├── mod.rs
│   │   │   ├── project.rs        # Project, CreateProject, UpdateProject
│   │   │   ├── environment.rs    # Environment, CreateEnvironment, UpdateEnvironment
│   │   │   ├── connection.rs     # Connection, ConnectionType, ConnectionConfig, etc.
│   │   │   └── query.rs          # QueryResult, SavedQuery, QueryHistory, DiagnosticStep, etc.
│   │   ├── parsers/              # Config file parsers for auto-detection
│   │   │   ├── mod.rs            # ConfigParser trait, parse_uri(), detect_cloud_service()
│   │   │   ├── env_parser.rs     # .env / .env.* file parser
│   │   │   ├── docker_compose.rs # docker-compose.yml parser
│   │   │   ├── database_yml.rs   # Rails database.yml parser
│   │   │   ├── django_settings.rs# Django settings.py parser
│   │   │   ├── spring_boot.rs    # Spring Boot application.properties/yml parser
│   │   │   ├── dotnet_config.rs  # .NET appsettings.json parser
│   │   │   └── wrangler_toml.rs  # Cloudflare Wrangler toml parser
│   │   ├── security/             # Security layer
│   │   │   ├── mod.rs
│   │   │   ├── keychain.rs       # OS keychain integration (keyring crate)
│   │   │   ├── encryption.rs     # AES-256-GCM encryption with Argon2 KDF
│   │   │   └── audit.rs          # Audit logging
│   │   ├── services/             # Business logic layer
│   │   │   ├── mod.rs
│   │   │   ├── project_service.rs    # Project/environment business rules
│   │   │   ├── connection_service.rs # Connection lifecycle management
│   │   │   ├── connection_pool.rs    # Pooled active connections
│   │   │   ├── scanner_service.rs    # Directory scanning orchestration
│   │   │   ├── import_export_service.rs # Import/export with encryption
│   │   │   ├── security_service.rs   # Security orchestration
│   │   │   └── tunnel_service.rs     # SSH tunnel service
│   │   └── tunnel/               # SSH tunnel subsystem
│   │       ├── mod.rs            # TunnelConfig, SshAuthMethod, TunnelStatus types
│   │       ├── manager.rs        # TunnelManager (start/stop/status)
│   │       └── health.rs         # Tunnel health monitoring
│   └── tests/                    # Rust integration tests
│       ├── driver_integration_tests.rs
│       ├── parser_tests.rs
│       ├── scanner_tests.rs
│       ├── encryption_tests.rs
│       ├── keychain_tests.rs
│       └── new_features_tests.rs
├── tests/                        # Frontend tests
│   ├── setup.ts                  # Vitest setup (mocks, global config)
│   ├── mocks/nuxt-imports.ts     # Mock #imports for Vitest
│   ├── unit/                     # Vitest unit tests
│   └── e2e/                      # Playwright E2E tests
│       ├── onboarding.spec.ts
│       ├── connection-management.spec.ts
│       ├── scan-and-import.spec.ts
│       ├── import-export.spec.ts
│       └── keyboard-shortcuts.spec.ts
├── .github/workflows/
│   ├── ci.yml                    # Lint, test (Rust + frontend), security audit, build check
│   └── release.yml               # Release pipeline
├── docker-compose.test.yml       # Local test services (Postgres, MySQL, MongoDB, Redis, etc.)
├── nuxt.config.ts                # Nuxt configuration (SSR off, Tauri-compatible Vite settings)
├── vitest.config.ts              # Vitest configuration
├── playwright.config.ts          # Playwright E2E configuration
├── package.json                  # Frontend dependencies & scripts
└── tsconfig.json                 # TypeScript configuration
```

---

## 4. Development Workflow

### Running in Dev Mode

```bash
bun run tauri:dev
```

This is the primary development command. It:
1. Starts Nuxt at `http://localhost:3000` (via `beforeDevCommand`).
2. Compiles the Rust backend with debug optimizations.
3. Opens the Tauri window connected to the Nuxt dev server at `http://localhost:3000`.

The Nuxt dev server uses HMR over WebSocket on port 3001 (`nuxt.config.ts`), so frontend changes are reflected instantly without restarting the Rust backend.

Rust backend changes require a recompile. Tauri CLI watches `src-tauri/src/` and automatically triggers `cargo build` on file changes.

### Frontend-Only Development

If you are only working on UI components and do not need the Tauri backend:

```bash
bun run dev
```

This starts the Nuxt dev server at `http://localhost:3000`. Tauri `invoke()` calls will fail in this mode, so you need to guard or mock them. The composable `useTauri.ts` is the single point where all IPC calls are made, making it easy to stub.

### Backend-Only Development

For working on Rust code without launching the full application:

```bash
# Type checking
cd src-tauri && cargo check

# Build library only
cd src-tauri && cargo build --lib

# Run unit tests
cd src-tauri && cargo test --lib

# Run a specific test
cd src-tauri && cargo test --lib test_name
```

### Hot Reload Behavior

| Layer | Behavior |
|-------|----------|
| Vue templates / `<script setup>` | Instant HMR via Vite |
| CSS (Tailwind) | Instant HMR |
| Rust source (`src-tauri/src/`) | Tauri CLI detects changes, triggers `cargo build`, and restarts the backend process. Takes 5-30s depending on what changed. |
| `tauri.conf.json` | Requires manual restart of `tauri:dev` |
| `Cargo.toml` | Requires manual restart of `tauri:dev` |

---

## 5. Code Conventions

### Rust Backend

**Error handling** uses `thiserror` for typed errors:

```rust
#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Query execution failed: {0}")]
    QueryFailed(String),
    // ...
}
```

Tauri commands return `Result<T, String>`, converting internal errors via `.map_err(|e| e.to_string())`. Services and drivers use their own typed error enums internally.

**Logging** uses the `tracing` crate:

```rust
use tracing::{info, debug};

info!("DevBox application initialized");
debug!("Parsing {} with {}", path.display(), parser.name());
```

The log level is configured via the `RUST_LOG` environment variable (default: `info`). In debug builds, the Tauri log plugin uses `Debug` level; in release builds, `Warn`.

**Module structure** follows a layered architecture:
- `commands/` -- Tauri command handlers (thin layer, validation and delegation)
- `services/` -- Business logic
- `db/repository.rs` -- Data access (Repository pattern)
- `drivers/` -- External connection drivers (trait-based polymorphism)
- `models/` -- Shared data structures
- `parsers/` -- Config file parsing
- `security/` -- Encryption, keychain, audit

**Async**: Tauri async commands use `async fn` and run on the Tokio runtime. Connection drivers implement `#[async_trait]`. The SQLite database uses synchronous `rusqlite` behind a `Mutex<Connection>`.

### Frontend

**Composable singleton pattern**: Each domain area has a composable (e.g., `useProject()`, `useConnection()`, `useQuery()`) that provides reactive state and methods. All Tauri IPC calls are centralized in `useTauri.ts`, which wraps `invoke()` from `@tauri-apps/api/core` with typed return values.

**UI framework**: NuxtUI 4 (`@nuxt/ui` v4.5+) provides the component library. Icons come from `@iconify-json/lucide`.

**TypeScript types** in `app/types/` mirror the Rust models. They are defined manually (not auto-generated) and must be kept in sync with the Rust `models/` structs.

**Data tables** use `@tanstack/vue-table` for the query results grid.

**Editor**: Monaco Editor (`monaco-editor`) powers the query editor. xterm.js (`@xterm/xterm`) powers the embedded terminal.

**State management**: No Pinia or Vuex. State lives in composables using Vue 3 `ref()` / `reactive()` / `computed()`. The `@tauri-apps/plugin-store` is available for persistent frontend settings.

### Naming Conventions

| Context | Convention | Example |
|---------|-----------|---------|
| Rust files | `snake_case` | `connection_service.rs` |
| Rust types | `PascalCase` | `ConnectionTestResult` |
| Rust functions | `snake_case` | `create_connection` |
| Tauri commands | `snake_case` (Rust), `camelCase` (JS) | Rust: `create_project`, JS: `createProject` |
| Vue components | `PascalCase` files | `ConnectionForm.vue` |
| Composables | `use` prefix, `camelCase` | `useConnection.ts` |
| TypeScript types | `PascalCase` | `ConnectionType` |
| CSS | Tailwind utility classes | -- |

**Note on Tauri command names**: Tauri automatically converts `snake_case` Rust function names to `snake_case` command names on the JS side. The `useTauri.ts` wrapper then presents them as `camelCase` methods.

---

## 6. Testing

### Rust Unit Tests

```bash
cd src-tauri
cargo test --lib
```

Unit tests live alongside the source code (inline `#[cfg(test)]` modules) or in `src-tauri/tests/`. They use `tempfile` for temporary directories and `Database::in_memory()` for database-dependent tests.

### Rust Integration Tests

Integration tests require running services. Start them with Docker Compose:

```bash
docker compose -f docker-compose.test.yml up -d
```

Wait for all healthchecks to pass, then run:

```bash
cd src-tauri
TEST_POSTGRES_URL=postgres://test:test@localhost:5432/test \
TEST_MYSQL_URL=mysql://test:test@localhost:3306/test \
TEST_MONGO_URL=mongodb://test:test@localhost:27017 \
TEST_REDIS_URL=redis://localhost:6379 \
TEST_AMQP_URL=amqp://guest:guest@localhost:5672 \
TEST_NATS_URL=nats://localhost:4222 \
TEST_MEMCACHED_URL=memcache://localhost:11211 \
TEST_ELASTICSEARCH_URL=http://localhost:9200 \
TEST_MINIO_URL=http://localhost:9000 \
TEST_MINIO_ACCESS_KEY=minioadmin \
TEST_MINIO_SECRET_KEY=minioadmin \
cargo test --test '*'
```

The `docker-compose.test.yml` file provides: PostgreSQL 16, MySQL 8, MongoDB 7, Redis 7, Elasticsearch 8.12, RabbitMQ 3, MinIO (S3), NATS, Memcached, and Kafka.

### Frontend Unit Tests (Vitest)

```bash
bun run test:unit          # Single run
bun run test:watch         # Watch mode
bun run test:coverage      # With V8 coverage
```

Configuration is in `vitest.config.ts`. Tests live in `tests/unit/`. The test environment is `jsdom`. Path alias `~` maps to `app/`, and `#imports` is mocked via `tests/mocks/nuxt-imports.ts`.

Coverage thresholds (enforced in CI):
- Lines: 70%
- Functions: 70%
- Branches: 60%
- Statements: 70%

### E2E Tests (Playwright)

```bash
bun run test:e2e           # Headless run
bun run test:e2e:ui        # Interactive UI mode
```

Playwright tests live in `tests/e2e/`. The configuration (`playwright.config.ts`) automatically starts `bun run tauri:dev` as a web server, targeting `http://localhost:3000`. Tests run in Chromium only, sequentially (single worker), with a 60-second timeout.

### CI Pipeline

The GitHub Actions CI workflow (`.github/workflows/ci.yml`) runs four jobs:

1. **Lint**: `cargo clippy`, `cargo fmt --check`, `eslint`, `prettier --check`, `nuxt typecheck`
2. **Rust Tests**: Unit + integration tests with all Docker services as GitHub Actions service containers
3. **Frontend Tests**: `vitest run`
4. **Security Audit**: `cargo audit` + `npm audit`
5. **Build Check**: Compilation on Linux (x86_64), macOS (ARM + Intel), and Windows (x86_64)

---

## 7. Debugging

### Rust Backend Debugging

**Logging**: Set the `RUST_LOG` environment variable before launching:

```bash
RUST_LOG=debug bun run tauri:dev
RUST_LOG=devbox_lib=trace bun run tauri:dev    # Verbose for just the app
```

**Debugger (VS Code)**: Use the `CodeLLDB` extension. Add a launch configuration:

```json
{
  "type": "lldb",
  "request": "launch",
  "name": "Debug Tauri",
  "cargo": {
    "args": ["build", "--manifest-path=src-tauri/Cargo.toml", "--no-default-features"]
  },
  "args": [],
  "cwd": "${workspaceFolder}"
}
```

**Debugger (CLion/RustRover)**: Create a Cargo run configuration pointing to `src-tauri/` with the `devbox` binary target.

### Frontend DevTools

The Nuxt devtools are disabled by default (`devtools: { enabled: false }` in `nuxt.config.ts`). Standard browser DevTools are available via right-click > Inspect in the Tauri window (debug builds only).

To enable Nuxt devtools, temporarily set `devtools: { enabled: true }` in `nuxt.config.ts`.

### Tauri IPC Debugging

All Tauri IPC calls go through `useTauri.ts`. To debug IPC:

1. **Console logging**: Add `console.log` in `useTauri.ts` before/after `invoke()` calls.
2. **Rust-side tracing**: Add `tracing::debug!()` calls in the relevant `commands/*.rs` handler.
3. **Error inspection**: Tauri commands return `Result<T, String>`. Errors are surfaced as rejected promises on the JS side. Check both the browser console and the terminal running `tauri:dev`.

The Rust backend logs appear in the terminal where you ran `bun run tauri:dev`.

---

## 8. Common Issues & Troubleshooting

### `tauri:dev` fails to start

- **Missing system dependencies**: Re-run the platform-specific dependency install commands from section 1.
- **Port 3000 already in use**: Kill the existing process or change `devServer.port` in `nuxt.config.ts` and `build.devUrl` in `tauri.conf.json`.
- **CMake not found**: The `rdkafka` crate requires CMake. Install it via your system package manager.

### Rust compilation errors after pulling

```bash
cd src-tauri && cargo clean && cargo build
```

If `Cargo.lock` was updated, dependencies may need to be re-fetched.

### WebView blank screen on Linux

Ensure `libwebkit2gtk-4.1-dev` is installed (not the older 4.0 version). Tauri 2 requires WebKitGTK 4.1.

### `invoke` errors in browser-only mode

When running `bun run dev` without Tauri, all `invoke()` calls will throw because there is no Tauri runtime. Either:
- Run `bun run tauri:dev` instead.
- Mock `invoke` in your test/dev setup.

### Integration tests fail with connection errors

Ensure Docker services are running and healthy:

```bash
docker compose -f docker-compose.test.yml ps
```

All services must show `healthy` status. Elasticsearch and Kafka may take 30-60 seconds to become ready.

### SQLite "database is locked" errors during tests

The app uses WAL mode and a 5-second busy timeout (`PRAGMA busy_timeout=5000`). If you see locking errors in tests, ensure you are not running multiple test processes against the same database file. Unit tests should use `Database::in_memory()`.

### HMR not working in Tauri window

The Vite HMR WebSocket runs on port 3001 (`nuxt.config.ts`). Ensure this port is not blocked. If HMR still fails, check that `hmr.host` is set to `0.0.0.0` and `hmr.protocol` is `ws` (not `wss`).

### Build targets

```bash
bun run tauri:build                    # Default target for current platform
bun run tauri:build:mac-arm            # macOS Apple Silicon
bun run tauri:build:mac-intel          # macOS Intel
bun run tauri:build:mac-universal      # macOS Universal binary
bun run tauri:build:windows            # Windows x86_64
```

The build process runs `bun run generate` (Nuxt static generation) first, then compiles the Rust binary with the generated frontend embedded.
