# Glossary

| Term | Definition |
|------|-----------|
| **Active Connection** | A connection that has been established and is currently open (consuming a network socket). |
| **Argon2id** | A password-based key derivation function (KDF) that is resistant to both GPU and side-channel attacks. Used for deriving encryption keys from user passwords. |
| **AES-256-GCM** | Advanced Encryption Standard with 256-bit key in Galois/Counter Mode. Provides both confidentiality and integrity (authenticated encryption). |
| **Bastion Host** | An intermediary SSH server (also called "jump host") used to access servers in a private network. DevBox supports multi-hop SSH tunnels through bastion hosts. |
| **Connection** | A configured endpoint to a specific service (database, cache, storage, etc.) within an environment. Contains all parameters needed to establish a network connection. |
| **Connection Driver** | A Rust module that implements the `ConnectionDriver` trait, providing the ability to connect to and interact with a specific service type (e.g., PostgresDriver, RedisDriver). |
| **Connection URI / DSN** | A Uniform Resource Identifier that encodes connection parameters in a standard format (e.g., `postgres://user:pass@host:5432/db`). DSN = Data Source Name. |
| **Credential** | Any secret value required for authentication: passwords, API keys, tokens, SSH key passphrases. Stored exclusively in the OS keychain, never in plain text. |
| **Credential Reference** | A UUID stored in the SQLite database that maps to the actual credential in the OS keychain. This indirection ensures credentials are never stored in the database file. |
| **DEK** | Data Encryption Key. A randomly generated key used to encrypt data, itself encrypted by a master key. Used in the optional master password feature. |
| **DevBox Bundle** | The encrypted export file format (`.devbox`) that can contain complete project configurations including credentials, protected by a user-provided password. |
| **DPAPI** | Data Protection API. A Windows OS feature that encrypts data using the user's login credentials. Used by Windows Credential Manager. |
| **Driver Registry** | A central component that maps connection type identifiers and URI schemes to their corresponding connection driver implementations. |
| **Environment** | A deployment context within a project (e.g., `local`, `staging`, `production`). Each environment contains its own set of connections. |
| **Environment File (.env)** | A text file containing key-value pairs of environment variables, commonly used in software projects to configure application settings per environment. |
| **Health Check** | A periodic test that verifies whether a connection is still alive and responsive. Returns status and latency. |
| **IPC** | Inter-Process Communication. In Tauri, the mechanism by which the frontend (WebView) communicates with the backend (Rust) via command invocations and event emissions. |
| **KDF** | Key Derivation Function. An algorithm that derives a cryptographic key from a password. DevBox uses Argon2id as its KDF. |
| **Keychain** | OS-native secure credential storage. macOS Keychain Services or Windows Credential Manager. Provides hardware-backed encryption on supported devices. |
| **Local Port Forwarding** | An SSH tunnel technique where a local port is forwarded through an encrypted SSH connection to a remote host:port. This allows accessing remote services as if they were local. |
| **Master Password** | An optional application-level password that provides an additional layer of encryption for all stored credentials. |
| **mlock** | A Unix system call that locks memory pages in RAM, preventing them from being swapped to disk. Used for credential-containing memory. |
| **Project** | The top-level organizational unit in DevBox. Represents a software project and contains one or more environments. |
| **Query History** | A local record of previously executed queries per connection, including the query text, execution time, and result metadata. |
| **Saved Query** | A user-bookmarked query with a name and description, scoped to a project so it can be run against any environment's connections. |
| **Scanner** | The subsystem responsible for discovering configuration files in a project directory and detecting connection configurations from their contents. |
| **SOCKS Proxy** | A network proxy protocol that routes TCP connections through an intermediary server. DevBox supports SOCKS5 for connections that cannot use SSH tunnels. |
| **SSH Agent** | A program that holds SSH private keys in memory and handles authentication requests. DevBox can use the system SSH agent instead of managing keys directly. |
| **SSH Tunnel** | An encrypted network channel established over the SSH protocol, used to securely access remote services through firewalls and NATs. |
| **Tauri** | A framework for building desktop applications with a Rust backend and web-based frontend (HTML/CSS/JS). Produces small, fast, secure native applications. |
| **Tauri Command** | A Rust function decorated with `#[tauri::command]` that can be invoked from the frontend via the Tauri IPC bridge. |
| **Virtual Scrolling** | A UI rendering technique that only renders visible rows in a large list/table, maintaining performance regardless of total row count. |
| **WAL** | Write-Ahead Logging. An SQLite journaling mode that improves concurrency and crash resilience by writing changes to a separate log file before the main database. |
| **WebView** | The OS-native web rendering engine used by Tauri to display the frontend UI (WebKit on macOS, WebView2/Edge on Windows). |
| **Zeroize** | The practice of overwriting sensitive data in memory with zeros when it is no longer needed, preventing credential leakage through memory dumps. |
