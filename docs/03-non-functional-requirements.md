# Non-Functional Requirements

## NFR-1: Performance

### NFR-1.1: Application Startup
- The application SHALL launch and display the main window within **2 seconds** on supported hardware.
- Cold startup (first launch after install) SHALL complete within **5 seconds**.

### NFR-1.2: Connection Testing
- A "Test Connection" action SHALL return a result within **10 seconds** or report a timeout.
- The UI SHALL remain responsive during connection testing (non-blocking).

### NFR-1.3: Directory Scanning
- Scanning a project directory of up to **10,000 files** SHALL complete within **5 seconds**.
- The scan SHALL be performed in a background thread with progress indication.
- The UI SHALL remain fully responsive during scanning.

### NFR-1.4: Environment File Parsing
- Parsing a single `.env` file SHALL complete within **100 milliseconds**.
- Parsing a `docker-compose.yml` file SHALL complete within **200 milliseconds**.

### NFR-1.5: Query Execution
- The UI SHALL display query results incrementally as they arrive (streaming).
- Result sets up to **10,000 rows** SHALL render without UI lag.
- Large result sets SHALL use virtual scrolling.

### NFR-1.6: Memory Usage
- Idle memory usage SHALL not exceed **150 MB**.
- Active memory usage (with 5 open connections) SHALL not exceed **300 MB**.
- Memory usage SHALL not grow unbounded over time (no memory leaks).

### NFR-1.7: Binary Size
- The application installer SHALL not exceed **50 MB** (compressed).
- Tauri provides significantly smaller binaries compared to Electron (~10-30 MB vs ~150 MB).

---

## NFR-2: Security

### NFR-2.1: Credential Storage
- All credentials SHALL be stored using OS-native secure storage mechanisms.
- Credentials SHALL NEVER be written to disk in plain text, including log files and crash reports.
- Credentials SHALL NEVER be included in application telemetry or error reports.

### NFR-2.2: Encryption Standards
- Encrypted exports SHALL use **AES-256-GCM** for symmetric encryption.
- Key derivation SHALL use **Argon2id** with a minimum of 3 iterations, 64 MB memory, and 4 parallelism.
- The application SHALL use TLS 1.2 or higher for all network connections where applicable.

### NFR-2.3: Memory Security
- Credentials SHALL be zeroed from memory after use where technically feasible.
- The application SHALL NOT swap credential-containing memory to disk (using `mlock` on supported platforms).

### NFR-2.4: Transport Security
- All remote connections SHALL support SSL/TLS.
- The application SHALL warn users when connecting without encryption to remote hosts.
- SSH tunnels SHALL use a minimum of SSH protocol version 2.

### NFR-2.5: Input Validation
- All user inputs SHALL be validated and sanitized.
- SQL query execution SHALL use parameterized queries for any system operations.
- The application SHALL be resistant to SQL injection in its own internal database.

### NFR-2.6: Dependency Security
- All third-party dependencies SHALL be audited for known vulnerabilities before release.
- The CI/CD pipeline SHALL include automated dependency vulnerability scanning.
- Critical vulnerability patches SHALL be released within **48 hours** of disclosure.

---

## NFR-3: Reliability

### NFR-3.1: Connection Resilience
- SSH tunnels SHALL automatically reconnect on network interruption with exponential backoff.
- Database connections SHALL handle transient failures gracefully with user notification.
- The application SHALL not crash due to a failed connection attempt.

### NFR-3.2: Data Integrity
- The local SQLite database SHALL use WAL (Write-Ahead Logging) mode for crash resilience.
- All write operations SHALL be wrapped in transactions.
- The application SHALL create automatic backups of its configuration database daily.

### NFR-3.3: Error Handling
- All errors SHALL be caught and displayed to the user with actionable messages.
- Network errors SHALL include the host, port, and error details.
- The application SHALL NEVER display raw stack traces to the user.

### NFR-3.4: Crash Recovery
- The application SHALL restore its previous state (open projects, tabs, window positions) after a crash.
- The application SHALL detect and recover from a corrupted local database.

---

## NFR-4: Usability

### NFR-4.1: Onboarding
- A new user SHALL be able to create their first project and test a connection within **3 minutes** without reading documentation.
- The application SHALL provide contextual tooltips and hints for first-time users.

### NFR-4.2: Accessibility
- The application SHALL support keyboard navigation for all primary actions.
- The application SHALL support screen readers (ARIA attributes in the web UI layer).
- The application SHALL maintain a minimum contrast ratio of **4.5:1** for text (WCAG AA).
- The application SHALL be usable at system font sizes up to **200%**.

### NFR-4.3: Responsiveness
- The UI SHALL remain responsive during all background operations.
- Long-running operations SHALL display progress indicators.
- All blocking operations SHALL be cancellable.

### NFR-4.4: Consistency
- The application SHALL follow platform-native conventions:
  - macOS: left traffic lights, `Cmd` modifier, system menu bar.
  - Windows: title bar buttons on the right, `Ctrl` modifier, standard menu bar.

---

## NFR-5: Compatibility

### NFR-5.1: Operating System Support
| OS | Minimum Version | Architecture |
|----|----------------|-------------|
| macOS | 12.0 (Monterey) | ARM64 (Apple Silicon) |
| macOS | 12.0 (Monterey) | x86_64 (Intel) |
| Windows | 10 (build 1809) | x86_64 |

### NFR-5.2: Database Version Support
| Database | Minimum Supported Version |
|----------|--------------------------|
| PostgreSQL | 12+ |
| MySQL | 5.7+ |
| MariaDB | 10.3+ |
| MongoDB | 4.4+ |
| Redis | 6.0+ |
| Valkey | 7.0+ |
| SQLite | 3.35+ |
| Elasticsearch | 7.x+ |

### NFR-5.3: SSH Compatibility
- The application SHALL support OpenSSH-compatible servers.
- The application SHALL support key formats: RSA (2048+), Ed25519, ECDSA (P-256, P-384).
- The application SHALL support jump/bastion hosts (ProxyJump equivalent).

---

## NFR-6: Maintainability

### NFR-6.1: Code Quality
- The codebase SHALL maintain a minimum of **80% test coverage** for core business logic (connection management, parsing, encryption).
- The codebase SHALL pass all configured linting rules with zero warnings.
- Rust code SHALL compile with zero warnings using `#[deny(warnings)]`.

### NFR-6.2: Architecture
- The application SHALL follow a layered architecture:
  - **UI Layer**: React/Vue components.
  - **Command Layer**: Tauri commands (IPC bridge).
  - **Service Layer**: Business logic (Rust).
  - **Data Layer**: Storage, keychain, and network (Rust).
- Each layer SHALL only depend on the layer directly below it.

### NFR-6.3: Plugin Architecture
- The connection type system SHALL be designed as a trait/interface to allow adding new connection types without modifying existing code.
- Each connection type SHALL be implemented as an independent module.

### NFR-6.4: Logging
- The application SHALL log to a rotating log file (max 10 MB per file, max 5 files).
- Log levels: `error`, `warn`, `info`, `debug`, `trace`.
- Default log level: `info` (configurable).
- Logs SHALL NEVER contain credentials or sensitive data.

---

## NFR-7: Scalability

### NFR-7.1: Data Limits
- The application SHALL perform well with:
  - Up to **100 projects**.
  - Up to **10 environments per project**.
  - Up to **50 connections per environment**.
  - Up to **10 simultaneous active connections**.
  - Up to **100,000 rows** in query results (with virtual scrolling).

### NFR-7.2: Concurrent Operations
- The application SHALL support multiple simultaneous connection tests.
- The application SHALL support multiple active SSH tunnels.
- The application SHALL support multiple open query tabs.

---

## NFR-8: Installability & Updates

### NFR-8.1: Installation
- The application SHALL be distributed as:
  - **macOS**: `.dmg` (Universal binary for ARM64 + Intel).
  - **Windows**: `.msi` installer and portable `.exe`.
- Installation SHALL not require admin/root privileges for the portable version.
- The application SHALL not require any runtime dependencies (self-contained binary).

### NFR-8.2: Auto-Update
- The application SHALL check for updates on startup (configurable).
- The application SHALL support in-app auto-update.
- The application SHALL allow users to skip or defer updates.
- Update downloads SHALL be verified with a cryptographic signature.

### NFR-8.3: Uninstallation
- Uninstallation SHALL cleanly remove all application files.
- Uninstallation SHALL offer to remove or preserve user data (projects, credentials).
