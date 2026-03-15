# Rust Backend Code Review

**Date:** 2026-03-15
**Scope:** `/home/dev/devbox/src-tauri/src/` and `/home/dev/devbox/src-tauri/tests/`
**Compilation:** `cargo check` passes with 0 errors. `cargo clippy` produces 24 warnings (no errors).

---

## Executive Summary

The Rust backend is well-structured with a clean architecture: Tauri commands → services → drivers/repositories. The 12 connection drivers are consistently implemented via the `ConnectionDriver` trait, and the test suite provides good coverage of core functionality. However, there are **critical security gaps** — most notably an SSH host-key verification bypass and multiple `todo!()` command handlers that will panic at runtime. Credential handling does not use the `SensitiveString` type that was purpose-built for it, and several drivers have SQL/command injection vectors through unsanitized identifiers.

### Summary Statistics

| Severity | Count |
|----------|-------|
| CRITICAL | 6 |
| IMPORTANT | 18 |
| NICE-TO-HAVE | 12 |
| **Total** | **36** |

---

## CRITICAL Findings

### C1. SSH Host Key Verification Accepts All Keys
- **File:** `src/tunnel/manager.rs:31`
- **Description:** The `check_server_key` implementation unconditionally returns `Ok(true)`, accepting any server key without verification. This defeats SSH's man-in-the-middle protection entirely. The security spec (section 4.3) explicitly requires TOFU (Trust On First Use) with known_hosts persistence.
- **Suggested fix:** Implement a known_hosts file store (e.g. `~/.devbox/known_hosts`). On first connection, prompt the user to accept the key fingerprint via a Tauri event/dialog. On subsequent connections, compare against the stored key and reject mismatches.

### C2. `scan_directory`, `scan_file`, `scan_clipboard` Commands Are `todo!()`
- **File:** `src/commands/scan.rs` (all 3 functions)
- **Description:** All three scan command handlers contain `todo!()` which will panic at runtime when invoked from the frontend. The `ScannerService` implementation is complete and tested — these commands just need to call it.
- **Suggested fix:** Wire each command to `ScannerService` methods: `scan_directory` → `scanner.scan_directory(path)`, `scan_file` → `scanner.scan_file(path)`, `scan_clipboard` → `scanner.parse_uri(content)`.

### C3. `export_connections`, `import_connections`, `export_project`, `import_project` Commands Are `todo!()`
- **File:** `src/commands/import_export.rs` (all 4 functions)
- **Description:** All four import/export command handlers contain `todo!()` and will panic at runtime. The `ImportExportService` has partial implementations but the command layer is completely missing.
- **Suggested fix:** Wire each command to the corresponding `ImportExportService` method. Note that `ImportExportService::build_payload` (line 446) is also a stub returning empty data — that must be completed too.

### C4. Postgres Driver Password Not Escaped in Connection String
- **File:** `src/drivers/postgres.rs:42`
- **Description:** The password is interpolated directly into the libpq connection string via `format!(" password={}", pw)`. Passwords containing spaces, quotes, or backslashes will either break the connection string or be silently truncated, and a malicious password value could inject additional connection parameters (e.g., `sslmode=disable`).
- **Suggested fix:** Use single-quote escaping per libpq conventions: `format!(" password='{}'", pw.replace('\\', "\\\\").replace('\'', "\\'"))`. Alternatively, switch to the `tokio_postgres::Config` builder API which handles escaping internally.

### C5. ConnectionType Parsing via Format String Injection
- **File:** `src/commands/connection.rs` (create_connection handler)
- **Description:** The `connection_type` string from the frontend is parsed via `serde_json::from_str(&format!("\"{}\"", connection_type))`. A value containing `\"` will break out of the JSON string and could cause unexpected deserialization behavior.
- **Suggested fix:** Use a direct match statement or `ConnectionType::from_str()` implementation instead of JSON round-tripping.

### C6. `ImportExportService::build_payload` Returns Empty Data
- **File:** `src/services/import_export_service.rs:446`
- **Description:** The `build_payload` method that should gather all projects/environments/connections for export returns a hardcoded empty `ExportPayload`. Any export operation will produce an empty file.
- **Suggested fix:** Implement the method to query `ProjectRepository`, `EnvironmentRepository`, and `ConnectionRepository` to build the full payload.

---

## IMPORTANT Findings

### I1. `Uuid::parse_str().unwrap()` in Row Mappers
- **File:** `src/db/repository.rs` (multiple locations in row mapping closures)
- **Description:** Every row mapper calls `Uuid::parse_str(row.get::<_, String>("id")?).unwrap()`. If the database contains a corrupt UUID string, this will panic and crash the application.
- **Suggested fix:** Replace `.unwrap()` with `.map_err(|e| rusqlite::Error::FromSqlConversionFailure(...))?` to propagate the error gracefully.

### I2. Mutex Lock Panics on Poisoning
- **File:** `src/db/repository.rs` (every method)
- **Description:** Every database access uses `.lock().expect("Failed to lock db")`. If any thread panics while holding the lock, the mutex becomes poisoned and ALL subsequent database operations will panic.
- **Suggested fix:** Use `.lock().map_err(|e| format!("Database lock poisoned: {}", e))?` to return an error instead of panicking. Consider using `parking_lot::Mutex` which doesn't have poisoning.

### I3. MySQL/SQLite SQL Injection via Unsanitized Identifiers
- **File:** `src/drivers/mysql.rs` (list_tables, describe_table), `src/drivers/sqlite.rs` (describe_table PRAGMA)
- **Description:** Database and table names are interpolated directly into SQL strings with only backtick or double-quote wrapping. A table name containing a closing backtick/quote can escape the identifier and inject SQL. Example: table name `` foo`; DROP TABLE bar; -- `` would break out.
- **Suggested fix:** Validate identifiers against `^[a-zA-Z_][a-zA-Z0-9_]*$` before interpolation, or use the driver's built-in quoting/escaping functions.

### I4. Redis `KEYS *` Command in `list_tables`
- **File:** `src/drivers/redis.rs:226-228`
- **Description:** The `list_tables` implementation uses `KEYS *` which blocks the Redis server and scans all keys. On production Redis instances with millions of keys this can cause seconds-long blocking and potential timeouts for other clients.
- **Suggested fix:** Use `SCAN` with a cursor-based iteration and reasonable count hint, or at minimum document the risk and add a key count limit.

### I5. Elasticsearch URI Scheme Conflict
- **File:** `src/drivers/elasticsearch.rs` (uri_schemes method)
- **Description:** `uri_schemes()` returns `["http", "https"]` which would match ANY HTTP/HTTPS URL during auto-detection, not just Elasticsearch instances. This means `detect_from_uri("https://google.com")` would incorrectly match the Elasticsearch driver.
- **Suggested fix:** Use a more specific scheme or rely solely on `detect_from_env_key` pattern matching for Elasticsearch. The registry should skip Elasticsearch in URI-based detection unless the URL path or port indicates ES.

### I6. S3 `parse_uri` Returns `Some("")` for Empty Username
- **File:** `src/drivers/s3.rs:165`
- **Description:** `url.username().to_string().into()` converts an empty username string to `Some("")` rather than `None`, causing downstream code to treat it as a present-but-empty credential.
- **Suggested fix:** Use `.filter(|s| !s.is_empty())` after converting: `let username = url.username(); let username = if username.is_empty() { None } else { Some(username.to_string()) };`

### I7. `SensitiveString` Defined But Never Used
- **File:** `src/security/mod.rs` (definition), `src/models/connection.rs` (not used)
- **Description:** A `SensitiveString` type with `Zeroize` on drop and redacted `Debug` is defined but never used for actual credential handling. `ConnectionConfig.password` is `Option<String>`, connection structs store passwords as plain `String`, and credentials flow through the system without memory protection.
- **Suggested fix:** Replace `password: Option<String>` with `password: Option<SensitiveString>` in `ConnectionConfig` and all credential-carrying structs. This requires updating serialization (custom Serialize/Deserialize) and all code that reads passwords.

### I8. Audit Service Not Integrated
- **File:** `src/security/audit.rs`, `src/commands/*.rs`
- **Description:** `AuditService` exists and wraps the audit_log repository, but no command handler calls it. Connection creation, deletion, query execution, and credential access are all unaudited despite the security spec requiring audit logging.
- **Suggested fix:** Add `AuditService` to Tauri managed state and call `log_event()` in command handlers for security-relevant operations (connection CRUD, query execution, credential access, import/export).

### I9. Audit Service Silently Swallows Errors
- **File:** `src/security/audit.rs`
- **Description:** When audit logging fails, the error is only logged via `tracing::error!` but the operation proceeds. For security-critical audit requirements, silent failure means audit gaps go unnoticed.
- **Suggested fix:** At minimum, emit a Tauri event so the frontend can display a warning. For strict compliance, consider failing the operation if auditing fails.

### I10. No `update_connection` Repository Method
- **File:** `src/db/repository.rs`
- **Description:** `ConnectionRepository` has `create`, `get`, `list_for_environment`, and `delete` but no `update` method. Users cannot modify connection settings after creation without deleting and recreating.
- **Suggested fix:** Add an `update` method similar to `ProjectRepository::update`, accepting an `UpdateConnection` struct with optional fields.

### I11. `update_project` Issues Separate UPDATE Per Field
- **File:** `src/db/repository.rs` (update_project method)
- **Description:** Each optional field in `UpdateProject` triggers a separate SQL UPDATE statement and separate mutex lock acquisition. This is both inefficient (up to 6 round-trips) and non-atomic (partial updates if one fails).
- **Suggested fix:** Build a single UPDATE statement dynamically with all changed fields, or use COALESCE pattern: `UPDATE projects SET name = COALESCE(?, name), ...`.

### I12. Connection Pool TOCTOU Race
- **File:** `src/services/connection_pool.rs`
- **Description:** `get_or_connect` checks `is_alive()` then calls `connect()` in separate lock scopes. Between releasing the read lock and acquiring the write lock, another task could establish a duplicate connection. Not a security issue but wastes resources.
- **Suggested fix:** Use a single write lock scope that checks existence and creates atomically, or use `entry` API.

### I13. Tunnel Health Monitor Doesn't Send Keepalives
- **File:** `src/tunnel/health.rs`
- **Description:** The health monitor logs keepalive events and implements backoff logic, but doesn't actually send SSH keepalive packets to detect broken tunnels. Tunnels can silently die without detection.
- **Suggested fix:** Send actual SSH `channel_request("keepalive@openssh.com")` or TCP-level keepalives on the forwarded connection.

### I14. Memcached Fixed Read Buffer
- **File:** `src/drivers/memcached.rs`
- **Description:** Uses a fixed 4096-byte buffer for reading responses. Large values (memcached supports up to 1MB by default) will be silently truncated.
- **Suggested fix:** Read in a loop until `END\r\n` or `ERROR\r\n` is encountered, growing a `Vec<u8>` buffer as needed.

### I15. Import Service Doesn't Persist Imported Data
- **File:** `src/services/import_export_service.rs` (import methods)
- **Description:** Several import format handlers (JSON, env-to-project) parse the data but don't actually call repository methods to persist projects/environments/connections to the database.
- **Suggested fix:** Wire import methods to call `ProjectRepository::create`, `EnvironmentRepository::create`, and `ConnectionRepository::create` for each imported entity.

### I16. Keychain Missing Label Attribute
- **File:** `src/security/keychain.rs`
- **Description:** Security spec section 2.2 requires a human-readable label attribute on keychain entries. The current implementation stores only the credential value without any label metadata.
- **Suggested fix:** Where the platform supports it (macOS Keychain), set the `kSecAttrLabel` attribute. For cross-platform compatibility, this could be a comment/description field on the entry.

### I17. No Input Validation on Command Parameters
- **File:** `src/commands/connection.rs`, `src/commands/project.rs`, `src/commands/query.rs`
- **Description:** Frontend-facing command handlers accept strings directly without validation. Project names, connection names, host strings, and query text are passed through without length limits, character validation, or sanitization.
- **Suggested fix:** Add validation at the command layer: reasonable length limits (e.g., names < 255 chars), valid hostname patterns for hosts, and non-empty required fields.

### I18. SMTP Credentials Stored in Plain Struct Fields
- **File:** `src/drivers/smtp.rs` (SmtpConnection struct)
- **Description:** The `SmtpConnection` struct stores username and password as plain `String` fields that persist in memory for the connection lifetime without zeroization.
- **Suggested fix:** Use `SensitiveString` for credential fields and ensure they are zeroized when the connection is dropped.

---

## NICE-TO-HAVE Findings

### N1. Clippy Warnings (24 total)
- **Description:** `cargo clippy` reports 24 warnings across the codebase. None are correctness issues, but they indicate non-idiomatic code.
- **Categories:** `redundant_closure` (use function pointer directly), `unnecessary_lazy_evaluations` (use `unwrap_or` instead of `unwrap_or_else`), `too_many_arguments`, `explicit_auto_deref`, `double_ended_iterator_last` (use `.last()` instead of `.next_back()`), `unnecessary_map_or`, `manual_pattern_char_comparison`, `useless_vec`.
- **Suggested fix:** Run `cargo clippy --fix` for auto-fixable warnings, manually address the rest.

### N2. `scan_directory` Reads Files Synchronously
- **File:** `src/services/scanner_service.rs:267`
- **Description:** `parse_file` uses `std::fs::read_to_string` synchronously despite being called from an async context. For large directories this blocks the tokio runtime thread.
- **Suggested fix:** Use `tokio::fs::read_to_string` or `spawn_blocking` for file I/O.

### N3. Monorepo Discovery Hardcoded to 3 Directory Names
- **File:** `src/services/scanner_service.rs:85`
- **Description:** Only `packages`, `apps`, `services` are checked for monorepo patterns. Common alternatives like `libs`, `modules`, `crates`, `workspaces` are missed.
- **Suggested fix:** Expand the list or make it configurable.

### N4. `DetectedConnectionInfo.confidence` Loses Precision
- **File:** `src/services/scanner_service.rs:464`
- **Description:** `conn.confidence as f32 / 100.0` converts an integer (0-100) to f32 (0.0-1.0). The integer type is `i32` but confidence should never be negative. Using `u8` would be more appropriate.
- **Suggested fix:** Change confidence field to `u8` in `DetectedConnection` and ensure calculation never exceeds 100.

### N5. No Connection Timeout Configuration
- **File:** `src/drivers/*.rs` (all drivers)
- **Description:** Most drivers use hardcoded or library-default timeouts for connection attempts. Users cannot configure connect/read/write timeouts.
- **Suggested fix:** Add `connect_timeout_ms` and `query_timeout_ms` to `ConnectionConfig` and pass through to driver connect methods.

### N6. `group_variables` Clones Unnecessarily
- **File:** `src/services/scanner_service.rs:343-347`
- **Description:** The merge loop uses `merged.host.clone().or(conn.host.clone())` repeatedly. Since `merged` owns the values and `conn` is borrowed from a `Vec`, this creates unnecessary allocations.
- **Suggested fix:** Use `Option::or_else` with move semantics, or restructure to take ownership of group members.

### N7. Missing `#[must_use]` on Builder Methods
- **File:** `src/services/scanner_service.rs:62` (`with_max_depth`)
- **Description:** The builder method `with_max_depth` returns `Self` but isn't marked `#[must_use]`, so accidentally discarding the return value compiles silently.
- **Suggested fix:** Add `#[must_use]` attribute.

### N8. No Rate Limiting on Query Execution
- **File:** `src/commands/query.rs`
- **Description:** The `execute_query` command has no rate limiting or concurrent query limits. A misbehaving frontend could flood the backend with queries.
- **Suggested fix:** Add a semaphore or token bucket to limit concurrent query execution per connection.

### N9. Database WAL Checkpoint Not Configured
- **File:** `src/db/mod.rs`
- **Description:** WAL mode is enabled but no checkpoint strategy is configured. The WAL file can grow unboundedly on busy workloads.
- **Suggested fix:** Set `PRAGMA wal_autocheckpoint` to a reasonable page count, or run periodic checkpoints.

### N10. Test Coverage Gaps for Error Paths
- **File:** `tests/*.rs`
- **Description:** Tests focus on happy paths. Missing coverage for: corrupted database files, concurrent access, malformed config files (e.g., invalid YAML/TOML), extremely large files, and Unicode edge cases in connection parameters.
- **Suggested fix:** Add targeted error-path tests for the most critical scenarios (corrupt DB, malformed configs).

### N11. No Integration Tests for Command Handlers
- **File:** `tests/` directory
- **Description:** No tests exercise the Tauri command handlers (`src/commands/*.rs`) end-to-end. The test suite tests services and drivers independently but not the command → service → repository flow.
- **Suggested fix:** Add integration tests that invoke command handler functions directly with mock Tauri state.

### N12. `query_history` Table Stores Raw Query Text
- **File:** `src/db/migrations/001_initial.sql`, `src/commands/query.rs`
- **Description:** Query text is stored verbatim in the `query_history` table including any literal credentials that might appear in queries (e.g., `CREATE USER ... PASSWORD 'secret'`). The security spec recommends sanitizing or redacting sensitive values in stored queries.
- **Suggested fix:** Implement a query sanitizer that redacts string literals in DDL statements before storing to history.

---

## Test Suite Assessment

| Test File | Tests | Coverage Quality |
|-----------|-------|-----------------|
| `encryption_tests.rs` | 11 | Excellent — covers round-trip, wrong password, tampered data, edge cases |
| `parser_tests.rs` | ~15 | Good — covers all parser types, cloud detection, confidence |
| `scanner_tests.rs` | 6 scanner + 10 repository | Good — covers discovery, exclusions, gitignore, dedup, CRUD |
| `driver_integration_tests.rs` | 20+ | Good — static tests always run, live tests gated by env vars |
| `keychain_tests.rs` | 6 | Good — proper availability detection for CI, cleanup after tests |

**Overall test quality is solid.** The main gaps are: no tests for command handlers, no tests for import/export service, no tests for tunnel/SSH functionality, and limited error-path coverage.

---

## Architecture Notes

- **Strengths:** Clean trait-based driver abstraction, good separation of concerns (commands → services → repositories), proper async throughout, parameterized SQL queries in repository layer, AES-256-GCM encryption implementation matches spec.
- **Weaknesses:** `todo!()` stubs in shipped command handlers, security primitives defined but not integrated (SensitiveString, AuditService), SSH security completely bypassed, connection pool has race conditions.
