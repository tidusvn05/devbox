# Security Policy

## Supported Versions

| Version | Supported          |
|---------|--------------------|
| 0.1.x   | Yes (current)      |

Security fixes are applied to the latest release. Older versions do not receive backported patches.

## Reporting Vulnerabilities

**Do NOT open a public GitHub issue for security vulnerabilities.**

To report a vulnerability, email **security@devbox.dev** with:

1. A description of the vulnerability.
2. Steps to reproduce the issue.
3. The potential impact.
4. Any suggested fix (optional).

You will receive an acknowledgment within 48 hours. We aim to provide a detailed response within 7 days, including an assessment and timeline for a fix.

If you do not receive a response within 48 hours, please follow up to ensure the report was received.

## Security Model

### Credential Storage

- All credentials (passwords, tokens, API keys) are stored in the **OS keychain** via the `keyring` crate.
  - macOS: Keychain Services (native)
  - Windows: Windows Credential Manager (native)
  - Linux: Secret Service API (GNOME Keyring / KWallet)
- Credentials are **never** stored in the SQLite database.
- Credentials are **never** written to log files.
- Credentials are **never** sent to the frontend; only the backend accesses the keychain.

### Encryption

- Exported archives containing credentials are encrypted with **AES-256-GCM**.
- Key derivation uses **Argon2id** with configurable parameters.
- Sensitive memory (passwords, encryption keys) is **zeroized** after use to prevent leakage via memory dumps.

### Database

- The local SQLite database stores project metadata, connection configurations (host, port, database name), and query history.
- All SQL queries use **parameterized statements** to prevent SQL injection.
- The database uses **WAL mode** with foreign keys enforced.

### Network Security

- SSH tunnels are supported for connections that require them, implemented via the `russh` crate.
- TLS is supported for all connection drivers that offer it (PostgreSQL, MySQL, MongoDB, Redis, Elasticsearch, S3, SMTP, etc.).
- No data is sent to external telemetry services.

### Application Security

- The frontend communicates with the backend exclusively through Tauri's IPC mechanism (`invoke()`).
- SSR is disabled; the app runs entirely locally as a desktop application.
- No remote code execution or plugin system that could introduce untrusted code.

## Known Security Properties

DevBox is designed to protect against:

- **Credential leakage** -- Passwords and tokens are stored in the OS keychain, not in plaintext files or databases.
- **SQL injection** -- All database queries use parameterized statements.
- **Memory scraping** -- Sensitive values are zeroized after use.
- **Export theft** -- Exported archives containing credentials are encrypted with a user-provided password using AES-256-GCM + Argon2id.
- **Log exposure** -- Credentials are never included in log output.
- **Unauthorized IPC** -- Tauri's security model restricts IPC to the bundled frontend.

## Scope

### In Scope

- Credential storage and handling in the Rust backend
- Encryption of exported data
- SQL injection in the local SQLite database
- Memory handling of sensitive data
- IPC security between frontend and backend
- SSH tunnel implementation security
- TLS certificate validation in connection drivers

### Out of Scope

- Security of the remote services DevBox connects to (e.g., a misconfigured PostgreSQL server)
- Physical access to the machine running DevBox
- OS-level keychain vulnerabilities
- Vulnerabilities in upstream dependencies (report these to the respective projects, though we appreciate a heads-up)
- Social engineering attacks against users

## Acknowledgments

We appreciate the security research community and will acknowledge reporters (with permission) in release notes when vulnerabilities are fixed.
