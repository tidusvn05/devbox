# Security Specification

## 1. Threat Model

### 1.1: Assets to Protect

| Asset | Sensitivity | Impact if Compromised |
|-------|-----------|----------------------|
| Database credentials | Critical | Unauthorized data access, data breach |
| SSH private keys | Critical | Unauthorized server access |
| API keys / tokens | Critical | Unauthorized cloud service access |
| Connection metadata (hosts, ports) | High | Network reconnaissance, targeted attacks |
| Query history | Medium | Data exposure via logged queries |
| Project structure | Low | Information disclosure |

### 1.2: Threat Actors

| Actor | Capability | Motivation |
|-------|-----------|------------|
| Local attacker (shared machine) | File system access | Credential theft |
| Malware on user's machine | Memory reading, file access | Credential harvesting |
| Network attacker (MITM) | Traffic interception | Data exfiltration |
| Stolen/lost device | Full disk access | Data breach |
| Malicious export recipient | Brute-force decryption | Credential theft |

### 1.3: Attack Surfaces

| Surface | Threats | Mitigations |
|---------|---------|-------------|
| Local file storage | Credential theft from SQLite | OS keychain for secrets; non-secret data only in SQLite |
| Memory | Credential extraction | Zero secrets after use; mlock sensitive pages |
| Network traffic | MITM, eavesdropping | TLS for all remote connections; SSH tunnel |
| Export files | Brute-force password | Argon2id KDF with high parameters |
| IPC (Tauri) | Malicious frontend injection | Command allowlist; input validation |
| Clipboard | Credential leakage | Auto-clear after 30 seconds |
| Log files | Credential leakage | Never log secrets; sanitize log output |

---

## 2. Credential Storage

### 2.1: Storage Architecture

```
                  ┌─────────────────────┐
                  │    Application      │
                  │                     │
                  │  ┌───────────────┐  │
                  │  │  In-Memory    │  │
                  │  │  Cache        │  │  Decrypted credentials
                  │  │  (mlock'd)   │  │  held only during active use
                  │  └───────┬───────┘  │
                  │          │          │
                  └──────────┼──────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
              ▼              ▼              ▼
    ┌──────────────┐ ┌────────────┐ ┌────────────────┐
    │   macOS      │ │  Windows   │ │   Fallback     │
    │   Keychain   │ │  DPAPI +   │ │   Encrypted    │
    │   Services   │ │  Credential│ │   File         │
    │              │ │  Manager   │ │   (AES-256)    │
    └──────────────┘ └────────────┘ └────────────────┘
```

### 2.2: macOS Keychain Integration

```rust
// Keychain item attributes
Service name:  "com.devbox.app"
Account:       "{connection_uuid}"
Label:         "DevBox - {project_name} - {connection_name}"
Access group:  "com.devbox.app"

// Keychain access control
Access:        "This application only"
               Requires user presence for first access after login
```

### 2.3: Windows Credential Manager

```rust
// Credential attributes
Target name:   "DevBox/{connection_uuid}"
Type:          Generic credential
Persistence:   Local machine

// Protected by DPAPI (Data Protection API)
// Encrypted with user's login credentials
// Accessible only to the current user session
```

### 2.4: Fallback Encrypted File

For environments where OS keychain is unavailable:

```
Location:  {app_data}/credentials.vault
Format:    AES-256-GCM encrypted
Key:       Derived from machine-specific entropy:
           - Machine ID
           - User SID / UID
           - Application install ID
           Combined via HKDF-SHA256
```

### 2.5: Credential Lifecycle

```
Create:
  1. User enters credential in UI
  2. Frontend sends to backend via IPC (in-process, no network)
  3. Backend stores in OS keychain with connection UUID as key
  4. Backend stores only the UUID reference in SQLite
  5. Frontend clears input field memory

Read:
  1. Backend receives request for connection config
  2. Backend reads non-secret config from SQLite
  3. Backend fetches secret by UUID from OS keychain
  4. Backend merges into complete config
  5. Credential held in memory only during connection attempt
  6. Memory zeroed after connection is established

Update:
  1. Old credential deleted from keychain
  2. New credential stored with same UUID

Delete:
  1. Credential deleted from keychain
  2. UUID reference removed from SQLite
```

---

## 3. Encryption Specification

### 3.1: Export Encryption

**Algorithm:** AES-256-GCM (Authenticated Encryption with Associated Data)

**Key Derivation:**
```
Algorithm:    Argon2id
Salt:         32 bytes (cryptographically random)
Iterations:   4 (time cost)
Memory:       128 MB (memory cost)
Parallelism:  4 threads
Output:       32 bytes (256-bit key)
```

**Encryption Process:**
```
1. Generate random salt (32 bytes)
2. Derive key from password + salt using Argon2id
3. Generate random nonce (12 bytes)
4. Serialize export data as JSON
5. Encrypt JSON with AES-256-GCM using derived key and nonce
6. Construct file:
   - Header: magic bytes + version + salt + argon2 params + nonce
   - Body: ciphertext + GCM auth tag
   - Footer: SHA-256 hash of header + body
```

**Decryption Process:**
```
1. Read and validate magic bytes and version
2. Verify SHA-256 checksum
3. Extract salt, argon2 params, nonce from header
4. Derive key from user password + salt
5. Decrypt ciphertext with AES-256-GCM
6. Verify GCM auth tag (integrity)
7. Parse JSON
```

### 3.2: Master Password (Optional)

When enabled, adds an additional encryption layer:

```
1. User sets master password
2. Derive master key via Argon2id (salt stored in app config)
3. Generate random DEK (Data Encryption Key)
4. Encrypt DEK with master key → stored in app config
5. All keychain operations use DEK as additional encryption:
   plaintext → AES-256-GCM(DEK) → stored in keychain
6. On app start: user enters master password → derive master key → decrypt DEK
7. DEK held in mlock'd memory for session duration
```

---

## 4. Network Security

### 4.1: TLS Requirements

| Scenario | Minimum TLS | Certificate Validation |
|----------|------------|----------------------|
| Database connections (remote) | TLS 1.2 | Enabled by default |
| Cloud API calls | TLS 1.2 | Always enforced |
| SSH connections | N/A (SSH protocol) | Host key verification |
| Local connections | Optional | Not required |

### 4.2: SSH Security

```
Supported algorithms (in preference order):

Key exchange:
  1. curve25519-sha256
  2. ecdh-sha2-nistp256
  3. diffie-hellman-group16-sha512
  4. diffie-hellman-group14-sha256

Host key:
  1. ssh-ed25519
  2. ecdsa-sha2-nistp256
  3. rsa-sha2-512
  4. rsa-sha2-256

Encryption:
  1. chacha20-poly1305@openssh.com
  2. aes256-gcm@openssh.com
  3. aes128-gcm@openssh.com
  4. aes256-ctr

MAC:
  1. hmac-sha2-256-etm@openssh.com
  2. hmac-sha2-512-etm@openssh.com
```

### 4.3: Host Key Verification

```
First connection to new SSH host:
  1. Display host key fingerprint to user
  2. User must explicitly accept ("Trust this host?")
  3. Store accepted fingerprint in local database

Subsequent connections:
  1. Compare server's host key with stored fingerprint
  2. If match → proceed
  3. If mismatch → BLOCK connection, show warning:
     "WARNING: Host key has changed! This could indicate a
      man-in-the-middle attack. Connection blocked."
  4. User can explicitly override (with "I understand the risk" confirmation)
```

### 4.4: Connection Security Warnings

The application SHALL display warnings for:

| Condition | Warning Level | Message |
|-----------|-------------|---------|
| Remote connection without SSL | Warning | "Connection to {host} is not encrypted. Enable SSL?" |
| Self-signed certificate | Info | "Server uses a self-signed certificate." |
| Certificate verification disabled | Warning | "Certificate verification is disabled. Connection may be insecure." |
| Expired certificate | Error | "Server certificate has expired." |
| SSH host key changed | Critical | "Host key mismatch — possible MITM attack." |
| Weak SSH key (RSA < 2048 bits) | Warning | "SSH key uses weak encryption. Consider upgrading." |

---

## 5. Application Security

### 5.1: Tauri IPC Security

```rust
// Tauri command allowlist — only these commands are callable from frontend
#[tauri::command]
async fn get_connection(id: String) -> Result<ConnectionConfig, Error> {
    // Validate UUID format
    // Fetch from service layer
    // Redact credentials in response (send reference, not value)
}

// Frontend NEVER receives raw credentials
// Credentials are resolved server-side when establishing connections
```

### 5.2: Input Validation

All inputs SHALL be validated at the Rust command layer:

| Input | Validation |
|-------|-----------|
| Project/environment names | Max 255 chars, no control characters |
| Connection URIs | Valid URL format, allowed schemes only |
| File paths | Must be within allowed directories, no traversal |
| SQL queries | No validation (user's responsibility), but audit logged |
| Export passwords | Minimum 8 characters |
| Port numbers | 1-65535 |
| Hostnames | Valid hostname/IP format |

### 5.3: Logging Security

```rust
// NEVER log these fields:
const REDACTED_FIELDS: &[&str] = &[
    "password", "secret", "token", "key", "credential",
    "passphrase", "auth", "bearer", "api_key", "secret_key",
    "access_key", "private_key",
];

// Log sanitization function applied to all log entries
fn sanitize_log(entry: &str) -> String {
    // Replace any value after redacted field names with "***"
}
```

### 5.4: Memory Security

```rust
// Use zeroize crate for sensitive data
use zeroize::Zeroize;

struct SensitiveString(String);

impl Drop for SensitiveString {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

// Use mlock to prevent swapping
use libc::mlock;

fn lock_memory(ptr: *const u8, len: usize) {
    unsafe { mlock(ptr as *const _, len); }
}
```

---

## 6. Audit Logging

### 6.1: Logged Events

| Event | Data Recorded |
|-------|--------------|
| `connection.test` | connection_id, result (success/fail), timestamp |
| `connection.open` | connection_id, timestamp |
| `connection.close` | connection_id, duration, timestamp |
| `credential.view` | connection_id, timestamp |
| `credential.copy` | connection_id, timestamp |
| `query.execute` | connection_id, query_hash (NOT query text), timestamp |
| `export.create` | format, project_ids, include_credentials, timestamp |
| `import.apply` | source_format, project_count, timestamp |
| `settings.change` | setting_key, timestamp |
| `app.lock` | timestamp |
| `app.unlock` | method (password/biometric), timestamp |

### 6.2: Audit Log Storage

```sql
-- Stored in local SQLite, separate from main database
-- Auto-rotate: keep last 90 days, max 100,000 entries
-- NEVER exported, NEVER synced
-- Can be cleared by user (with confirmation)
```

### 6.3: Audit Log NOT Recorded

- Actual credential values
- Full query text (only hash for correlation)
- File contents from .env parsing
- Export file passwords
