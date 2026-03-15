# Architecture, Configuration & Cross-Cutting Review

## Executive Summary

The DevBox project demonstrates strong architectural alignment with the technical specification. The directory structure, layered architecture (Command → Service → Data), driver registry pattern, and SQLite schema all match the spec closely. However, several **critical** issues need attention: missing Tauri capabilities/permissions, no `.gitignore`, a Playwright/Tauri dev-port mismatch, missing `tauri-plugin-log` configuration, security CSP disabled, and a CI `bun audit` command that doesn't exist. There are also important gaps around missing Elasticsearch/MinIO/Kafka test services in CI, and the architecture diagram in the spec showing React/Zustand instead of Nuxt/Vue/Composables.

---

## Findings

### CRITICAL

#### C1. Missing Tauri Capabilities Directory
- **File:** `src-tauri/capabilities/` (does not exist)
- **Description:** Tauri 2.x requires a capabilities file to grant permissions to the frontend for invoking commands, accessing plugins, etc. No `src-tauri/capabilities/` directory or `default.json` exists. The app will fail to invoke any Tauri command at runtime.
- **Fix:** Create `src-tauri/capabilities/default.json` granting permissions for all registered commands (e.g., `"core:default"`, `"store:default"`, `"log:default"`, and all custom `allow-*` command permissions). Example:
```json
{
  "identifier": "default",
  "description": "Default capabilities for DevBox",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "store:default",
    "log:default",
    "core:window:default"
  ]
}
```

#### C2. CSP (Content Security Policy) is Null
- **File:** `src-tauri/tauri.conf.json:26`
- **Description:** `"csp": null` disables the Content Security Policy entirely. Per the security spec (section 5.1), the Tauri IPC surface should be secured. A disabled CSP allows arbitrary script execution in the WebView.
- **Fix:** Set a restrictive CSP, e.g.:
```json
"csp": "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'"
```

#### C3. No Root `.gitignore`
- **File:** `.gitignore` (missing)
- **Description:** The project has no `.gitignore`. This means `node_modules/`, `target/`, `.nuxt/`, `.output/`, build artifacts, and potentially `.env` files will be committed.
- **Fix:** Create a `.gitignore` with standard entries:
```
node_modules/
.nuxt/
.output/
dist/
src-tauri/target/
*.log
.env
.env.*
!.env.example
```

#### C4. Playwright baseURL Port Mismatch
- **File:** `playwright.config.ts:21,32`
- **Description:** Playwright `baseURL` is `http://localhost:1420` and `webServer.url` is `http://localhost:1420`, but the Nuxt dev server runs on port `3000` (per `nuxt.config.ts` and `tauri.conf.json` devUrl). Tauri 2.x's default dev port is 1420 only if explicitly configured. The current `tauri.conf.json` specifies `devUrl: "http://localhost:3000"`, so E2E tests will time out waiting on port 1420.
- **Fix:** Change Playwright config to use `http://localhost:3000`, or update `tauri.conf.json` to use port 1420, ensuring consistency.

#### C5. CI `bun audit` Command Does Not Exist
- **File:** `.github/workflows/ci.yml:202`
- **Description:** The `security` job runs `bun audit`, but Bun does not have an `audit` subcommand. This step will fail every CI run.
- **Fix:** Replace with `npx audit-ci` or `npm audit` (if npm is available), or remove the step and rely on GitHub's Dependabot / `cargo audit` only.

#### C6. CI Missing Elasticsearch, MinIO Test Services
- **File:** `.github/workflows/ci.yml` (test-rust job services)
- **Description:** The CI `test-rust` job provides 7 services (postgres, mysql, mongodb, redis, rabbitmq, nats, memcached) but is missing **Elasticsearch** and **MinIO** which are in `docker-compose.test.yml`. Integration tests for these drivers will fail or be skipped in CI.
- **Fix:** Add `elasticsearch` and `minio` service containers to the CI `test-rust` job, matching `docker-compose.test.yml`.

---

### IMPORTANT

#### I1. Architecture Diagram Shows React/Zustand, Not Nuxt/Vue/Composables
- **File:** `docs/04-technical-architecture.md:79,603-663` (Section 2 diagram and Section 8 directory structure)
- **Description:** The system architecture diagram references "Zustand Store (State Management)" — this is a React library, not Vue. The project actually uses Vue composables (singleton pattern) as stated in Section 1. Section 8's directory structure shows React components (`.tsx`, `hooks/`, `stores/`, `App.tsx`) but the actual frontend uses Nuxt 4 conventions (`app/`, `composables/`, `pages/`, `components/`, `.vue` files).
- **Fix:** Update the architecture diagram to say "Composables (State Management)" and rewrite Section 8 to match the actual `app/` directory structure used by Nuxt 4.

#### I2. `tauri-plugin-log` Only Registered in Debug Mode
- **File:** `src-tauri/src/lib.rs:54-59`
- **Description:** The log plugin is conditionally registered only in debug builds (`cfg!(debug_assertions)`). However, `tauri-plugin-log` is listed as a dependency and the frontend imports `@tauri-apps/plugin-log`. In release builds, log-related API calls from the frontend will fail because the plugin isn't registered.
- **Fix:** Register the log plugin unconditionally (with different log levels for debug vs release).

#### I3. Docker Compose Missing `version` Key and Kafka Service
- **File:** `docker-compose.test.yml`
- **Description:** The file has 9 services as expected (postgres, mysql, mongodb, redis, elasticsearch, rabbitmq, minio, nats, memcached). However, there is no **Kafka** service despite the project having a Kafka driver (`rdkafka`). Also, Memcached has no health check.
- **Fix:** Add a Kafka service (e.g., `bitnami/kafka`). Add a health check for Memcached. Consider adding a Kafka test service to CI as well.

#### I4. CI Missing Linux Build in Build-Check Matrix
- **File:** `.github/workflows/ci.yml:208-215`
- **Description:** The `build-check` matrix only includes macOS (ARM + Intel) and Windows. There is no Linux build check, even though CI lint/test jobs run on Linux and the project likely targets Linux too.
- **Fix:** Add a Linux entry to the build matrix:
```yaml
- os: ubuntu-latest
  target: x86_64-unknown-linux-gnu
```

#### I5. Release Workflow Missing Linux Build
- **File:** `.github/workflows/release.yml`
- **Description:** The release workflow builds for macOS (ARM, Intel, Universal) and Windows but has no Linux build job. Linux users cannot install the app from releases.
- **Fix:** Add a `build-linux` job producing `.deb` and/or `.AppImage` artifacts.

#### I6. NATS CI Service Missing Health Check
- **File:** `.github/workflows/ci.yml:116-120`
- **Description:** The `nats` service in CI has no health check. Tests may start before NATS is ready.
- **Fix:** Add a health check similar to `docker-compose.test.yml`.

#### I7. `vitest.config.ts` Alias Points to Missing Mock File
- **File:** `vitest.config.ts:10`
- **Description:** The `#imports` alias points to `tests/mocks/nuxt-imports.ts`, but this file does not exist. Nuxt auto-imports will fail resolution in tests.
- **Fix:** Create `tests/mocks/nuxt-imports.ts` that re-exports Vue composables and Nuxt utilities, or rely on the existing `tests/setup.ts` global stubs and remove this alias.

#### I8. `update_connection` Command Missing from invoke_handler
- **File:** `src-tauri/src/lib.rs:65-109`
- **Description:** The `create_connection`, `get_connection`, `list_connections`, `delete_connection` commands are registered, but there is no `update_connection` command. CRUD operations are incomplete.
- **Fix:** Implement and register an `update_connection` command in `commands/connection.rs`.

#### I9. Security Spec: `zeroize` Crate Present but `ring` Missing
- **File:** `src-tauri/Cargo.toml`
- **Description:** The security spec (section 5.4) references `zeroize` (present ✓) and `mlock` (via `libc`). The tech spec (section 1) lists `ring` as an encryption crate, but it's not in `Cargo.toml` — `aes-gcm` is used instead. This is actually fine (aes-gcm is a better choice), but the `libc` crate for `mlock` is missing.
- **Fix:** Add `libc` to dependencies if `mlock` is needed per spec. Otherwise, document the deviation.

#### I10. `elasticsearch` Crate Uses Alpha Version
- **File:** `src-tauri/Cargo.toml:64`
- **Description:** `elasticsearch = "8.15.0-alpha.1"` is an alpha release. This may have breaking changes or instabilities.
- **Fix:** Monitor for a stable release. If none is available, document the risk and pin the version.

---

### NICE-TO-HAVE

#### N1. No `CLAUDE.md` File
- **Description:** No `CLAUDE.md` exists to guide AI assistants working on this codebase.
- **Fix:** Create a `CLAUDE.md` with project conventions, build commands, and architectural notes.

#### N2. No `README.md`
- **Description:** No root `README.md` exists. Contributors and users have no quick-start guide.
- **Fix:** Create a `README.md` with project description, setup instructions, and development workflow.

#### N3. Nuxt Config Missing `@nuxtjs/tailwindcss` Module
- **File:** `nuxt.config.ts:2`
- **Description:** Only `@nuxt/ui` is in the modules array, but `@nuxtjs/tailwindcss` is in devDependencies. NuxtUI 4 may handle Tailwind internally, so this may not be an issue — but worth verifying.
- **Fix:** Confirm NuxtUI 4 includes Tailwind integration. If not, add `@nuxtjs/tailwindcss` to the modules array.

#### N4. Monaco Editor Worker Optimization
- **File:** `nuxt.config.ts:24-28`
- **Description:** Only the base editor worker is optimized. Language-specific workers (SQL, JSON) are not listed.
- **Fix:** Add SQL and JSON workers to `optimizeDeps.include` for better editor performance.

#### N5. HMR Host Set to `0.0.0.0`
- **File:** `nuxt.config.ts:19`
- **Description:** HMR host is `0.0.0.0`, which binds to all interfaces. This matches the reference config and is correct for Tauri WebView access, but could be `localhost` for stricter network binding in development.
- **Fix:** Optional — change to `localhost` if Tauri WebView connects via localhost.

#### N6. `connection_pool.rs` Not in Spec Directory Structure
- **File:** `src-tauri/src/services/connection_pool.rs`
- **Description:** This file exists but is not listed in the spec's directory structure (Section 8). It provides connection pooling which is a valid addition.
- **Fix:** Update the spec to include this file, or document the deviation.

#### N7. `tunnel.rs` Command File Not in Spec
- **File:** `src-tauri/src/commands/tunnel.rs`
- **Description:** Tunnel commands (`start_tunnel`, `stop_tunnel`, etc.) are implemented and registered but the spec's directory structure doesn't list a `tunnel.rs` under `commands/`. This is a good addition.
- **Fix:** Update spec to reflect this.

#### N8. Test Coverage Could Be Broader
- **Description:** Frontend tests cover 5 components and 3 composables. E2E tests cover 5 flows. This is a good start but doesn't cover all components (e.g., QueryEditor, Terminal, ConnectionCard, etc.).
- **Fix:** Expand test coverage incrementally as features stabilize.

#### N9. `build-macos-universal` Job Rebuilds Instead of Using lipo Binary
- **File:** `.github/workflows/release.yml:136-138`
- **Description:** The universal build job creates a universal binary with `lipo` but then runs `tauri build --target universal-apple-darwin` which will compile again from scratch, ignoring the lipo'd binary. The lipo step is wasted.
- **Fix:** Either use `tauri build --target universal-apple-darwin` directly (which handles lipo internally if both targets are available) or replace the binary in the bundle after building.

---

## Summary Statistics

| Category | Count |
|----------|-------|
| **CRITICAL** | 6 |
| **IMPORTANT** | 10 |
| **NICE-TO-HAVE** | 9 |
| **Total Findings** | 25 |

### Spec Compliance Summary

| Area | Status | Notes |
|------|--------|-------|
| Directory structure vs spec Section 8 | ⚠️ Partial | Actual uses Nuxt 4 `app/` layout; spec shows React. Backend matches well. |
| Layer separation (UI → Command → Service → Data) | ✅ Pass | Clean separation maintained. |
| Driver registry pattern | ✅ Pass | All 12 drivers implemented as specified. |
| SQLite schema vs spec Section 3 | ✅ Pass | Migration exactly matches spec schema. |
| Tauri configuration | ❌ Fail | Missing capabilities, CSP disabled. |
| Nuxt configuration | ✅ Pass | Matches reference config from anime-hub. |
| Cargo.toml | ⚠️ Partial | All major crates present; alpha ES crate; missing `libc`. |
| Package.json | ✅ Pass | All dependencies and scripts present. |
| CI/CD | ⚠️ Partial | `bun audit` broken; missing ES/MinIO services; no Linux build. |
| Docker Compose | ⚠️ Partial | 9 of 10 services (missing Kafka); Memcached lacks health check. |
| Test infrastructure | ⚠️ Partial | Config is sound; `#imports` mock file missing. |
| Security spec compliance | ⚠️ Partial | Keychain, encryption, audit present; CSP disabled; `mlock` not implemented. |
| Import/Export spec | ✅ Pass | All formats and import sources implemented. |
| Auto-detection spec | ✅ Pass | All parsers present; pipeline architecture matches. |
