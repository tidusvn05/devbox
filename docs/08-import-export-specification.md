# Import/Export Specification

## 1. Export Formats

### 1.1: DevBox Encrypted Bundle (.devbox)

**Purpose:** Full backup and team sharing with credentials.

**File Structure:**
```
Offset  Size      Field
0       4         Magic bytes: "DVBX" (0x44 0x56 0x42 0x58)
4       2         Format version (uint16, little-endian). Current: 1
6       32        Salt (random bytes for Argon2id)
38      4         Argon2id time cost (uint32)
42      4         Argon2id memory cost in KB (uint32)
46      4         Argon2id parallelism (uint32)
50      12        AES-GCM nonce (random bytes)
62      4         Payload length (uint32)
66      N         Encrypted payload (AES-256-GCM ciphertext)
66+N    16        GCM authentication tag
66+N+16 32        SHA-256 checksum of bytes [0, 66+N+16)
```

**Payload JSON Schema (before encryption):**
```json
{
  "version": 1,
  "exported_at": "2024-03-14T10:30:00Z",
  "app_version": "1.0.0",
  "projects": [
    {
      "name": "Project B",
      "description": "E-commerce platform",
      "color": "#6366f1",
      "icon": "shopping-cart",
      "environments": [
        {
          "name": "local",
          "color": "#22c55e",
          "connections": [
            {
              "name": "Primary Database",
              "type": "postgres",
              "config": {
                "host": "localhost",
                "port": 5432,
                "database": "myapp_dev",
                "ssl_mode": "disable"
              },
              "credentials": {
                "username": "postgres",
                "password": "secret123"
              },
              "tunnel": null,
              "ssl": null,
              "tags": ["primary"]
            }
          ]
        }
      ],
      "saved_queries": [
        {
          "name": "Active users",
          "connection_type": "postgres",
          "query": "SELECT * FROM users WHERE active = true",
          "description": "List all active users"
        }
      ]
    }
  ]
}
```

### 1.2: JSON Export (.json)

**Purpose:** Human-readable export, version control friendly, no credentials.

```json
{
  "devbox_export": {
    "version": 1,
    "exported_at": "2024-03-14T10:30:00Z",
    "app_version": "1.0.0"
  },
  "projects": [
    {
      "name": "Project B",
      "description": "E-commerce platform",
      "color": "#6366f1",
      "environments": [
        {
          "name": "local",
          "color": "#22c55e",
          "connections": [
            {
              "name": "Primary Database",
              "type": "postgres",
              "config": {
                "host": "localhost",
                "port": 5432,
                "database": "myapp_dev",
                "ssl_mode": "disable"
              },
              "tags": ["primary"],
              "note": "Credentials excluded — re-enter after import"
            }
          ]
        }
      ]
    }
  ]
}
```

### 1.3: YAML Export (.yaml)

**Purpose:** Same as JSON but in YAML format for readability.

```yaml
devbox_export:
  version: 1
  exported_at: "2024-03-14T10:30:00Z"
  app_version: "1.0.0"

projects:
  - name: Project B
    description: E-commerce platform
    color: "#6366f1"
    environments:
      - name: local
        color: "#22c55e"
        connections:
          - name: Primary Database
            type: postgres
            config:
              host: localhost
              port: 5432
              database: myapp_dev
              ssl_mode: disable
            tags:
              - primary
```

### 1.4: Environment File Export (.env)

**Purpose:** Generate standard `.env` files for use in projects.

One file per environment:
```bash
# DevBox Export - Project B - local
# Generated: 2024-03-14T10:30:00Z

# PostgreSQL (Primary Database)
DATABASE_URL=postgres://postgres:***@localhost:5432/myapp_dev

# Redis
REDIS_URL=redis://localhost:6379/0

# S3 (MinIO)
AWS_ACCESS_KEY_ID=***
AWS_SECRET_ACCESS_KEY=***
AWS_S3_BUCKET=my-bucket
AWS_S3_ENDPOINT=http://localhost:9000
```

Credentials are replaced with `***` unless the user explicitly opts to include them.

---

## 2. Import Sources

### 2.1: DevBox Bundle (.devbox)

```
Import flow:
1. User selects .devbox file
2. User enters decryption password
3. Decrypt and validate payload
4. Display preview of contents
5. User selects items to import
6. Handle conflicts (duplicate names)
7. Import selected items
8. Store credentials in OS keychain
```

### 2.2: JSON/YAML Files

```
Import flow:
1. User selects .json or .yaml file
2. Validate schema version
3. Display preview of contents
4. User selects items to import
5. Handle conflicts
6. Import selected items (no credentials)
7. Prompt user to enter credentials for imported connections
```

### 2.3: Environment Files (.env)

```
Import flow:
1. User selects .env file(s)
2. Parse using auto-detection engine (see doc 07)
3. Display detected connections
4. User assigns to project and environment
5. Import confirmed connections
```

### 2.4: Third-Party Import (Best Effort)

#### TablePlus

TablePlus stores connections in:
- macOS: `~/Library/Application Support/com.tinyapp.TablePlus/Data/Connections.plist`

```
Parse flow:
1. Read plist file
2. Extract connection entries
3. Map TablePlus types to DevBox types:
   - PostgreSQL → postgres
   - MySQL → mysql
   - Redis → redis
   - MongoDB → mongodb
   - etc.
4. Extract host, port, database, username
5. Password: attempt to read from macOS Keychain (TablePlus keychain items)
6. Present for user confirmation
```

#### DBeaver

DBeaver stores connections in:
- `~/.local/share/DBeaverData/workspace6/General/.dbeaver/data-sources.json`
- macOS: `~/Library/DBeaverData/workspace6/General/.dbeaver/data-sources.json`

```
Parse flow:
1. Read data-sources.json
2. Extract connection entries from "connections" array
3. Map DBeaver driver names to DevBox types
4. Extract configuration properties
5. Credentials: attempt to read from DBeaver's credential store
6. Present for user confirmation
```

---

## 3. Conflict Resolution

When importing items that conflict with existing data:

### 3.1: Project Name Conflict

```
┌──────────────────────────────────────────────────────────┐
│  Import Conflict                                         │
│                                                          │
│  Project "Project B" already exists.                     │
│                                                          │
│  ○ Merge into existing project                          │
│    (add new environments/connections, skip duplicates)   │
│                                                          │
│  ○ Replace existing project                             │
│    (delete existing and import new)                      │
│                                                          │
│  ○ Import as new project                                │
│    Name: [Project B (imported)                     ]    │
│                                                          │
│  ○ Skip this project                                    │
│                                                          │
│  ☐ Apply to all conflicts                               │
│                                                          │
│  [Cancel]                                [Continue]      │
└──────────────────────────────────────────────────────────┘
```

### 3.2: Environment Name Conflict (within same project)

Options:
- **Merge:** Add new connections to existing environment, skip duplicates.
- **Replace:** Delete existing environment connections, import new.
- **Rename:** Import as new environment with modified name.
- **Skip:** Do not import this environment.

### 3.3: Connection Duplicate Detection

Two connections are considered duplicates if:
- Same `type` AND same `host` AND same `port` AND same `database`/`bucket`
- OR same connection URI (normalized)

---

## 4. Export Security Considerations

### 4.1: Credential Handling by Format

| Format | Credentials Included | Protection |
|--------|---------------------|-----------|
| `.devbox` (encrypted) | Yes (if user opts in) | AES-256-GCM + Argon2id password |
| `.json` | No (replaced with null) | None needed |
| `.yaml` | No (replaced with null) | None needed |
| `.env` | Optional (user choice) | None (plaintext) — warning shown |

### 4.2: Export Warnings

| Scenario | Warning Message |
|----------|----------------|
| Exporting credentials in `.env` format | "Credentials will be in plain text. This file should not be shared over insecure channels." |
| Exporting production connections | "This export includes production environment connections. Handle with care." |
| Exporting SSH keys | "SSH private keys will be included in this export. Ensure the export is securely stored." |
| Weak export password (< 12 chars) | "Consider using a stronger password. Recommended: 12+ characters." |

### 4.3: Export Password Requirements

| Requirement | Value |
|------------|-------|
| Minimum length | 8 characters |
| Recommended length | 12+ characters |
| Strength indicator | Shown in UI (weak/fair/strong/very strong) |
| Strength algorithm | zxcvbn or similar entropy estimation |

---

## 5. Version Compatibility

### 5.1: Forward Compatibility

- Export files include a version number.
- The application SHALL be able to read export files from any previous version.
- Unknown fields in import files SHALL be ignored (not cause errors).

### 5.2: Backward Compatibility

- If an import file has a version higher than the app supports, display:
  *"This file was created by a newer version of DevBox. Some features may not import correctly. Update DevBox for full compatibility."*
- Attempt best-effort import of recognized fields.

### 5.3: Migration

When the internal data model changes between versions:
- SQLite schema migrations run automatically on app startup.
- Export format changes are additive (new fields, not removed/renamed).
- A migration log is displayed to the user if significant changes occur.
