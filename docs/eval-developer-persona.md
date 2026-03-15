# Developer Persona Evaluation: Full-Stack Developer Using DevBox Daily

**Evaluator perspective**: Senior full-stack developer managing 3-5 projects, each with local/staging/production environments running Postgres + Redis + S3 + RabbitMQ.

**Evaluation date**: 2026-03-15

---

## 1. First Launch & Project Setup

### Workflow: Zero to first connected project

**Steps analyzed**: Open app → see empty state → scan project directory → review detected connections → create project.

### Works Well

- **Empty state is excellent**. Four clear CTAs (Scan Directory, Paste Connection String, Create Manually, Import from File) with clean icons and descriptions. No confusion about what to do first. This is better than TablePlus (blank window with a tiny "+" button) and DBeaver (overwhelming "New Connection Wizard").
- **Directory scanning supports 7 parser types** (`.env`, `docker-compose.yml`, Rails `database.yml`, Django `settings.py`, Spring Boot, .NET `appsettings.json`, Cloudflare `wrangler.toml`). For a typical Node/Python project with `.env.local`, `.env.staging`, `.env.production`, this covers the common case perfectly.
- **Environment auto-detection from filenames** is smart — `.env.production` automatically maps to a "production" environment with red visual indicators.
- **Confidence scoring** on detected connections (high/medium/low) helps users decide which detections to trust.
- **Connection URI parsing** supports 24 URI schemes, covering all common services.
- **Gitignore-aware scanning** avoids `node_modules/`, `.git/`, `vendor/`, with a 1MB file size limit and max depth of 5 — sensible defaults that prevent runaway scans.
- **"Drop files anywhere to import"** hint at bottom of empty state teaches drag-and-drop capability immediately.

### Pain Points

- **No native directory picker in scan dialog**. The `ScanDialog.vue` has a text input for the directory path — users must type or paste the full path. Competitors all use OS-native folder pickers. This is a significant friction point, especially for a first-time user who doesn't know the exact path. The backend has `scan_directory` support, but the frontend doesn't use Tauri's `dialog.open()` API.
- **Sequential environment loading on home page**. `index.vue` loads environments in a `for` loop with `await` — with 5 projects, this creates a visible waterfall delay on first load. Should be `Promise.all()`.
- **No progress indication during scan**. `isScanning` shows a loading state, but for large projects, there's no file count or progress bar. A scan of a monorepo could take seconds with no feedback.
- **Scan results don't show which env variables were matched**. The `DetectedConnectionInfo` includes `source_key` but the `DetectedConnections.vue` component doesn't display it. A developer seeing "PostgreSQL — localhost:5432" needs to know it came from `DATABASE_URL` to verify correctness.
- **Project creation requires a separate step after scanning**. The scan dialog asks for a project name at import time, but if no project exists yet, the flow isn't clear — does it create one? The `ScanDialog.vue` creates connections directly without first ensuring a project/environment exists.

### Missing Features

- **No "scan current clipboard" on first launch**. Many developers copy connection strings from Slack/docs. The "Paste Connection String" button exists but navigates to `/?new-conn=1` which doesn't appear to be wired to anything (no route handler for this query param).
- **No onboarding tour or tooltips**. First-time users don't learn about Cmd+K, keyboard shortcuts, or the three-panel layout. DataGrip has an interactive tour; even TablePlus highlights shortcuts.
- **No "recently opened directories" memory**. If I scan `~/projects/my-app` today, I should see it suggested tomorrow. There's no history of scanned paths.

### Competitor Comparison

| Feature | DevBox | TablePlus | DBeaver | DataGrip |
|---------|--------|-----------|---------|----------|
| Auto-detect from .env | Yes | No | No | No |
| Time to first connection | ~3 clicks (scan) | ~5 clicks (manual) | ~8 clicks (wizard) | ~6 clicks |
| Directory scanning | Yes | No | No | No |
| Empty state guidance | Excellent | Minimal | Busy | Good |
| Native folder picker | No | N/A | Yes | Yes |

---

## 2. Daily Workflow

### Workflow: Open app → find project → switch to staging → run a query → check Redis keys → look at S3 bucket

### Works Well

- **Project-first navigation is the right mental model**. The left sidebar → environment tabs → connection list → detail panel maps exactly to how developers think: "I'm working on Project X, in staging, on the Postgres database." No competitor does this.
- **Environment tabs with color coding** (green/local, amber/staging, red/production) provide instant visual context. The production warning banner ("PRODUCTION environment — be careful with destructive operations") is a genuinely useful safety feature.
- **Cmd+K command palette** is well-implemented — fuzzy search across projects, recent items, and actions with keyboard shortcuts displayed. This is on par with VS Code's command palette.
- **Query editor uses Monaco** with proper SQL syntax highlighting, dark/light theme matching, and Cmd+Enter to execute. The production destructive query protection (requiring database name confirmation for DROP/DELETE/TRUNCATE) is excellent — better than any competitor.
- **Query results table** with CSV/JSON export, row count, duration, and "Show more" pagination is functional. NULL values are visually distinct (italicized).
- **Connection status indicators** (green check/red X/amber spinner) with latency display give instant feedback about connection health.

### Pain Points

- **Switching from query editor to Redis/S3 requires full navigation**. After running a Postgres query on `/connection/<id>`, checking Redis means pressing Back, selecting the Redis connection, then navigating to `/connection/<redis-id>`. That's 3+ clicks. Competitors like DataGrip keep multiple connection tabs open simultaneously.
- **No tabbed interface for multiple connections**. The spec (FR-9.4) calls for tabbed connections and detachable windows, but the implementation only has Query/Terminal tabs within a single connection. You can't have Postgres and Redis results side by side.
- **Redis browser view from the spec is not implemented**. The spec shows a beautiful key browser with pattern filtering, TTL display, and value preview (Section 3.5). The actual implementation routes Redis to the same generic query editor page — users must type raw Redis commands. This is a major gap for daily Redis usage. RedisInsight provides a far better experience here.
- **S3 browser view from the spec is not implemented**. Same issue — the spec shows bucket/object browsing with upload/download/pre-signed URLs (Section 3.6), but the actual implementation only offers the generic query interface. For daily S3 work, this makes DevBox unusable compared to the AWS console or Cyberduck.
- **No saved queries in the editor toolbar**. The backend supports saved queries (`SavedQuery` model, `create_saved_query` command), and `useQuery.ts` has `loadSavedQueries(projectId)`, but there's no UI to access them from within the query editor. A dropdown of saved queries per project would save significant time.
- **Connection detail panel is read-only**. On the project page, selecting a connection shows its config in a detail panel, but editing requires opening a modal. Inline editing would reduce friction.
- **No auto-reconnect**. If a connection drops (common with SSH tunnels or cloud databases that time out), there's no automatic retry. The user must manually test the connection again. The `ConnectionPool` has `is_alive()` but no reconnection strategy.
- **Query history panel takes 25% of vertical space**. On the connection page, history is always visible below results. On a laptop screen, this leaves minimal room for actual query results. It should be collapsible or in a sidebar tab.

### Click Count Analysis

| Action | Clicks | Ideal |
|--------|--------|-------|
| Open app → find project → open it | 1-2 (sidebar click or Cmd+K) | 1 |
| Switch to staging environment | 1 (tab click) or Cmd+2 | 1 |
| Run a query on Postgres | 2 (select connection, click Query) + type + Cmd+Enter | 1 + type + shortcut |
| Check Redis keys | 3 (back, select Redis, click Query) + type command | Too many — needs dedicated browser |
| Browse S3 bucket | 3 (back, select S3, click Query) + type command | Too many — needs dedicated browser |
| **Total for full workflow** | **~12 clicks + typing** | **~5 clicks** |

### Missing Features

- **Tabbed multi-connection view** — the single biggest daily productivity gap
- **Dedicated Redis key browser** — pattern filter, value preview, TTL management
- **Dedicated S3 file browser** — bucket listing, upload/download, pre-signed URLs
- **Query snippets/templates** — common queries like "show table sizes", "active connections", "slow queries"
- **Connection favorites/pinning** — quick access to most-used connections
- **Split-pane query comparison** — run same query against staging vs. production
- **Auto-complete for table/column names** — Monaco supports this but it's not wired to schema data
- **Notification when query completes** — for long-running queries, no system notification

---

## 3. Multi-Project Switching

### Workflow: With 5 projects open, switch contexts rapidly

### Works Well

- **Cmd+K command palette** is the fastest way to switch — type project name, press Enter. This is excellent and matches VS Code/Raycast UX patterns.
- **Sidebar project list** sorted by last-accessed time means the most recent project is always at the top.
- **Project cards on home page** show environment pills and connection counts, giving a quick overview before clicking in.

### Pain Points

- **No project-level keyboard shortcut** (e.g., Cmd+1 through Cmd+5 for top 5 projects). Cmd+1-9 switches environments within a project, but there's no shortcut to jump between projects.
- **Context is fully lost when switching projects**. If I'm looking at a query result in Project A and switch to Project B, returning to Project A doesn't restore the query editor state. No query text, no results, no selected connection. DataGrip preserves full session state per project.
- **Sidebar collapses to icon-only mode** (w-14) but collapsed state only shows a tooltip on hover — no project icon or color indicator to identify projects at a glance. TablePlus shows connection icons even when collapsed.
- **No "recent connections" global list**. The command palette shows recent projects but not recent connections. A "Recently used" section showing "Project A > staging > Postgres" would save clicks.
- **Loading delay when switching projects**. Each project switch triggers `loadEnvironments()` and then `loadConnections()` for the selected environment — two sequential API calls. With 5 projects, pre-loading all data on app start would be faster.

### Missing Features

- **Project workspaces/sessions** — save and restore the full state (open connections, queries, scroll positions) per project
- **Project color in sidebar icons** — when collapsed, show colored dots/bars for each project
- **Cmd+Tab-like project switcher** — quick overlay showing last 5 projects with single keystroke selection
- **Cross-project search** — find a connection by name across all projects (Cmd+K partially does this but doesn't search connections)

---

## 4. Query Editing

### Works Well

- **Monaco editor integration** is solid — syntax highlighting for SQL (Postgres/MySQL/SQLite) and JavaScript (MongoDB), dark/light theme sync, and proper font rendering.
- **Cmd+Enter to execute** is the expected shortcut (matches DataGrip, DBeaver, TablePlus).
- **Production destructive query protection** is better than competitors — requiring the database name to be typed prevents accidental DROP TABLE on production. DBeaver only shows a yes/no dialog.
- **Query history** records all executions with timing and status, making it easy to re-run previous queries.
- **Result export** to CSV/JSON with one click is practical.

### Pain Points

- **No auto-completion for table/column names**. Monaco supports CompletionItemProvider, but the implementation doesn't register one. After `SELECT ` the user gets generic SQL keyword completion at best. DataGrip's auto-completion with live schema introspection is the gold standard here, and DevBox has all the backend support (`list_tables`, `describe_table`) — it just needs to be wired up.
- **No multi-statement execution**. The query is sent as a single string to `execute_query`. Running `BEGIN; UPDATE ...; COMMIT;` won't work properly for most drivers. DataGrip handles this seamlessly.
- **No query formatting/beautification**. No way to auto-format a messy query. DataGrip and DBeaver both have Ctrl+Alt+L formatting.
- **No visual query builder**. Not expected in v1, but worth noting that DBeaver offers this.
- **No explain plan visualization**. Running `EXPLAIN ANALYZE` returns raw text. DataGrip and DBeaver visualize query plans as graphs.
- **Textarea fallback is jarring**. If Monaco fails to load, the fallback is a plain `<textarea>` with no syntax highlighting. This could happen on slower machines or with certain browser configurations.
- **Query editor height is fixed at 40%**. On a 13" laptop, this is about 4-5 lines of visible query text. The divider between editor, results, and history is not draggable in the current implementation (the spec says dividers should be draggable).
- **No saved query integration in editor**. Saved queries exist in the backend but there's no "Load saved query" button or dropdown in the query editor toolbar. Users can't organize and reuse queries without copy-pasting.
- **MongoDB queries require JSON format**. The MongoDB driver expects `{"find": "collection", "filter": {}, "limit": 10}` — this is non-obvious and undocumented in the UI. A developer expecting `db.users.find({})` will be confused.

### Missing Features

- **Schema-aware auto-completion** (table names, column names, functions)
- **Multi-cursor editing** (Monaco supports this, just needs enabling)
- **Query plan visualization** for EXPLAIN results
- **Saved query library** accessible from editor with project scope
- **Query diff** — compare results between environments
- **Parameter binding UI** — for parameterized queries with `$1` placeholders
- **Query execution history with full result caching** — ability to compare result sets over time
- **Keyboard shortcut for "Run selected text"** — execute only highlighted portion of multi-statement query

### Competitor Comparison

| Feature | DevBox | TablePlus | DBeaver | DataGrip |
|---------|--------|-----------|---------|----------|
| Syntax highlighting | Yes (Monaco) | Yes | Yes | Yes |
| Auto-complete (schema-aware) | No | Yes | Yes | Yes (best) |
| Query formatting | No | No | Yes | Yes |
| Explain plan viz | No | Yes (basic) | Yes | Yes (best) |
| Multi-statement | No | Yes | Yes | Yes |
| Saved queries | Backend only | Yes | Yes | Yes |
| Production safety | Best | No | No | No |
| Cross-env query diff | No | No | No | Partial |

---

## 5. Connection Management

### Workflow: Add a new connection, test it, edit config

### Works Well

- **Connection form is clean and well-organized**. Type selector as icon pills, standard fields (host/port/db/user/pass), collapsible Advanced section for SSL/SSH/Proxy. Better than DBeaver's multi-tab dialog.
- **12 connection types supported** — covers the full stack (Postgres, MySQL, SQLite, MongoDB, Redis, Elasticsearch, S3, RabbitMQ, Kafka, NATS, SMTP, Memcached). This breadth is DevBox's strongest differentiator.
- **Test Connection** provides latency measurement and server version — useful feedback.
- **SSL/TLS configuration** with mode selector (disable/require/verify-ca/verify-full) matches PostgreSQL conventions.
- **SSH tunnel support** with key/password/agent auth methods and jump host support is production-ready.
- **Credential storage in OS keychain** (macOS Keychain, Windows Credential Manager) is the right security approach.
- **Password field** with reveal toggle and auto-clipboard-clear (30s) is a nice security touch.
- **Connection URI parsing** from 24 URI schemes means pasting `postgres://user:pass@host:5432/db` auto-fills the form.
- **Tags support** (e.g., "primary", "read-replica") helps organize connections within an environment.

### Pain Points

- **URI paste field exists but doesn't auto-populate the form**. The `ConnectionForm.vue` has a "paste a connection URI" text field, but it's not wired to call `parse_connection_uri` and fill in host/port/db/user/pass. This is the most obvious missed integration — the backend fully supports it.
- **Test Connection only works in edit mode**. When creating a new connection, the Test button is disabled. Users should be able to test before saving. The reason is that `test_connection` requires a connection ID, but this could be solved with a temporary test-by-config endpoint.
- **No bulk connection creation**. When setting up a new project with 4 services (Postgres + Redis + S3 + RabbitMQ) across 3 environments, that's 12 connections to create manually. The scan feature helps, but manual setup requires 12 separate form submissions.
- **No connection cloning across environments**. The spec (FR-3.6) calls for duplicating connections to different environments, but there's no "Clone to staging" action in the UI. This is critical for the common case: same Redis, different host per environment.
- **Editing a connection opens a full modal**. For quick changes (update a password, change a port), an inline edit would be faster.
- **No connection import from URL**. Cloud services like Supabase, Neon, and PlanetScale provide a connection string on their dashboards. A "Paste URL" quick action (beyond the form field) would streamline this.
- **Proxy configuration is incomplete**. The `ConnectionForm.vue` has proxy UI structure but the form fields aren't implemented. The backend models support it (`proxy_config`), but the frontend doesn't expose it.

### Missing Features

- **"Test before save"** — test connection with current form values without saving first
- **Connection cloning** — duplicate to same or different environment
- **Bulk operations** — delete multiple connections, move connections between environments
- **Connection templates** — pre-configured templates for common cloud services (Supabase, Neon, PlanetScale, Upstash)
- **Connection string builder** — reverse of parsing: show the URI for the current config (useful for sharing)
- **Health check scheduling** — periodic connection tests (FR-3.7 specifies this, not implemented)
- **Connection groups within environment** — group related connections (e.g., "Database cluster" containing primary + read-replica)

---

## 6. Keyboard-Driven Workflow

### Works Well

- **Comprehensive shortcut set** covers the main actions:
  - `Cmd+K`: Command palette (global search)
  - `Cmd+N`: New connection
  - `Cmd+Shift+N`: New project
  - `Cmd+Shift+S`: Scan directory
  - `Cmd+Shift+I`: Import
  - `Cmd+Shift+E`: Export
  - `Cmd+,`: Settings
  - `Cmd+1-9`: Switch environments
  - `Cmd+Enter`: Execute query
  - `Cmd+W`: Back/close
  - `Cmd+T`: Toggle query/terminal
- **Command palette** shows shortcuts next to each action, teaching users the keyboard workflow.
- **Shortcut system** is well-architected in `useKeyboard.ts` — supports meta/ctrl/shift modifiers, prevents default browser behavior, and cleans up on unmount.

### Pain Points

- **No way to navigate connections with keyboard**. After Cmd+1-9 switches environments, there's no arrow key navigation through the connection list or shortcut to select a specific connection. The user must reach for the mouse.
- **No shortcut to focus the query editor**. When on the connection page, there's no `Cmd+L` or `Cmd+E` to jump to the editor area.
- **No shortcut to switch between query results, history, and editor panels**.
- **No shortcut to copy connection string**. The context menu has "Copy URI" but no keyboard equivalent.
- **Cmd+W goes to browser back**, not "close current panel" — this can navigate out of the app unexpectedly in a browser-wrapped context.
- **No keyboard shortcut discovery screen**. DBeaver and DataGrip have a "Keymap" settings panel showing all shortcuts. DevBox relies on users reading the spec or discovering shortcuts in the command palette.
- **No customizable shortcuts**. Power users expect to rebind keys (DataGrip's keymap system).
- **No Vim mode for query editor**. Monaco supports Vim keybindings via extension — power users would appreciate this.

### Can a Power User Avoid the Mouse Entirely?

**Partially**. The workflow would be:
1. `Cmd+K` → type project name → Enter (opens project) ✅
2. `Cmd+2` → switch to staging ✅
3. ??? → no way to select a connection without mouse ❌
4. ??? → no way to open query editor without mouse ❌
5. Type query → `Cmd+Enter` to execute ✅
6. ??? → no way to navigate results without mouse ❌

**Verdict**: About 50% keyboard-navigable. The critical gap is connection selection and navigation within the project page.

### Missing Features

- **Arrow key navigation** in connection list with Enter to select
- **Tab/Shift+Tab cycling** between panels (sidebar → connections → detail/query)
- **Cmd+J/Cmd+Shift+J** to cycle through connections
- **Cmd+L** to focus query editor
- **Shortcut reference panel** in settings
- **Customizable key bindings**
- **Vim/Emacs mode** for query editor

---

## 7. Team Onboarding

### Workflow: Export config → share with new team member → import

### Works Well

- **Four export formats** (DevBox encrypted, JSON, YAML, .env) cover different use cases — encrypted for full config sharing, plain formats for documentation/version control.
- **Granular export selection** — choose specific projects, environments, and options (credentials, SSH keys, saved queries). This is more flexible than any competitor.
- **DevBox encrypted format** uses AES-256-GCM with Argon2id key derivation — proper cryptographic choices for credential-included exports.
- **Import preview** before applying changes prevents surprises.
- **Drag-and-drop import** of `.devbox`, `.json`, `.env` files works from the global drop zone.
- **Import from competitor formats** (TablePlus, DBeaver — best-effort) is a thoughtful onboarding feature.

### Pain Points

- **No "Export for team" one-click action**. The common case is "export this project's staging+production config without credentials so a new developer can import and just add their own passwords." This requires navigating Export → selecting format → unchecking credentials → selecting project → selecting environments. A "Share Project" action with sensible defaults would be faster.
- **YAML export uses a custom JSON-to-YAML converter** (`jsonToYaml()` in `useImportExport.ts`), not a library. This could produce incorrect YAML for edge cases (multiline strings, special characters, nested arrays).
- **No export to Git-friendly format**. Teams using version control for connection configs (like a `devbox.json` in the repo) would benefit from a deterministic, diff-friendly export format.
- **Password field in export dialog has no strength indicator**. Users might use weak passwords for encrypted exports.
- **No import conflict resolution UI**. The spec mentions merge conflict handling (FR-8.4), but the frontend import flow doesn't show a conflict resolution dialog when project/environment names clash.
- **No shared team vault**. For ongoing team collaboration (not just one-time export), a shared configuration source (Git repo, cloud sync) would be valuable. This is a v2 feature but worth noting.

### Missing Features

- **"Share Project" quick action** with sensible defaults
- **Export to clipboard** — copy JSON config to clipboard for quick Slack sharing
- **Import from URL** — paste a URL to a hosted config file
- **QR code for connection strings** — for mobile or quick sharing
- **Git-based team sync** — watch a config file in the repo for changes
- **Conflict resolution UI** during import

---

## 8. Error Recovery

### Works Well

- **Toast notifications** for all CRUD operations (create/update/delete success and failure) provide immediate feedback.
- **Connection test results** show success with latency or failure with error message. The `ConnectionTestResult` struct includes `error: Option<String>`.
- **Production destructive query protection** prevents the most catastrophic errors.
- **Delete confirmation modals** for projects, environments, and connections prevent accidental data loss.
- **Query history records failures** — failed queries are saved with error status, so users can see what went wrong and when.

### Pain Points

- **Connection failure messages are generic**. When `test_connection` fails, the error is mapped to `DriverError::ConnectionFailed(String)`, but the string often loses context. A failed Postgres connection might show "connection refused" without specifying whether it's a network issue, auth failure, or SSL problem. The backend drivers don't distinguish between these failure modes consistently.
- **No retry mechanism**. When a connection test fails, there's no "Retry" button — the user must click "Test" again. For transient network issues, an automatic retry with exponential backoff would help.
- **SSH tunnel failures are opaque**. The tunnel system has status tracking (Disconnected/Connecting/Connected/Reconnecting/Failed), but the frontend only shows a network icon — no detailed tunnel status or error message.
- **No connection diagnostics**. When a connection fails, there's no "Diagnose" action that checks DNS resolution, port accessibility, SSL handshake, and auth in sequence. DataGrip's "Test Connection" provides step-by-step diagnostic output.
- **Silent failures in some operations**. `loadHistory` and `loadSavedQueries` fail silently (no toast, no error state). If the database is corrupted or locked, these operations return empty arrays without any indication of failure.
- **No undo for deletions**. Deleting a project/environment/connection is permanent. No trash/recycle bin, no undo period. One accidental confirmation and all config is gone.
- **Query timeout is not configurable per-query**. The settings have a global `defaultConnectionTimeout`, but there's no way to set a timeout for a specific long-running query. If a query hangs, the only option is to close the connection page.
- **No error log viewer**. The backend uses `tracing` for logging, but there's no in-app log viewer. When something goes wrong, users can't inspect logs without finding the Tauri log files on disk.

### Missing Features

- **Step-by-step connection diagnostics** (DNS → port → SSL → auth)
- **Automatic retry with backoff** for transient failures
- **Undo/trash for deletions** with configurable retention
- **In-app error log viewer** with filtering by severity
- **SSH tunnel status panel** with reconnection controls
- **Query cancellation** — abort a running query
- **Connection health dashboard** — overview of all connection statuses across projects
- **Crash recovery** — restore last session state after unexpected quit

---

## Summary: Overall Assessment

### Strengths (What makes DevBox compelling)

1. **Project-first mental model** is the killer feature. No competitor organizes connections by Project > Environment > Connection. This alone justifies using DevBox over juggling TablePlus + RedisInsight + AWS Console.
2. **Auto-detection from .env files** with 7 parser types is genuinely novel and saves significant setup time.
3. **Production safety features** (red environment indicators, destructive query confirmation) are best-in-class.
4. **Breadth of connection types** (12 drivers) in a single app is unmatched by any single competitor.
5. **Encrypted export/import** with proper crypto (AES-256-GCM + Argon2id) is the right approach for team sharing.
6. **Command palette** (Cmd+K) is well-implemented and feels native.

### Critical Gaps (Blocking daily use)

1. **No dedicated Redis/S3/RabbitMQ browsers**. These services need custom UIs, not a generic query editor. This is the single biggest blocker for daily use — developers will still open RedisInsight and the AWS Console alongside DevBox.
2. **No multi-connection tabs**. Can't view Postgres results and Redis keys simultaneously. This makes cross-service debugging (the primary use case) painful.
3. **URI paste doesn't auto-fill the form**. The most common way developers share connections (copy-paste a URI) doesn't work despite backend support.
4. **No schema-aware auto-completion** in the query editor. For daily SQL work, this is table stakes.
5. **Terminal is a stub**. The embedded terminal shows "coming in full release" — no CLI access to psql, redis-cli, etc.

### Priority Improvements (Highest impact for daily-use developer)

| Priority | Improvement | Impact | Effort |
|----------|-------------|--------|--------|
| P0 | Dedicated Redis key browser (pattern filter, value preview, TTL) | Eliminates need for RedisInsight | Medium |
| P0 | Dedicated S3 file browser (bucket list, upload/download, pre-signed URLs) | Eliminates need for AWS Console | Medium |
| P0 | Wire URI paste to auto-fill connection form | Removes biggest setup friction | Low |
| P0 | Multi-connection tabs | Enables cross-service workflows | High |
| P1 | Schema-aware auto-completion in query editor | Essential for daily SQL | Medium |
| P1 | Native directory picker in scan dialog | First-launch friction | Low |
| P1 | Test connection before saving (test-by-config) | Prevents save-test-delete cycle | Low |
| P1 | Keyboard navigation for connection list | Enables mouse-free workflow | Low |
| P1 | Connection cloning across environments | Common setup pattern | Low |
| P2 | Saved query library in editor toolbar | Daily productivity | Medium |
| P2 | Draggable panel dividers | Spec calls for it, not implemented | Medium |
| P2 | Auto-reconnect with backoff | Reliability for long sessions | Medium |
| P2 | Session state preservation per project | Multi-project efficiency | High |
| P3 | Query plan visualization | Nice-to-have for optimization work | Medium |
| P3 | Connection health dashboard | Overview for many connections | Medium |
| P3 | Vim mode for query editor | Power user feature | Low |

### Verdict

DevBox has a **strong foundation and a genuinely unique value proposition** (project-centric organization + .env scanning + broad connection support). The architecture is clean and extensible. However, it's currently a **"connection manager with a generic query tool"** rather than a **"unified development environment"** as envisioned.

For daily use across Postgres + Redis + S3 + RabbitMQ, a developer would currently use DevBox for Postgres queries (where it's competitive with TablePlus) but still need RedisInsight for Redis, AWS Console for S3, and the RabbitMQ management UI for queues. The dedicated service browsers specified in the UX spec (Sections 3.5, 3.6) are the bridge between "nice connection organizer" and "indispensable daily tool."

With the P0 improvements implemented, DevBox would be a compelling replacement for 3-4 separate tools. With P1 improvements, it would be competitive with DataGrip for database work while offering broader service coverage. That's a strong position in the market.
