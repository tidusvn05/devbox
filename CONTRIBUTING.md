# Contributing to DevBox

Thank you for your interest in contributing to DevBox. This document explains how to get started, the standards we follow, and the process for submitting changes.

## Getting Started

1. Read the [Product Overview](docs/01-product-overview.md) to understand what DevBox does.
2. Read [CLAUDE.md](CLAUDE.md) for the technical overview and architecture patterns.
3. Browse the [docs/](docs/) folder for detailed specifications.

## Development Setup

### Prerequisites

- **Rust** 1.77.2 or later (install via [rustup](https://rustup.rs/))
- **Bun** (install via [bun.sh](https://bun.sh/))
- **System dependencies** for Tauri 2.x -- see [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
- **librdkafka** and **cmake** (required by the `rdkafka` crate)

### Setup

```bash
# Clone the repository
git clone <repo-url>
cd devbox

# Install frontend dependencies
bun install

# Verify Rust compilation
cd src-tauri && cargo check && cd ..

# Run in development mode
bun tauri:dev
```

## Code Style

### Rust

- Format with `cargo fmt` before committing.
- Run `cargo clippy -- -D warnings` and fix all warnings.
- Use `thiserror` for error types, not ad-hoc strings.
- Use `tracing` macros for logging (`info!`, `warn!`, `error!`).
- Never log credentials or secrets.
- All SQL must use parameterized queries.

### Frontend (TypeScript / Vue)

- Run `bun lint` before committing. Fix issues with `bun lint:fix`.
- Follow the existing composable singleton pattern for state management.
- All Tauri IPC calls go through `app/composables/useTauri.ts`.
- TypeScript types in `app/types/` must stay in sync with Rust models in `src-tauri/src/models/`.
- Use NuxtUI 4 components; avoid custom HTML elements when a NuxtUI component exists.

## Commit Messages

We follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <short description>

[optional body]

[optional footer]
```

**Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `perf`, `ci`

**Scopes:** `backend`, `frontend`, `drivers`, `security`, `db`, `ui`, `tunnel`, `scanner`, `import-export`, `settings`

Examples:
```
feat(drivers): add ClickHouse connection driver
fix(backend): prevent credential leak in error messages
docs: update security specification
test(frontend): add unit tests for useConnection composable
```

## Pull Request Process

### Branch Naming

```
feat/short-description
fix/issue-number-short-description
docs/what-changed
refactor/what-changed
```

### Submitting a PR

1. Create a feature branch from `main`.
2. Make your changes, following the code style guidelines above.
3. Write or update tests as needed (see Testing Requirements below).
4. Run the full check locally:
   ```bash
   cd src-tauri && cargo fmt --check && cargo clippy -- -D warnings && cargo test && cd ..
   bun lint
   bun test
   bun typecheck
   ```
5. Push your branch and open a pull request.
6. Fill in the PR template with a description, test plan, and any relevant screenshots.

### Review Checklist

Reviewers will check:

- [ ] Code follows project conventions (see CLAUDE.md)
- [ ] No credentials or secrets exposed in logs, errors, or frontend
- [ ] SQL uses parameterized queries (no string interpolation)
- [ ] TypeScript types match Rust models
- [ ] New Tauri commands are registered in `lib.rs`
- [ ] Tests pass and cover the changes
- [ ] No unnecessary dependencies added

## Adding a New Connection Driver

DevBox supports adding new connection drivers. The process involves:

1. Implementing the `ConnectionDriver` trait in a new file under `src-tauri/src/drivers/`.
2. Optionally implementing the `ActiveConnection` trait for query execution.
3. Registering the driver in `src-tauri/src/drivers/registry.rs`.
4. Adding the connection type to the frontend types in `app/types/connection.ts`.
5. Adding a parser if auto-detection is needed (in `src-tauri/src/parsers/`).

See the existing drivers (e.g., `postgres.rs`, `redis.rs`) as reference implementations.

## Testing Requirements

### Rust

- Unit tests for all new driver implementations (at minimum: `test_connection`, `parse_uri`, `build_uri`).
- Unit tests for new repository functions.
- Unit tests for parsers and security modules.
- Use `Database::in_memory()` for database tests.
- Run with: `cargo test` (from `src-tauri/`).

### Frontend

- Unit tests for composables (state logic and Tauri IPC calls).
- Component tests for complex UI interactions.
- Run with: `bun test`.
- Coverage report: `bun test:coverage`.

### E2E

- Playwright tests for critical user flows.
- Run with: `bun test:e2e`.

## Security

If you discover a security vulnerability, **do NOT open a public issue**. See [SECURITY.md](SECURITY.md) for reporting instructions.

Key security rules for contributors:
- Credentials go in the OS keychain (`keyring` crate), never in SQLite.
- Sensitive memory must be zeroized after use (`zeroize` crate).
- Never log passwords, tokens, or connection strings containing credentials.
- All SQL must use parameterized queries.
- Validate and sanitize all user input on the Rust side.

## Code of Conduct

### Our Pledge

We are committed to providing a welcoming and inclusive environment for everyone. We pledge to make participation in this project a harassment-free experience regardless of age, body size, disability, ethnicity, gender identity and expression, level of experience, nationality, personal appearance, race, religion, or sexual identity and orientation.

### Our Standards

**Expected behavior:**
- Using welcoming and inclusive language
- Being respectful of differing viewpoints and experiences
- Gracefully accepting constructive criticism
- Focusing on what is best for the project and community

**Unacceptable behavior:**
- Harassment, trolling, or derogatory comments
- Publishing others' private information without consent
- Any conduct that would be considered inappropriate in a professional setting

### Enforcement

Instances of unacceptable behavior may be reported to the project maintainers. All complaints will be reviewed and investigated, and will result in a response deemed necessary and appropriate to the circumstances.

## Questions?

If you have questions about contributing, open a discussion or reach out to the maintainers. We are happy to help you get started.
