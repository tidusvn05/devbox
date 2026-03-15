# DevBox Build & Deployment Guide

This guide covers building, signing, releasing, and distributing DevBox. DevBox is a Tauri v2 application with a Nuxt 3 (Vue) frontend and a Rust backend.

---

## 1. Build Prerequisites

### 1.1 Required Tools

| Tool | Minimum Version | Purpose |
|------|----------------|---------|
| **Rust** | 1.77.2+ | Backend compilation (see `src-tauri/Cargo.toml` `rust-version`) |
| **Bun** | Latest | Frontend package manager and script runner |
| **Node.js** | 18+ | Required by some build tooling |
| **Tauri CLI** | 2.0+ | Application bundling (installed via `@tauri-apps/cli` in `devDependencies`) |

Install Rust via [rustup](https://rustup.rs/). Install Bun via [bun.sh](https://bun.sh/).

### 1.2 Platform-Specific Requirements

**macOS**:
- Xcode Command Line Tools: `xcode-select --install`
- For universal builds, both `aarch64-apple-darwin` and `x86_64-apple-darwin` Rust targets:
  ```bash
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  ```

**Windows**:
- Visual Studio Build Tools with the "Desktop development with C++" workload
- Rust target: `x86_64-pc-windows-msvc` (default on Windows)
- WebView2 runtime (included in Windows 10 21H2+ and Windows 11)

**Linux**:
- System packages:
  ```bash
  sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev librsvg2-dev patchelf libssl-dev
  ```
- Rust target: `x86_64-unknown-linux-gnu`

### 1.3 Initial Setup

```bash
# Clone the repository
git clone https://github.com/org/devbox.git
cd devbox

# Install frontend dependencies
bun install
```

---

## 2. Building for Development

### 2.1 Development Mode

Development mode runs the Nuxt dev server with hot module replacement and the Tauri application window simultaneously:

```bash
bun run tauri:dev
```

This executes `tauri dev`, which:
1. Starts the Nuxt dev server at `http://localhost:3000` (configured in `src-tauri/tauri.conf.json` as `build.devUrl`).
2. Compiles and launches the Rust backend in debug mode.
3. Opens the application window pointing at the dev server.

Frontend changes are reflected instantly via HMR. Rust backend changes require a recompile (Tauri watches for changes and recompiles automatically).

### 2.2 Running Tests

```bash
# Frontend unit tests (Vitest)
bun run test:unit

# Frontend tests in watch mode
bun run test:watch

# Frontend test coverage
bun run test:coverage

# End-to-end tests (Playwright)
bun run test:e2e

# E2E tests with UI
bun run test:e2e:ui

# Linting (ESLint + Prettier)
bun run lint

# Auto-fix lint issues
bun run lint:fix

# TypeScript type checking
bun run typecheck
```

For Rust tests, run from the `src-tauri/` directory:

```bash
cd src-tauri

# Unit tests
cargo test --lib

# Integration tests (requires running service containers)
cargo test --test '*'

# Clippy (linting)
cargo clippy --all-targets -- -D warnings

# Format check
cargo fmt --check
```

### 2.3 Debug Builds

A debug build compiles without optimizations for faster build times and includes debug symbols:

```bash
bun run tauri:build -- -- --no-bundle
```

The `--no-bundle` flag skips creating the platform installer, producing just the raw binary. This is useful for quick compile-and-test cycles.

---

## 3. Building for Production

Production builds are optimized, stripped, and bundled into platform-specific installers.

### 3.1 Build Commands

All build commands are defined in `package.json`:

| Command | Target | Output |
|---------|--------|--------|
| `bun run tauri:build` | Default platform | Platform-specific installer |
| `bun run tauri:build:mac-arm` | macOS ARM64 (Apple Silicon) | `.dmg` in `src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/` |
| `bun run tauri:build:mac-intel` | macOS x86_64 (Intel) | `.dmg` in `src-tauri/target/x86_64-apple-darwin/release/bundle/dmg/` |
| `bun run tauri:build:mac-universal` | macOS Universal | `.dmg` in `src-tauri/target/universal-apple-darwin/release/bundle/dmg/` |
| `bun run tauri:build:windows` | Windows x86_64 | `.msi` and `.exe` in `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/` |

### 3.2 Build Process

The Tauri build process (configured in `src-tauri/tauri.conf.json`) executes these steps:

1. **Frontend build**: Runs `bun run generate` (Nuxt static generation) to produce the frontend assets in `.output/public/`.
2. **Rust compilation**: Compiles the Rust backend in release mode with optimizations.
3. **Bundling**: Packages the binary and frontend assets into the platform-specific installer format.

### 3.3 macOS Universal Binary

A Universal binary runs natively on both Apple Silicon and Intel Macs. The CI pipeline builds it by:

1. Building separately for `aarch64-apple-darwin` and `x86_64-apple-darwin`.
2. Combining the two binaries using `lipo`:
   ```bash
   lipo -create \
     target/aarch64-apple-darwin/release/devbox \
     target/x86_64-apple-darwin/release/devbox \
     -output target/universal/devbox
   ```
3. Packaging the universal binary with Tauri: `bun run tauri build --target universal-apple-darwin`

### 3.4 Output Formats

| Platform | Format | Description |
|----------|--------|-------------|
| macOS | `.dmg` | Disk image with DevBox.app and Applications symlink |
| Windows | `.msi` | Windows Installer package (installs to Program Files, adds Start Menu shortcut, registers `.devbox` file association) |
| Windows | `.exe` | NSIS installer (self-extracting setup executable) |
| Linux | `.deb` | Debian package |
| Linux | `.AppImage` | Portable executable for any Linux distribution |

---

## 4. Code Signing

### 4.1 macOS: Developer ID and Notarization

**Prerequisites**:
- Apple Developer Program membership ($99/year).
- Developer ID Application certificate (for signing the `.app` and `.dmg`).

**Signing and notarization** are handled automatically by Tauri during the build when the following environment variables are set:

| Environment Variable | Description |
|---------------------|-------------|
| `APPLE_CERTIFICATE` | Base64-encoded `.p12` certificate |
| `APPLE_CERTIFICATE_PASSWORD` | Password for the `.p12` certificate |
| `APPLE_SIGNING_IDENTITY` | Certificate name, e.g. `Developer ID Application: Your Name (TEAM_ID)` |
| `APPLE_ID` | Your Apple ID email |
| `APPLE_PASSWORD` | App-specific password for notarization |
| `APPLE_TEAM_ID` | Your Apple Developer Team ID |

**Manual process** (if not using Tauri's built-in signing):

```bash
# 1. Sign the app bundle
codesign --deep --force --verify --verbose \
  --sign "Developer ID Application: Your Name (TEAM_ID)" \
  --options runtime \
  DevBox.app

# 2. Create the DMG
create-dmg DevBox.app

# 3. Sign the DMG
codesign --sign "Developer ID Application: Your Name (TEAM_ID)" DevBox.dmg

# 4. Submit for notarization
xcrun notarytool submit DevBox.dmg \
  --apple-id "dev@example.com" \
  --team-id "TEAM_ID" \
  --wait

# 5. Staple the notarization ticket
xcrun stapler staple DevBox.dmg
```

**Hardened Runtime Entitlements** required by DevBox:

- `com.apple.security.cs.allow-jit` -- JIT compilation for WebView
- `com.apple.security.network.client` -- Outbound network connections
- `com.apple.security.files.user-selected.read-write` -- File system access for scanning
- `com.apple.security.keychain-access-groups` -- Keychain access for credential storage

### 4.2 Windows: Authenticode Signing

**Prerequisites**:
- An EV (Extended Validation) Code Signing Certificate (recommended for immediate SmartScreen trust), or a standard Code Signing Certificate (requires reputation building).

**Signing** is handled in the release workflow when these secrets are set:

| Secret | Description |
|--------|-------------|
| `WINDOWS_CERTIFICATE` | Base64-encoded `.pfx` certificate |
| `WINDOWS_CERTIFICATE_PASSWORD` | Password for the `.pfx` certificate |

**Manual process**:

```powershell
# Sign with signtool (from Windows SDK)
signtool sign /tr http://timestamp.digicert.com `
  /td sha256 /fd sha256 `
  /f certificate.pfx /p "password" `
  DevBox-Setup.msi

# Verify the signature
signtool verify /pa DevBox-Setup.msi
```

---

## 5. CI/CD Pipeline

DevBox uses GitHub Actions with two workflows defined in `.github/workflows/`.

### 5.1 CI Workflow (`ci.yml`)

**Trigger**: Every push to `main` and every pull request targeting `main`.

**Jobs**:

| Job | Runner | What It Does |
|-----|--------|-------------|
| `lint` | `ubuntu-latest` | Runs `cargo clippy`, `cargo fmt --check`, `eslint`, `prettier --check`, and `nuxt typecheck` |
| `test-rust` | `ubuntu-latest` | Runs Rust unit and integration tests against real service containers (PostgreSQL 16, MySQL 8, MongoDB 7, Redis 7, Elasticsearch 8.12, RabbitMQ 3, MinIO, NATS, Memcached) |
| `test-frontend` | `ubuntu-latest` | Runs Vitest frontend unit tests |
| `security` | `ubuntu-latest` | Runs `cargo audit` for Rust dependencies and `npm audit` for frontend dependencies |
| `build-check` | Matrix: ubuntu, macOS ARM64, macOS Intel, Windows | Verifies Tauri build completes on all platforms (builds the binary without bundling) |

### 5.2 Release Workflow (`release.yml`)

**Trigger**: Push of a tag matching `v*` (e.g. `v1.0.0`, `v1.1.0-beta.1`).

**Jobs**:

```
build-macos-arm (macos-14)
build-macos-intel (macos-13)
    └──> build-macos-universal (macos-14) ──┐
build-linux (ubuntu-latest) ────────────────┤
build-windows (windows-latest) ─────────────┤
                                            └──> release (ubuntu-latest)
```

1. **build-macos-arm**: Builds on an Apple Silicon runner (`macos-14`), signs and notarizes, uploads ARM64 `.dmg` and raw binary as artifacts.
2. **build-macos-intel**: Builds on an Intel runner (`macos-13`), signs and notarizes, uploads Intel `.dmg` and raw binary as artifacts.
3. **build-macos-universal**: Downloads both binaries, creates a universal binary with `lipo`, packages with Tauri, signs and notarizes, uploads universal `.dmg`.
4. **build-linux**: Builds on Ubuntu, produces `.deb` and `.AppImage`.
5. **build-windows**: Builds on Windows, signs with Authenticode (if certificate is available), uploads `.msi` and `.exe`.
6. **release**: Downloads all artifacts, generates a changelog from commit messages since the last tag, creates a GitHub Release with all files attached. Pre-release tags (containing `-`, e.g. `v1.0.0-beta.1`) are marked as pre-releases.

### 5.3 Required GitHub Secrets

Configure these in your repository's Settings > Secrets and variables > Actions:

**macOS signing and notarization**:
- `APPLE_CERTIFICATE` -- Base64-encoded Developer ID certificate (`.p12`)
- `APPLE_CERTIFICATE_PASSWORD` -- Certificate password
- `APPLE_SIGNING_IDENTITY` -- e.g. `Developer ID Application: DevBox Inc (ABCDE12345)`
- `APPLE_ID` -- Apple ID email for notarization
- `APPLE_PASSWORD` -- App-specific password (generate at appleid.apple.com)
- `APPLE_TEAM_ID` -- 10-character Apple Developer Team ID

**Windows signing**:
- `WINDOWS_CERTIFICATE` -- Base64-encoded `.pfx` certificate
- `WINDOWS_CERTIFICATE_PASSWORD` -- Certificate password

**Tauri update signing**:
- `TAURI_SIGNING_PRIVATE_KEY` -- Ed25519 private key for signing update bundles
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` -- Password for the signing key

---

## 6. Auto-Update System

### 6.1 How Tauri Updater Works

DevBox uses Tauri's built-in updater. On application startup (or at a configurable interval: daily, weekly, never), the app fetches a JSON manifest from a remote endpoint to check for new versions.

The update flow:

1. App checks the update endpoint.
2. If a newer version is available, a non-intrusive notification appears: "Update available: v1.2.0".
3. User can choose **Update Now**, **Later**, or **Skip This Version**.
4. If updating: the bundle is downloaded in the background with a progress bar, its cryptographic signature is verified, and the user is prompted to restart.
5. If the update fails, the app shows an error with a manual download link and continues running the current version.

### 6.2 Update Manifest Format

The update manifest is a JSON file hosted on GitHub Releases (or a custom server):

```json
{
  "version": "1.2.0",
  "notes": "Bug fixes and performance improvements",
  "pub_date": "2024-03-14T10:00:00Z",
  "platforms": {
    "darwin-aarch64": {
      "signature": "<base64 Ed25519 signature>",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_aarch64.app.tar.gz"
    },
    "darwin-x86_64": {
      "signature": "<base64 Ed25519 signature>",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_x64.app.tar.gz"
    },
    "windows-x86_64": {
      "signature": "<base64 Ed25519 signature>",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_x64-setup.nsis.zip"
    }
  }
}
```

Each platform entry includes a URL to the update bundle and an Ed25519 signature for verification.

### 6.3 Update Signing

- Every update bundle is signed with an **Ed25519** key pair.
- The **public key** is embedded in the application binary at build time.
- The **private key** (`TAURI_SIGNING_PRIVATE_KEY`) is stored in CI/CD secrets and used during the release build.
- The updater verifies the signature before applying any update. If verification fails, the update is rejected.

To generate a new signing key pair:

```bash
bun run tauri signer generate -w ~/.tauri/devbox.key
```

This produces a private key file and prints the public key. Add the public key to `src-tauri/tauri.conf.json` under the updater configuration, and store the private key as the `TAURI_SIGNING_PRIVATE_KEY` secret.

---

## 7. Release Process

### 7.1 Version Bumping

DevBox version is defined in two places that must be kept in sync:

| File | Field |
|------|-------|
| `package.json` | `"version": "0.1.0"` |
| `src-tauri/tauri.conf.json` | `"version": "0.1.0"` |
| `src-tauri/Cargo.toml` | `version = "0.1.0"` |

Update all three files when bumping the version.

### 7.2 Creating a Release

1. **Update the version** in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.
2. **Commit the version bump**:
   ```bash
   git add package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml
   git commit -m "chore: bump version to 1.2.0"
   ```
3. **Create and push a tag**:
   ```bash
   git tag v1.2.0
   git push origin main --tags
   ```
4. The `release.yml` workflow triggers automatically, building for all platforms, signing, and publishing the GitHub Release.

For pre-releases (beta, RC):
```bash
git tag v1.2.0-beta.1
git push origin main --tags
```
Tags containing `-` are automatically marked as pre-releases on GitHub.

### 7.3 Changelog Generation

The release workflow generates a changelog automatically by collecting all non-merge commit messages since the previous tag:

```bash
git log --pretty=format:"- %s" "$PREV_TAG..HEAD" --no-merges
```

This changelog is included in the GitHub Release body along with a download table listing all platform artifacts.

### 7.4 Application Data Locations

For reference during deployment and troubleshooting:

**macOS**:
```
Application:    /Applications/DevBox.app
Config:         ~/Library/Application Support/com.devbox.app/
  ├── config.json           (app settings)
  ├── devbox.db             (SQLite database)
  ├── devbox.db-wal         (WAL file)
  ├── backups/              (daily auto-backups)
  └── logs/                 (rotating log files)
Credentials:    macOS Keychain
Cache:          ~/Library/Caches/com.devbox.app/
```

**Windows**:
```
Application:    C:\Program Files\DevBox\
Config:         %APPDATA%\DevBox\
  ├── config.json
  ├── devbox.db
  ├── devbox.db-wal
  ├── backups\
  └── logs\
Credentials:    Windows Credential Manager
Cache:          %LOCALAPPDATA%\DevBox\cache\
```

**Linux**:
```
Application:    /usr/bin/devbox (deb) or portable AppImage
Config:         ~/.config/com.devbox.app/
Credentials:    Secret Service API (GNOME Keyring / KDE Wallet)
Cache:          ~/.cache/com.devbox.app/
```
