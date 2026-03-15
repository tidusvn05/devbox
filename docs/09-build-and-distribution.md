# Build & Distribution Specification

## 1. Build Targets

| Platform | Architecture | Output Format | Code Signing |
|----------|-------------|--------------|-------------|
| macOS | Universal (ARM64 + x86_64) | `.dmg` | Apple Developer ID |
| macOS | ARM64 (Apple Silicon) | `.dmg` | Apple Developer ID |
| macOS | x86_64 (Intel) | `.dmg` | Apple Developer ID |
| Windows | x86_64 | `.msi` installer | Microsoft Authenticode |
| Windows | x86_64 | `.exe` portable | Microsoft Authenticode |

### 1.1: macOS Universal Binary

The preferred macOS distribution is a Universal binary that runs natively on both Apple Silicon and Intel:

```bash
# Build for both architectures
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

# Create universal binary
lipo -create \
  target/aarch64-apple-darwin/release/devbox \
  target/x86_64-apple-darwin/release/devbox \
  -output target/universal/devbox
```

Separate architecture-specific builds are provided for users who prefer smaller downloads.

---

## 2. CI/CD Pipeline

### 2.1: Pipeline Overview

```
┌───────────┐    ┌──────────┐    ┌──────────┐    ┌───────────┐
│  Commit   │───>│  Build   │───>│  Test    │───>│  Package  │
│  / PR     │    │  & Lint  │    │  Suite   │    │  & Sign   │
└───────────┘    └──────────┘    └──────────┘    └─────┬─────┘
                                                       │
                 ┌──────────┐    ┌──────────┐          │
                 │ Release  │<───│  Upload  │<─────────┘
                 │ (GitHub) │    │ Artifacts│
                 └──────────┘    └──────────┘
```

### 2.2: GitHub Actions Workflows

**On every PR / push to main:**
```yaml
jobs:
  lint:
    - Rust: cargo clippy --all-targets -- -D warnings
    - Rust: cargo fmt --check
    - Frontend: eslint, prettier --check
    - Frontend: tsc --noEmit

  test:
    - Rust unit tests: cargo test
    - Frontend unit tests: vitest
    - Integration tests: connection driver tests (against Docker services)

  security:
    - cargo audit (Rust dependency vulnerabilities)
    - npm audit (JS dependency vulnerabilities)
    - cargo deny check (license compliance)

  build-check:
    - Verify Tauri build completes on all platforms
    - macOS (ARM64, x86_64)
    - Windows (x86_64)
```

**On release tag (v*):**
```yaml
jobs:
  build-macos-arm:
    runs-on: macos-14  # Apple Silicon runner
    steps:
      - Build Tauri app
      - Code sign with Developer ID
      - Notarize with Apple
      - Create .dmg

  build-macos-intel:
    runs-on: macos-13  # Intel runner
    steps:
      - Build Tauri app
      - Code sign with Developer ID
      - Notarize with Apple
      - Create .dmg

  build-macos-universal:
    needs: [build-macos-arm, build-macos-intel]
    steps:
      - Download both binaries
      - Create universal binary with lipo
      - Code sign
      - Notarize
      - Create .dmg

  build-windows:
    runs-on: windows-latest
    steps:
      - Build Tauri app
      - Sign with Authenticode
      - Create .msi and portable .exe

  release:
    needs: [build-macos-universal, build-windows]
    steps:
      - Create GitHub Release
      - Upload all artifacts
      - Generate changelog from commits
      - Update update manifest (for auto-update)
```

---

## 3. Code Signing

### 3.1: macOS

**Requirements:**
- Apple Developer Program membership ($99/year)
- Developer ID Application certificate
- Developer ID Installer certificate (for .pkg if needed)

**Process:**
```
1. Build binary
2. Sign with Developer ID:
   codesign --deep --force --verify --verbose \
     --sign "Developer ID Application: Your Name (TEAM_ID)" \
     --options runtime \
     DevBox.app

3. Create .dmg:
   create-dmg DevBox.app

4. Sign .dmg:
   codesign --sign "Developer ID Application: Your Name (TEAM_ID)" \
     DevBox.dmg

5. Notarize with Apple:
   xcrun notarytool submit DevBox.dmg \
     --apple-id "dev@example.com" \
     --team-id "TEAM_ID" \
     --wait

6. Staple notarization ticket:
   xcrun stapler staple DevBox.dmg
```

**Hardened Runtime Entitlements:**
```xml
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>com.apple.security.cs.allow-jit</key>
    <true/>
    <key>com.apple.security.network.client</key>
    <true/>
    <key>com.apple.security.files.user-selected.read-write</key>
    <true/>
    <key>com.apple.security.keychain-access-groups</key>
    <array>
        <string>$(AppIdentifierPrefix)com.devbox.app</string>
    </array>
</dict>
</plist>
```

### 3.2: Windows

**Requirements:**
- EV (Extended Validation) Code Signing Certificate
- Or standard Code Signing Certificate + SmartScreen reputation building

**Process:**
```
1. Build .msi and .exe
2. Sign with signtool:
   signtool sign /tr http://timestamp.digicert.com \
     /td sha256 /fd sha256 \
     /f certificate.pfx /p password \
     DevBox-Setup.msi

3. Verify:
   signtool verify /pa DevBox-Setup.msi
```

---

## 4. Auto-Update System

### 4.1: Tauri Updater

Tauri provides a built-in updater that checks a remote endpoint for new versions.

**Update manifest (hosted on GitHub Releases or custom server):**

```json
{
  "version": "1.2.0",
  "notes": "Bug fixes and performance improvements",
  "pub_date": "2024-03-14T10:00:00Z",
  "platforms": {
    "darwin-aarch64": {
      "signature": "base64_signature_here",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_aarch64.app.tar.gz"
    },
    "darwin-x86_64": {
      "signature": "base64_signature_here",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_x64.app.tar.gz"
    },
    "windows-x86_64": {
      "signature": "base64_signature_here",
      "url": "https://github.com/org/devbox/releases/download/v1.2.0/DevBox_1.2.0_x64-setup.nsis.zip"
    }
  }
}
```

### 4.2: Update Flow

```
1. App starts → check update endpoint (configurable: on startup / daily / weekly / never)
2. If new version available:
   a. Show non-intrusive notification: "Update available: v1.2.0"
   b. User can: [Update Now] [Later] [Skip This Version]
3. If user clicks "Update Now":
   a. Download update in background with progress bar
   b. Verify cryptographic signature
   c. Prompt to restart: "Update downloaded. Restart now?"
   d. Apply update and restart
4. If update fails:
   a. Show error message
   b. Offer manual download link
   c. App continues running on current version
```

### 4.3: Update Signing

- Every update bundle is signed with an Ed25519 key pair.
- Public key is embedded in the application binary.
- Private key is stored securely in CI/CD secrets.
- The updater verifies the signature before applying any update.

---

## 5. Application Data Locations

### 5.1: macOS

```
Application:    /Applications/DevBox.app
Config:         ~/Library/Application Support/com.devbox.app/
  ├── config.json           (app settings)
  ├── devbox.db             (SQLite database)
  ├── devbox.db-wal         (WAL file)
  ├── backups/              (daily auto-backups)
  └── logs/                 (rotating log files)
Credentials:    macOS Keychain (via Security Framework)
Cache:          ~/Library/Caches/com.devbox.app/
```

### 5.2: Windows

```
Application:    C:\Program Files\DevBox\
  (or portable: anywhere user places it)
Config:         %APPDATA%\DevBox\
  ├── config.json
  ├── devbox.db
  ├── devbox.db-wal
  ├── backups\
  └── logs\
Credentials:    Windows Credential Manager (via DPAPI)
Cache:          %LOCALAPPDATA%\DevBox\cache\
```

---

## 6. Installer Details

### 6.1: macOS .dmg

```
DMG contents:
  ├── DevBox.app              (application bundle)
  ├── Applications symlink    (drag-to-install target)
  └── Background image        (branded install background)

First launch:
  1. Gatekeeper check (notarization)
  2. Create config directory
  3. Initialize SQLite database
  4. Show welcome screen
```

### 6.2: Windows .msi

```
MSI installer:
  - Install location: C:\Program Files\DevBox\ (customizable)
  - Start Menu shortcut
  - Optional Desktop shortcut
  - File association: .devbox files
  - Uninstaller entry in Add/Remove Programs

First launch:
  1. SmartScreen check
  2. Create config directory in %APPDATA%
  3. Initialize SQLite database
  4. Show welcome screen
```

### 6.3: Windows Portable .exe

```
Portable distribution:
  - Single .exe file (self-extracting)
  - Config stored relative to .exe location
  - No registry modifications
  - No admin privileges required
  - No uninstaller needed (delete folder)
```

---

## 7. File Associations

| Extension | MIME Type | Description | Action |
|-----------|----------|-------------|--------|
| `.devbox` | `application/x-devbox` | DevBox Export Bundle | Open import dialog |

### 7.1: macOS Info.plist

```xml
<key>CFBundleDocumentTypes</key>
<array>
    <dict>
        <key>CFBundleTypeName</key>
        <string>DevBox Export</string>
        <key>CFBundleTypeExtensions</key>
        <array>
            <string>devbox</string>
        </array>
        <key>CFBundleTypeRole</key>
        <string>Editor</string>
        <key>CFBundleTypeIconFile</key>
        <string>devbox-file.icns</string>
    </dict>
</array>
```

### 7.2: Windows Registry (MSI)

```
HKEY_CLASSES_ROOT\.devbox
  (Default) = "DevBox.Export"

HKEY_CLASSES_ROOT\DevBox.Export
  (Default) = "DevBox Export Bundle"

HKEY_CLASSES_ROOT\DevBox.Export\DefaultIcon
  (Default) = "C:\Program Files\DevBox\DevBox.exe,1"

HKEY_CLASSES_ROOT\DevBox.Export\shell\open\command
  (Default) = "\"C:\Program Files\DevBox\DevBox.exe\" \"%1\""
```

---

## 8. Testing Strategy

### 8.1: Test Categories

| Category | Tools | Coverage Target |
|----------|-------|----------------|
| Rust unit tests | `cargo test` | 80%+ core logic |
| Rust integration tests | `cargo test` + Docker | All connection drivers |
| Frontend unit tests | Vitest + React Testing Library | 70%+ components |
| Frontend E2E tests | Playwright / WebdriverIO | Critical user flows |
| Cross-platform smoke tests | CI matrix (macOS + Windows) | Build + launch + basic operations |
| Security tests | cargo audit, npm audit, SAST | Zero known vulnerabilities |
| Performance tests | Custom benchmarks | Meet NFR targets |

### 8.2: Integration Test Infrastructure

```yaml
# docker-compose.test.yml — used in CI for driver testing
services:
  postgres:
    image: postgres:16
    environment:
      POSTGRES_PASSWORD: test

  mysql:
    image: mysql:8
    environment:
      MYSQL_ROOT_PASSWORD: test

  mongodb:
    image: mongo:7
    environment:
      MONGO_INITDB_ROOT_USERNAME: test
      MONGO_INITDB_ROOT_PASSWORD: test

  redis:
    image: redis:7

  elasticsearch:
    image: elasticsearch:8.12.0
    environment:
      discovery.type: single-node
      xpack.security.enabled: "false"

  rabbitmq:
    image: rabbitmq:3-management

  minio:
    image: minio/minio
    command: server /data
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin

  nats:
    image: nats:latest

  memcached:
    image: memcached:latest
```

### 8.3: E2E Test Scenarios

| Scenario | Steps |
|----------|-------|
| First launch onboarding | Launch app → verify welcome screen → create project |
| Directory scan | Create project → scan directory with .env files → verify detected connections |
| Manual connection | Create connection manually → test connection → verify status |
| SSH tunnel | Create connection with SSH tunnel → verify tunnel establishes → test connection through tunnel |
| Query execution | Open connection → write SQL → execute → verify results |
| Import/Export round-trip | Export project → delete project → import from file → verify identical |
| Clipboard paste | Copy connection URI → paste in app → verify auto-detection |
| Drag and drop | Drag .env file → drop on app → verify scan results |
