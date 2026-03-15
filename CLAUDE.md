# DevBox

## Project Overview

DevBox is a cross-platform desktop application (Tauri 2.x + Nuxt 4) for managing developer environment connections. It organizes databases, caches, object storage, message queues, and other services into a **Project > Environment > Connection** hierarchy. Credentials are stored securely in the OS keychain, never in SQLite.

## Tech Stack

- **Backend:** Rust (Tauri 2.x), SQLite (rusqlite), tokio async runtime
- **Frontend:** Nuxt 4 (compatibility mode), Vue 3, NuxtUI 4, Tailwind CSS 4, TypeScript
- **Key Rust crates:** rusqlite, keyring, aes-gcm, argon2, zeroize, russh, tokio-postgres, mysql_async, mongodb, redis, elasticsearch, aws-sdk-s3, lapin, rdkafka, async-nats, lettre, thiserror, tracing, async-trait, serde
- **Key frontend deps:** @tauri-apps/api, @nuxt/ui, @tanstack/vue-table, monaco-editor, @xterm/xterm, @vueuse/core, zod

## Project Structure

```
devbox/
├── app/                          # Nuxt 4 frontend (uses app/ directory convention)
│   ├── components/               # Vue components organized by domain
│   │   ├── connection/           # Connection management UI
│   │   ├── environment/          # Environment UI
│   │   ├── project/              # Project UI
│   │   ├── query/                # Query editor, results, history
│   │   ├── scanner/              # Directory/file scan UI
│   │   ├── import-export/        # Import/export UI
│   │   ├── terminal/             # Terminal emulator (xterm)
│   │   ├── layout/               # App shell, sidebar, nav
│   │   └── shared/               # Reusable components
│   ├── composables/              # Vue composables (state + Tauri IPC)
│   │   ├── useTauri.ts           # ALL Tauri invoke() calls (single entry point)
│   │   ├── useProject.ts         # Project state management
│   │   ├── useConnection.ts      # Connection state management
│   │   ├── useQuery.ts           # Query state management
│   │   ├── useScanner.ts         # Scanner state
│   │   ├── useSettings.ts        # Settings state
│   │   ├── useImportExport.ts    # Import/export state
│   │   └── useKeyboard.ts        # Keyboard shortcuts
│   ├── types/                    # TypeScript type definitions (must match Rust models)
│   ├── pages/                    # File-based routing
│   │   ├── index.vue             # Home / project list
│   │   ├── project/              # Project detail pages
│   │   ├── connection/           # Connection detail pages
│   │   └── settings.vue          # Settings page
│   ├── layouts/                  # Nuxt layouts
│   └── assets/                   # CSS, static assets
├── src-tauri/                    # Rust backend
│   └── src/
│       ├── lib.rs                # App setup, state init, command registration
│       ├── main.rs               # Entry point
│       ├── commands/             # Tauri IPC command handlers
│       │   ├── project.rs        # CRUD for projects
│       │   ├── environment.rs    # CRUD for environments
│       │   ├── connection.rs     # CRUD + test/clone/diagnose connections
│       │   ├── query.rs          # Execute queries, history, saved queries
│       │   ├── tunnel.rs         # SSH tunnel management
│       │   ├── scan.rs           # Directory/file scanning
│       │   ├── import_export.rs  # Import/export operations
│       │   └── settings.rs       # App settings
│       ├── db/                   # SQLite database layer
│       │   ├── mod.rs            # Database struct, migrations, WAL mode
│       │   └── repository.rs     # All SQL queries (parameterized)
│       ├── drivers/              # Connection driver implementations
│       │   ├── traits.rs         # ConnectionDriver + ActiveConnection traits
│       │   ├── registry.rs       # Driver registry (lookup by type/scheme)
│       │   ├── postgres.rs       # PostgreSQL driver
│       │   ├── mysql.rs          # MySQL driver
│       │   ├── sqlite.rs         # SQLite driver
│       │   ├── mongodb.rs        # MongoDB driver
│       │   ├── redis.rs          # Redis driver
│       │   ├── elasticsearch.rs  # Elasticsearch driver
│       │   ├── s3.rs             # S3/R2/MinIO driver
│       │   ├── amqp.rs           # RabbitMQ (AMQP) driver
│       │   ├── kafka.rs          # Kafka driver
│       │   ├── nats.rs           # NATS driver
│       │   ├── smtp.rs           # SMTP driver
│       │   └── memcached.rs      # Memcached driver
│       ├── models/               # Data models (serde Serialize/Deserialize)
│       │   ├── project.rs        # Project, Environment models
│       │   ├── connection.rs     # Connection, ConnectionConfig models
│       │   ├── query.rs          # QueryResult, QueryHistory, SavedQuery
│       │   └── environment.rs    # Environment models
│       ├── security/             # Credential storage, encryption
│       ├── services/             # Business logic (ConnectionPool, etc.)
│       ├── tunnel/               # SSH tunnel implementation (russh)
│       └── parsers/              # Config file parsers (env detection)
├── docs/                         # Specifications and design documents
├── tests/                        # E2E and integration tests
├── nuxt.config.ts                # Nuxt configuration (SSR disabled)
├── package.json                  # Frontend dependencies and scripts
└── vitest.config.ts              # Unit test configuration
```

## Development Commands

- `bun install` -- install frontend dependencies
- `bun tauri:dev` -- run in development mode (hot-reload for both frontend and backend)
- `bun tauri:build` -- production build for current platform
- `bun tauri:build:mac-arm` -- build for Apple Silicon
- `bun tauri:build:mac-universal` -- build universal macOS binary
- `cargo check` -- check Rust compilation (run from src-tauri/)
- `cargo test` -- run Rust tests (run from src-tauri/)
- `bun test` -- run frontend unit tests (vitest)
- `bun test:watch` -- run frontend tests in watch mode
- `bun test:coverage` -- run frontend tests with coverage
- `bun test:e2e` -- run Playwright end-to-end tests
- `bun lint` -- lint frontend (eslint + prettier)
- `bun lint:fix` -- auto-fix lint issues
- `bun typecheck` -- run TypeScript type checking

## Architecture Patterns

### Rust Backend

- **Error handling:** Use `thiserror` for typed errors (see `DriverError` in `drivers/traits.rs`). Tauri commands return `Result<T, String>` -- map internal errors with `.map_err(|e| e.to_string())`.
- **Logging:** Use `tracing` macros (`info!`, `warn!`, `error!`, `debug!`). NEVER log credentials or secrets.
- **Database:** SQLite via rusqlite with WAL mode enabled. The `Database` struct wraps `Mutex<Connection>` for thread-safe access. All queries live in `db/repository.rs` and MUST use parameterized queries (never string interpolation for SQL).
- **Credentials:** Stored in OS keychain via the `keyring` crate. NEVER store credentials in SQLite. Sensitive memory must be zeroized after use (via `zeroize` crate).
- **New commands:** Add the function to the appropriate file in `commands/`, then register it in `lib.rs` inside `tauri::generate_handler![]`.
- **Connection drivers:** Implement the `ConnectionDriver` trait (in `drivers/traits.rs`) and optionally `ActiveConnection`. Register new drivers in `drivers/registry.rs`.
- **State management:** Tauri managed state -- `Database`, `KeychainService`, `DriverRegistry`, `ConnectionPool`, `TunnelManager` are injected into commands via `tauri::State<>`.
- **Async:** Use `tokio` runtime. Driver methods are async via `#[async_trait]`.

### Frontend (Nuxt 4)

- **State:** Composable singleton pattern with module-level `ref()`s. Do NOT use Pinia. Each domain has a composable (e.g., `useProject()`, `useConnection()`).
- **Tauri IPC:** ALL `invoke()` calls go through `app/composables/useTauri.ts`. Never call `invoke()` directly from components.
- **Components:** Use NuxtUI 4 components (`UButton`, `UInput`, `UModal`, `UTabs`, `UTable`, `USelect`, `UBadge`, etc.).
- **Styling:** Tailwind CSS 4 with NuxtUI design tokens. No custom CSS unless absolutely necessary.
- **Types:** Defined in `app/types/`. TypeScript types MUST match corresponding Rust model structs.
- **Form validation:** Use Zod schemas.
- **Query editor:** Monaco Editor for SQL editing.
- **Terminal:** xterm.js for terminal emulation.
- **Tables:** TanStack Table (vue-table) for data grids.

## Important Rules

- SSR is disabled (`ssr: false` in nuxt.config.ts) -- this is a desktop app, not a web app.
- Never expose credentials to the frontend. The backend handles all credential storage and retrieval.
- Production environments should get red visual indicators and destructive query confirmations.
- All SQL in `repository.rs` must use parameterized queries to prevent injection.
- Sensitive memory (passwords, keys) must be zeroized after use.
- The Nuxt 4 compatibility mode is enabled (`future.compatibilityVersion: 4`), so use the `app/` directory structure.
- Frontend dev server runs on port 3000, HMR on port 3001.
- Rust minimum version is 1.77.2.
