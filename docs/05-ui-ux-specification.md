# UI/UX Specification

## 1. Design Principles

1. **Project-first navigation** — Projects are the top-level organizing concept. Everything flows from Project > Environment > Connection.
2. **Minimal clicks** — Common actions (test connection, open terminal, switch environment) should require at most 2 clicks.
3. **Smart defaults** — Auto-detect as much as possible. Pre-fill forms. Reduce manual input.
4. **Safety through visibility** — Production environments are visually distinct (red accents, warning badges). Destructive actions require explicit confirmation.
5. **Keyboard-first** — Every primary action has a keyboard shortcut. Power users should never need the mouse.

---

## 2. Application Layout

```
┌──────────────────────────────────────────────────────────────────────┐
│  [Traffic lights / Window controls]          DevBox           [─ □ ✕]│
├───────────┬──────────────────────────────────────────────────────────┤
│           │  ┌─────────┬──────────┬────────────┐                    │
│  PROJECTS │  │  Local  │ Staging  │ Production │    [+ Environment] │
│           │  └─────────┴──────────┴────────────┘                    │
│  ┌──────┐ │ ─────────────────────────────────────────────────────── │
│  │ 🔍   │ │                                                         │
│  │Search│ │  ┌──────────────────────────┐  ┌─────────────────────┐ │
│  └──────┘ │  │ ● PostgreSQL (primary)   │  │  Connection Details │ │
│           │  │   db.staging.example.com  │  │                     │ │
│  Wordpress│  │   ✅ Connected · 12ms     │  │  Host: db.stag...   │ │
│  ► Proj B │  ├──────────────────────────┤  │  Port: 5432         │ │
│    Proj C │  │ ● MongoDB                │  │  Database: app_db   │ │
│    Proj D │  │   mongo.staging.internal  │  │  User: app_user     │ │
│           │  │   ⚠️ Disconnected         │  │  Password: ••••••   │ │
│           │  ├──────────────────────────┤  │  SSL: Enabled       │ │
│           │  │ ● Redis                  │  │                     │ │
│           │  │   redis.staging.internal  │  │  [Test] [Connect]  │ │
│           │  │   ✅ Connected · 3ms      │  │  [Terminal] [Edit]  │ │
│           │  ├──────────────────────────┤  │                     │ │
│           │  │ ● Elasticsearch          │  │  SSH Tunnel: Active │ │
│           │  │   es.staging.internal     │  │  ↳ via bastion.ex  │ │
│  ─────── │  │   ✅ Connected · 45ms     │  │                     │ │
│  + New    │  └──────────────────────────┘  └─────────────────────┘ │
│  ⚙ Sett. │                                                         │
│  📥 Import│  [+ Add Connection]  [📋 Paste]  [📂 Scan Directory]   │
├───────────┴──────────────────────────────────────────────────────────┤
│  Status: 4 connections · 3 active · 1 tunnel                        │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 3. Screen Flows

### 3.1: First Launch / Empty State

```
┌──────────────────────────────────────────────────────────┐
│                                                          │
│                    Welcome to DevBox                     │
│                                                          │
│         Manage all your project connections              │
│              in one place.                               │
│                                                          │
│     ┌─────────────────────────────────────────┐          │
│     │  📂  Open a Project Directory            │          │
│     │     Scan .env files automatically       │          │
│     └─────────────────────────────────────────┘          │
│                                                          │
│     ┌─────────────────────────────────────────┐          │
│     │  📋  Paste Connection String             │          │
│     │     From clipboard or type it in        │          │
│     └─────────────────────────────────────────┘          │
│                                                          │
│     ┌─────────────────────────────────────────┐          │
│     │  ➕  Create Project Manually             │          │
│     │     Set up from scratch                 │          │
│     └─────────────────────────────────────────┘          │
│                                                          │
│     ┌─────────────────────────────────────────┐          │
│     │  📥  Import from File                    │          │
│     │     .devbox, .json, .yaml, .env         │          │
│     └─────────────────────────────────────────┘          │
│                                                          │
│             Drop files anywhere to import                │
│                                                          │
└──────────────────────────────────────────────────────────┘
```

### 3.2: Directory Scan Results

```
┌──────────────────────────────────────────────────────────┐
│  Scan Results: /Users/dev/projects/my-app                │
│                                                          │
│  Found 3 environments, 7 connections                     │
│                                                          │
│  ┌─ .env.local ──────────────────────────────────────┐   │
│  │  Environment: local                               │   │
│  │                                                   │   │
│  │  ☑ PostgreSQL  localhost:5432/myapp_dev          │   │
│  │  ☑ Redis       localhost:6379                    │   │
│  │  ☑ MinIO (S3)  localhost:9000                    │   │
│  └───────────────────────────────────────────────────┘   │
│                                                          │
│  ┌─ .env.staging ────────────────────────────────────┐   │
│  │  Environment: staging                             │   │
│  │                                                   │   │
│  │  ☑ PostgreSQL (Neon)  ep-cool-rain-123.neon.tech │   │
│  │  ☑ Redis (Upstash)   us1-xxx.upstash.io         │   │
│  └───────────────────────────────────────────────────┘   │
│                                                          │
│  ┌─ .env.production ────────────────────────────────┐    │
│  │  Environment: production                     ⚠️   │    │
│  │                                                   │    │
│  │  ☑ PostgreSQL (Supabase) db.xxx.supabase.co      │    │
│  │  ☑ Redis (Upstash)      us1-yyy.upstash.io      │    │
│  └───────────────────────────────────────────────────┘   │
│                                                          │
│  Project name: [my-app                              ]    │
│                                                          │
│  [Cancel]                            [Import Selected]   │
└──────────────────────────────────────────────────────────┘
```

### 3.3: Connection Form (Manual / Edit)

```
┌──────────────────────────────────────────────────────────┐
│  New Connection                                     [✕]  │
│                                                          │
│  Connection Type:                                        │
│  ┌────┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐     │
│  │ PG │ │ My │ │ Mg │ │ Re │ │ ES │ │ S3 │ │More│     │
│  └────┘ └────┘ └────┘ └────┘ └────┘ └────┘ └────┘     │
│                                                          │
│  ── Or paste a connection URI ──────────────────────     │
│  │ postgres://user:pass@host:5432/db              │     │
│  ────────────────────────────────────────────────────     │
│                                                          │
│  Name:      [Primary Database                     ]      │
│  Host:      [db.example.com                       ]      │
│  Port:      [5432            ]                           │
│  Database:  [myapp_production                     ]      │
│  Username:  [app_user                             ]      │
│  Password:  [••••••••••••                      👁]      │
│                                                          │
│  ── Advanced ────────────────────────────────────        │
│                                                          │
│  ☑ SSL/TLS                                              │
│    Mode: [Require           ▼]                           │
│    CA Certificate: [Choose file...]                      │
│                                                          │
│  ☐ SSH Tunnel                                            │
│    SSH Host: [                                    ]      │
│    SSH User: [                                    ]      │
│    Auth:     [● Key file  ○ Password  ○ Agent    ]      │
│    Key file: [Choose file...]                            │
│                                                          │
│  ☐ Proxy                                                 │
│                                                          │
│  Tags: [primary] [+]                                     │
│                                                          │
│  [Cancel]       [Test Connection]       [Save]           │
└──────────────────────────────────────────────────────────┘
```

### 3.4: Query Editor View

```
┌──────────────────────────────────────────────────────────┐
│  Project B > Staging > PostgreSQL (primary)              │
│                                                          │
│  ┌─ Query ──────────────────────────────── [▶ Run] ──┐  │
│  │  SELECT u.id, u.email, u.name,                    │  │
│  │         COUNT(o.id) as order_count                │  │
│  │  FROM users u                                     │  │
│  │  LEFT JOIN orders o ON o.user_id = u.id           │  │
│  │  WHERE u.created_at > '2024-01-01'                │  │
│  │  GROUP BY u.id                                    │  │
│  │  ORDER BY order_count DESC                        │  │
│  │  LIMIT 100;                                       │  │
│  └───────────────────────────────────────────────────┘  │
│                                                          │
│  Results (247 rows · 34ms) [CSV] [JSON] [Copy]          │
│  ┌─────┬──────────────────┬────────────┬─────────────┐  │
│  │ id  │ email            │ name       │ order_count │  │
│  ├─────┼──────────────────┼────────────┼─────────────┤  │
│  │ 142 │ alice@example.co │ Alice Chen │ 847         │  │
│  │ 89  │ bob@example.com  │ Bob Smith  │ 623         │  │
│  │ 201 │ carol@test.io    │ Carol Wu   │ 512         │  │
│  │ ... │ ...              │ ...        │ ...         │  │
│  └─────┴──────────────────┴────────────┴─────────────┘  │
│                                                          │
│  ┌─ History ─────────────────────────────────────────┐  │
│  │ 14:32  SELECT * FROM users LIMIT 10          23ms │  │
│  │ 14:30  SHOW tables                            5ms │  │
│  │ 14:28  SELECT count(*) FROM orders           12ms │  │
│  └───────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────┘
```

### 3.5: Redis Browser View

```
┌──────────────────────────────────────────────────────────┐
│  Project B > Staging > Redis                             │
│                                                          │
│  Filter: [user:*                                    ] 🔍 │
│                                                          │
│  ┌─ Keys (1,247 matching) ───┬─ Value ──────────────┐   │
│  │                           │                       │   │
│  │  ● user:142       string  │  Key:  user:142       │   │
│  │  ● user:89        string  │  Type: string         │   │
│  │  ● user:201       string  │  TTL:  3600s          │   │
│  │  ○ user:142:sess  hash    │  Size: 245 bytes      │   │
│  │  ○ user:89:sess   hash    │                       │   │
│  │  ○ user:cache:*   set     │  Value:               │   │
│  │                           │  {                    │   │
│  │                           │    "name": "Alice",   │   │
│  │                           │    "email": "alice@.." │   │
│  │                           │    "role": "admin"    │   │
│  │                           │  }                    │   │
│  │                           │                       │   │
│  │                           │  [Edit] [Delete] [TTL]│   │
│  └───────────────────────────┴───────────────────────┘   │
│                                                          │
│  Server: Redis 7.2.4 · Memory: 124MB / 256MB            │
│  Keys: 45,892 · Connected clients: 12                    │
└──────────────────────────────────────────────────────────┘
```

### 3.6: S3 Browser View

```
┌──────────────────────────────────────────────────────────┐
│  Project B > Production > S3 (uploads)                   │
│                                                          │
│  Bucket: my-app-uploads                                  │
│  Path: /uploads/2024/03/                                 │
│                                                          │
│  ┌─ Objects ─────────────────────────────────────────┐   │
│  │  📁 ../                                            │   │
│  │  📁 images/                    --     2024-03-14   │   │
│  │  📁 documents/                 --     2024-03-13   │   │
│  │  📄 report.pdf              2.4 MB   2024-03-14   │   │
│  │  🖼 avatar-142.jpg         124 KB   2024-03-14    │   │
│  │  📄 backup.sql.gz          45 MB    2024-03-13    │   │
│  └───────────────────────────────────────────────────┘   │
│                                                          │
│  [Upload] [Download] [Pre-signed URL] [Delete]           │
│                                                          │
│  Bucket info: 1,247 objects · 2.3 GB total               │
└──────────────────────────────────────────────────────────┘
```

### 3.7: Command Palette (Cmd+K)

```
┌──────────────────────────────────────────────────────────┐
│  ┌────────────────────────────────────────────────────┐  │
│  │ 🔍  Type to search...                              │  │
│  └────────────────────────────────────────────────────┘  │
│                                                          │
│  Recent                                                  │
│  ├─ Project B > Staging > PostgreSQL                     │
│  ├─ Wordpress > Production > MySQL                       │
│  └─ Project C > Local > Redis                            │
│                                                          │
│  Actions                                                 │
│  ├─ New Project                          Cmd+Shift+N     │
│  ├─ New Connection                       Cmd+N           │
│  ├─ Scan Directory                       Cmd+Shift+S     │
│  ├─ Import...                            Cmd+Shift+I     │
│  ├─ Export...                            Cmd+Shift+E     │
│  └─ Settings                             Cmd+,           │
│                                                          │
└──────────────────────────────────────────────────────────┘
```

### 3.8: Export Dialog

```
┌──────────────────────────────────────────────────────────┐
│  Export Configuration                               [✕]  │
│                                                          │
│  Format:                                                 │
│  ● DevBox Encrypted (.devbox)  — includes credentials    │
│  ○ JSON (.json)                — no credentials          │
│  ○ YAML (.yaml)               — no credentials          │
│  ○ Env files (.env)           — per environment          │
│                                                          │
│  Select projects:                                        │
│  ☑ Wordpress                                             │
│    ☑ local (2 connections)                               │
│    ☑ production (2 connections)                           │
│  ☑ Project B                                             │
│    ☑ local (4 connections)                               │
│    ☐ staging (4 connections)                             │
│    ☑ production (4 connections)                           │
│                                                          │
│  Options:                                                │
│  ☑ Include credentials (encrypted only)                  │
│  ☐ Include SSH keys                                      │
│  ☑ Include saved queries                                 │
│                                                          │
│  Encryption password:                                    │
│  [••••••••••••••••                                  ]    │
│  Confirm password:                                       │
│  [••••••••••••••••                                  ]    │
│                                                          │
│  [Cancel]                                    [Export]     │
└──────────────────────────────────────────────────────────┘
```

---

## 4. Interaction Patterns

### 4.1: Drag & Drop Zones

| Drop Target | Accepted Types | Action |
|-------------|---------------|--------|
| Application window (global) | `.env`, `.devbox`, `.json`, `.yaml`, directories | Open import/scan dialog |
| Project sidebar item | `.env` files | Add connections to that project |
| Environment tab | `.env` files | Add connections to that environment |
| Connection list area | Connection URI text | Create new connection |

### 4.2: Clipboard Handling

When user presses `Cmd/Ctrl + V` in the connection list context:
1. Read clipboard content.
2. Attempt to parse as connection URI → open pre-filled connection form.
3. Attempt to parse as `.env` content → open scan results dialog.
4. Attempt to parse as JSON config → open import preview.
5. If unrecognized → show "Could not detect connection information from clipboard content."

### 4.3: Context Menus (Right-Click)

**On Project:**
- Open in Finder / Explorer
- Scan Directory
- Add Environment
- Export Project
- Duplicate Project
- Delete Project

**On Environment:**
- Add Connection
- Paste Connection
- Clone Environment
- Delete Environment

**On Connection:**
- Test Connection
- Open Terminal
- Open Query Editor
- Copy Connection URI
- Duplicate to...
- Edit
- Delete

### 4.4: Production Safety

When user interacts with a production environment:
- Environment tab has a red underline/border.
- A subtle "PRODUCTION" badge is visible at all times.
- Destructive queries (DROP, DELETE, TRUNCATE, ALTER) show a confirmation dialog with the text: *"You are about to execute a destructive query on a PRODUCTION database. Type the database name to confirm."*
- Connection card shows a small shield icon indicating production.

---

## 5. Color System

### Environment Colors (Default)

| Environment | Color | Hex | Usage |
|-------------|-------|-----|-------|
| Local | Green | `#22c55e` | Tab, badge, connection card border |
| Development | Blue | `#3b82f6` | Tab, badge, connection card border |
| Staging | Amber | `#f59e0b` | Tab, badge, connection card border |
| Production | Red | `#ef4444` | Tab, badge, connection card border, warning accents |

### Connection Type Icons & Colors

| Type | Icon | Color |
|------|------|-------|
| PostgreSQL | Elephant | `#336791` |
| MySQL | Dolphin | `#4479A1` |
| MongoDB | Leaf | `#47A248` |
| Redis | Diamond | `#DC382D` |
| Elasticsearch | Search | `#FEC514` |
| S3 / R2 | Bucket | `#FF9900` |
| RabbitMQ | Rabbit | `#FF6600` |
| Kafka | Stream | `#231F20` |
| SQLite | File | `#003B57` |
| SMTP | Mail | `#4A90D9` |

---

## 6. Responsive Behavior

### Panel Sizing

| Viewport Width | Left Panel | Center Panel | Right Panel |
|---------------|------------|-------------|-------------|
| < 900px | Collapsed (icon only) | Full width | Overlay/bottom sheet |
| 900 - 1400px | 200px fixed | Flexible | 300px fixed |
| > 1400px | 240px fixed | Flexible | 400px fixed |

### Panel Resizing
- All panel dividers are draggable.
- Double-click divider to reset to default size.
- Panels can be collapsed by dragging to minimum width.
