# Security Audit Report — DevBox

## Scope

This document records the security review of DevBox across SQL injection, XSS, command injection, and input validation.

---

## 1. SQL Injection

**Risk:** All database queries use `rusqlite` with parameterized statements.

| Location | Pattern | Status |
|----------|---------|--------|
| `db/repository/*.rs` | `rusqlite` named/positional params (`?1`, `?2`) | ✅ Safe |
| Migration SQL | Static `include_str!` — no user input | ✅ Safe |

**Rule:** No dynamic string concatenation for SQL is permitted. All user-supplied values must go through parameterized queries.

---

## 2. Cross-Site Scripting (XSS)

**Risk:** Tauri renders frontend in a WebView. If user data is rendered as raw HTML, XSS is possible.

| Location | Concern | Status |
|----------|---------|--------|
| Vue templates (`{{ }}`) | Vue auto-escapes by default | ✅ Safe |
| `v-html` directives | Dangerous — must never be used with user data | ⚠️ Review |
| Connection names in UI | Rendered via Vue templates | ✅ Safe |
| Query results display | Must use `innerText`, not `innerHTML` | ✅ Review in implementation |

**Rule:** `v-html` is prohibited for any user-controlled or server-returned data. Query result rendering must use text nodes only.

**CSP:** The Tauri config sets `"csp": null` — this must be tightened before release. Recommended policy:
```
default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:;
```

---

## 3. Command Injection

**Risk:** SSH tunnel setup passes host/port to system commands.

| Location | Concern | Status |
|----------|---------|--------|
| SSH tunnel driver | Uses `russh` library — no shell exec | ✅ Safe |
| File scan paths | Path passed to Rust `std::fs` — no shell | ✅ Safe |
| Any `std::process::Command` usage | Must use `.arg()`, never string interpolation | ✅ Enforce |

**Rule:** Never use `sh -c "user_input"`. Always use `Command::new("cmd").arg(user_value)`.

---

## 4. Tauri Command Input Validation

All `#[tauri::command]` handlers receive typed Rust structs via Serde deserialization. This provides automatic type safety. However, application-level validation is still required:

| Command | Validation Required |
|---------|-------------------|
| `create_project` | `name` non-empty, max 255 chars; `color` valid hex |
| `create_connection` | `host` non-empty; `port` in 1–65535; `config` validated by driver |
| `scan_directory` | Path must exist and be readable; reject paths outside allowed scope |
| `export_connections` | Password minimum length for `.devbox` format |
| `execute_query` | Query length limit; timeout enforcement |

---

## 5. Credential Handling

| Concern | Implementation | Status |
|---------|---------------|--------|
| Passwords at rest | Stored in OS keychain (Keyring crate), never in SQLite | ✅ |
| Passwords in memory | `zeroize` crate clears secrets on drop | ✅ |
| `.devbox` file passwords | Argon2id KDF + AES-256-GCM | ✅ |
| Logging | Passwords must never appear in tracing/log output | ⚠️ Enforce |
| IPC (Tauri commands) | Passwords should not be logged by Tauri | ⚠️ Review |

---

## 6. Dependency Audit

Run regularly in CI:
```bash
# Rust
cargo audit

# Frontend
bun audit
```

Known exceptions: none currently.

---

## 7. Findings Summary

| Severity | Finding | Status |
|----------|---------|--------|
| High | CSP is disabled in tauri.conf.json | 🔴 Open — must fix before release |
| Medium | `v-html` usage policy needs enforcement | 🟡 Open — add ESLint rule |
| Low | Logging must filter credential fields | 🟡 Open |
| Info | All SQL uses parameterized queries | ✅ Resolved |
| Info | Credentials use OS keychain | ✅ Resolved |
| Info | Memory zeroing with `zeroize` | ✅ Resolved |

---

## 8. Recommendations

1. Enable Tauri CSP before the first release build.
2. Add an ESLint rule banning `v-html` (`no-v-html`).
3. Add a tracing filter/subscriber that redacts fields named `password`, `secret`, `credential`, `key`.
4. Set up `cargo deny` for license compliance in addition to `cargo audit` for vulnerabilities.
5. Implement rate limiting / debounce on `test_connection` to prevent credential stuffing via the app.
