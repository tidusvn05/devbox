<!-- Logo placeholder -->
<p align="center">
  <img src="docs/assets/logo-placeholder.png" alt="DevBox Logo" width="120" />
</p>

<h1 align="center">DevBox</h1>
<p align="center"><strong>Unified Environment Connection Manager</strong></p>

<p align="center">
  <a href="#"><img alt="Build Status" src="https://img.shields.io/github/actions/workflow/status/devbox/devbox/ci.yml?branch=main&style=flat-square" /></a>
  <a href="#license"><img alt="License" src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" /></a>
  <a href="#platform-support"><img alt="Platform" src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey?style=flat-square" /></a>
  <a href="#"><img alt="Version" src="https://img.shields.io/badge/version-0.1.0-orange?style=flat-square" /></a>
</p>

---

## What is DevBox?

Modern software projects run across multiple environments -- development, staging, production -- each with its own constellation of infrastructure connections: databases, caches, object stores, message brokers, and more. Developers routinely juggle separate clients for PostgreSQL, Redis, MongoDB, S3, and others, re-entering credentials and switching context dozens of times a day. Connection details end up scattered across `.env` files, Slack messages, and plain-text notes.

DevBox is a cross-platform desktop application that replaces that chaos with a single, organized workspace. It provides one interface for every service type -- relational databases, document stores, key-value caches, object storage, search engines, message queues, and mail servers -- all arranged around the mental model developers already use: **Project > Environment > Connection**.

Point DevBox at a project directory (or paste a connection URI, drag in an `.env` file, or import a teammate's encrypted config) and it will auto-detect your services, organize them by environment, store credentials securely in your OS keychain, and give you built-in tools to query, browse, and inspect each connection -- all without leaving the app.

## Features

**Auto-Detection**
Scan project directories to discover connections from `.env` files, `docker-compose.yml`, Rails `database.yml`, Django settings, Spring Boot configs, .NET configuration, and Wrangler TOML. Connections are grouped by environment automatically with confidence scoring.

**Universal Connectivity**
Connect to 15+ service types from a single application: PostgreSQL, MySQL, SQLite, MongoDB, Redis / Valkey, Elasticsearch, S3-compatible storage, RabbitMQ (AMQP), Kafka, NATS, SMTP, Memcached, and more.

**Smart Input**
Drag and drop `.env` files or directories onto the window. Paste a connection URI from the clipboard and have it parsed and configured instantly. Import encrypted `.devbox` bundles shared by teammates.

**Connection Interaction**
Query databases with a Monaco-powered SQL editor, browse Redis keys, explore MongoDB documents, list S3 buckets and objects, inspect Elasticsearch indices, and view message queue topics -- all with syntax highlighting, result tables, and query history.

**SSH Tunneling and Proxy**
Built-in SSH tunnel manager with multi-hop (bastion) support, automatic reconnection with exponential backoff, keepalive, and health monitoring. SOCKS proxy support for complex network topologies.

**Secure Credentials**
Passwords and secrets are stored in the OS-native keychain (macOS Keychain / Windows DPAPI), never in plain text. Optional master-password protection with Argon2id key derivation. AES-256-GCM encrypted export files for sharing configurations safely.

**Production Safety**
Visual environment badges (color-coded) distinguish production from staging and development. Confirmation prompts for destructive operations. Full audit logging of connection access and credential views.

**Import and Export**
Share project configurations across a team with encrypted `.devbox` export files. Selective export by project, environment, or individual connection. Credentials are encrypted with a user-chosen passphrase before leaving the machine.

## Screenshots

> **Note:** Screenshots will be added once the UI is implemented.

| View | Description |
|------|-------------|
| Project Sidebar | Three-column layout showing project list, environment tabs, and connection cards |
| Connection Form | Auto-populated form after scanning a `.env` file with detected services |
| SQL Editor | Monaco editor with query execution, results table, and query history panel |
| SSH Tunnel Manager | Active tunnel list with health indicators and reconnection status |
| Import/Export Dialog | Encrypted export wizard with project and environment selection |
| Settings | Theme, security, and default configuration options |

## Supported Services

| Category | Service | Protocol / Driver |
|----------|---------|-------------------|
| Relational DB | PostgreSQL | `tokio-postgres` with native TLS |
| Relational DB | MySQL / MariaDB | `mysql_async` |
| Relational DB | SQLite | `rusqlite` |
| Document DB | MongoDB | Official `mongodb` driver |
| Key-Value | Redis / Valkey | `redis` crate with cluster support |
| Key-Value | Memcached | Memcached protocol |
| Search | Elasticsearch | Official `elasticsearch` client |
| Object Storage | S3-compatible (AWS, MinIO, R2) | `aws-sdk-s3` |
| Message Queue | RabbitMQ | AMQP via `lapin` |
| Message Queue | Apache Kafka | `rdkafka` |
| Message Queue | NATS | `async-nats` |
| Mail | SMTP | `lettre` |
| Network | SSH Tunnel | `russh` (pure Rust) |

## Quick Start

### Prerequisites

| Requirement | Version | Notes |
|-------------|---------|-------|
| Node.js | 20+ | Frontend build tooling |
| Rust | 1.77+ | Backend compilation |
| Bun | Latest | Used as the JS package manager and test runner |

**macOS additional dependencies:**

```sh
xcode-select --install
```

**Windows additional dependencies:**

- Visual Studio Build Tools (C++ workload)
- WebView2 runtime (ships with Windows 11; install separately on Windows 10)

### Clone and Run

```sh
git clone https://github.com/devbox/devbox.git
cd devbox

# Install frontend dependencies
bun install

# Start in development mode (launches Tauri + Nuxt dev server)
bun run tauri:dev
```

### First Project Setup

1. Click **New Project** in the sidebar and give it a name.
2. Add environments (e.g., "Development", "Staging", "Production").
3. Add connections manually, paste a URI, or click **Scan Directory** to auto-detect services from your project folder.
4. Test connectivity with the **Test Connection** button, then save.

## Installation

> **Note:** Pre-built binaries will be available once the project reaches its first release.

| Platform | Architecture | Download |
|----------|-------------|----------|
| macOS | Apple Silicon (ARM64) | _Coming soon_ |
| macOS | Intel (x86_64) | _Coming soon_ |
| macOS | Universal | _Coming soon_ |
| Windows | x86_64 | _Coming soon_ |

## Development

### Project Structure

```
devbox/
├── docs/                   # Specifications and design documents
├── src-tauri/              # Rust backend (Tauri 2.x)
│   ├── src/
│   │   ├── commands/       # Tauri IPC command handlers
│   │   ├── services/       # Business logic layer
│   │   ├── drivers/        # Connection driver implementations
│   │   ├── parsers/        # Auto-detection file parsers
│   │   ├── db/             # SQLite repository and migrations
│   │   ├── security/       # Keychain, encryption, audit
│   │   ├── tunnel/         # SSH tunnel manager
│   │   └── models/         # Shared data types
│   └── Cargo.toml
├── app/                    # Frontend (Nuxt 4 + Vue 3 + TypeScript)
│   ├── components/         # Vue components
│   ├── composables/        # State management (singleton composables)
│   ├── pages/              # File-based routing
│   └── utils/              # Helpers and type definitions
├── package.json
└── README.md
```

### Available Scripts

```sh
# Development
bun run dev               # Start Nuxt dev server only
bun run tauri:dev         # Start full Tauri + Nuxt dev environment

# Build
bun run build             # Build Nuxt frontend
bun run tauri:build       # Build production desktop app
bun run tauri:build:mac-arm       # macOS ARM64
bun run tauri:build:mac-intel     # macOS Intel
bun run tauri:build:mac-universal # macOS Universal
bun run tauri:build:windows       # Windows x86_64

# Test
bun run test              # Run unit tests (Vitest)
bun run test:watch        # Run unit tests in watch mode
bun run test:coverage     # Run unit tests with coverage report
bun run test:e2e          # Run end-to-end tests (Playwright)
bun run test:e2e:ui       # Run e2e tests with interactive UI

# Code Quality
bun run lint              # ESLint + Prettier check
bun run lint:fix          # Auto-fix lint and formatting issues
bun run typecheck         # Nuxt TypeScript type checking
```

### Running Rust Tests

```sh
cd src-tauri
cargo test
cargo test -- --nocapture   # With stdout output
```

### Adding a New Connection Driver

1. Create a new file in `src-tauri/src/drivers/` (e.g., `clickhouse.rs`).
2. Implement the `ConnectionDriver` trait, which requires: `driver_type`, `display_name`, `default_port`, `uri_schemes`, `test_connection`, `connect`, `parse_uri`, `build_uri`, and `config_schema`.
3. Implement `ActiveConnection` on your connection handle with: `execute_query`, `list_databases`, `list_tables`, `describe_table`, `server_info`, `close`, and `is_alive`.
4. Register the driver in `src-tauri/src/drivers/registry.rs` inside `DriverRegistry::new()`.
5. Add URI scheme mappings and env-key patterns so the auto-detection pipeline recognizes the new service.
6. Add the corresponding Rust crate dependency to `src-tauri/Cargo.toml`.

## Architecture

DevBox is built with **Tauri 2.x** (Rust backend, system WebView frontend), which produces a small binary (~10 MB) with low memory usage compared to Electron-based alternatives.

```
Frontend (Nuxt 4 / Vue 3 / TypeScript)
       |
       | Tauri IPC (invoke / events)
       |
Backend (Rust)
  ├── Command Layer    -- Tauri command handlers
  ├── Service Layer    -- Business logic, orchestration
  └── Data Layer       -- SQLite, OS Keychain, Connection Drivers
```

The backend exposes a set of Tauri commands (`project::*`, `connection::*`, `query::*`, `scan::*`, etc.) that the frontend calls over IPC. All credential storage uses OS-native keychains. Connections to external services run through a driver registry that maps URI schemes and env-var patterns to typed driver implementations.

For the full architecture including data models, driver traits, security flows, SSH tunnel design, and auto-detection pipeline, see [docs/04-technical-architecture.md](docs/04-technical-architecture.md).

## Documentation

### Specifications

| Document | Description |
|----------|-------------|
| [Product Overview](docs/01-product-overview.md) | Vision, problem statement, target users, differentiators |
| [Functional Requirements](docs/02-functional-requirements.md) | Detailed feature requirements |
| [Non-Functional Requirements](docs/03-non-functional-requirements.md) | Performance, security, accessibility targets |
| [Technical Architecture](docs/04-technical-architecture.md) | Tech stack, system design, data model, driver architecture |
| [UI/UX Specification](docs/05-ui-ux-specification.md) | Layout, navigation, component design, theming |
| [Security Specification](docs/06-security-specification.md) | Credential storage, encryption, audit logging |
| [Environment Detection](docs/07-env-detection-specification.md) | Auto-detection pipeline, file parsers, pattern matching |
| [Import/Export Specification](docs/08-import-export-specification.md) | Encrypted export format, selective sharing |
| [Build and Distribution](docs/09-build-and-distribution.md) | CI/CD, signing, packaging, auto-update |
| [Glossary](docs/10-glossary.md) | Term definitions |

### Planning and Reviews

| Document | Description |
|----------|-------------|
| [Implementation Plan](docs/implementation-plan.md) | Development phases and milestones |
| [Architecture Review](docs/review-architecture.md) | Architecture review notes |
| [Frontend Review](docs/review-frontend.md) | Frontend code review |
| [Rust Backend Review](docs/review-rust-backend.md) | Backend code review |
| [QA Report](docs/qa-report.md) | Quality assurance findings |

## Contributing

Contributions are welcome. To get started:

1. Fork the repository and create a feature branch from `main`.
2. Follow the existing code style -- run `bun run lint:fix` before committing.
3. Write tests for new functionality (Vitest for frontend, `cargo test` for Rust).
4. Keep commits focused and write clear commit messages.
5. Open a pull request describing what the change does and why.

Please open an issue before starting work on large changes so the approach can be discussed first.

## Security

DevBox takes credential security seriously. Secrets are stored in the OS-native keychain and never written to disk in plain text. Export files are encrypted with AES-256-GCM using Argon2id-derived keys.

For the full security design, see [docs/06-security-specification.md](docs/06-security-specification.md).

**Responsible Disclosure:** If you discover a security vulnerability, please report it privately by opening a GitHub security advisory rather than filing a public issue.

## License

This project is licensed under the [MIT License](LICENSE).

## Acknowledgments

DevBox is built on the shoulders of excellent open-source projects:

- [Tauri](https://tauri.app/) -- Lightweight desktop application framework
- [Nuxt](https://nuxt.com/) / [Vue](https://vuejs.org/) -- Frontend framework
- [NuxtUI](https://ui.nuxt.com/) / [Tailwind CSS](https://tailwindcss.com/) -- UI components and styling
- [Monaco Editor](https://microsoft.github.io/monaco-editor/) -- Code and query editor
- [TanStack Table](https://tanstack.com/table/) -- High-performance data tables
- [russh](https://github.com/warp-tech/russh) -- Pure Rust SSH implementation
- [rusqlite](https://github.com/rusqlite/rusqlite) -- SQLite bindings for Rust
- [tokio](https://tokio.rs/) -- Async runtime for Rust
