# DevBox Implementation Plan

**Date**: 2026-03-15
**Based on**: Developer, DevOps/SRE, and Newcomer persona evaluations

---

## 1. Cross-Persona Synthesis

### Common Themes (Raised by 2+ Personas)

| Theme | Developer | DevOps | Newcomer | Severity |
|-------|-----------|--------|----------|----------|
| **Search/filter for connections** | Mentioned (Cmd+K) | Critical blocker | — | **Critical** |
| **Connection health monitoring is non-functional** | Auto-reconnect needed | Health monitor is stub-only | — | **Critical** |
| **No keyboard navigation in connection list** | 50% keyboard-navigable | — | — | **High** |
| **Missing tooltips & guidance** | No shortcut discovery | — | Sparse tooltips everywhere | **High** |
| **Connection test errors are unhelpful** | Generic error messages | — | Can't interpret ECONNREFUSED | **High** |
| **No bulk operations** | Bulk creation needed | Critical for 20+ connections | — | **High** |
| **URI paste doesn't auto-fill form** | P0 priority | — | — | **High** |
| **No native directory picker** | Significant friction | — | Expects browse button | **Medium** |
| **Import conflict resolution missing** | No merge UI | No merge strategy | — | **Medium** |
| **Tunnel reconnection not implemented** | Auto-reconnect needed | Silent failures | — | **High** |

### Unique Insights Per Persona

**Developer persona** surfaced:
- Dedicated Redis/S3 browsers are the #1 gap for daily use (still need RedisInsight + AWS Console)
- Multi-connection tabs are essential for cross-service debugging
- Schema-aware auto-completion is table stakes for query editing
- Session state (open queries, results) lost on project switch
- Sequential environment loading creates visible waterfall delay

**DevOps persona** surfaced:
- Read-only connection mode for production safety
- Audit logs are local-only — SOC2/HIPAA compliance impossible
- No external secret manager integration (Vault, AWS Secrets Manager)
- Credential rotation across shared passwords is painful (no shared credentials)
- Known hosts file has race condition on concurrent access

**Newcomer persona** surfaced:
- "DevBox" name and tagline don't explain what the app does
- Project > Environment > Connection hierarchy is confusing without explanation
- No onboarding tour or sample data to explore
- Color coding (environment safety levels) is never explained
- Empty states lack context about supported database types

### Severity Assessment

- **Critical (blocks core use)**: Search/filter, health monitoring, tunnel reconnection
- **High (significant friction)**: URI auto-fill, keyboard navigation, error messages, tooltips
- **Medium (meaningful improvement)**: Directory picker, onboarding, bulk ops, import conflicts
- **Low (polish)**: Color legends, export improvements, vim mode

---

## 2. Prioritized Improvements

### P0 — Must-Have (Blocking Basic Usability)

```
## [P0] Implement Connection Search & Filtering
**Problem**: DevOps can't find connections during incidents (20+ connections). Search button is a placeholder (`@click="() {}"`).
**Solution**: Wire up the existing search button with full-text search across connection name, host, tags, and type. Add Cmd+K integration for connection-level search.
**Backend scope**: Add `search_connections` command in `commands/connection.rs` that queries across name, host, tags, connection_type fields.
**Frontend scope**: `components/connection/ConnectionList.vue` — implement search input filtering. `composables/useConnection.ts` — add search state.
**Effort**: Quick Win
```

```
## [P0] Wire URI Paste to Auto-Fill Connection Form
**Problem**: Developer pastes a connection URI but the form doesn't auto-populate despite full backend support (`parse_connection_uri` command exists).
**Solution**: In ConnectionForm.vue, when the URI field changes, call `parse_connection_uri` via Tauri IPC and populate all form fields from the result.
**Backend scope**: None — `parse_connection_uri` already exists in `commands/scan.rs`.
**Frontend scope**: `components/connection/ConnectionForm.vue` — add watcher on URI field, call parse command, map result to form fields.
**Effort**: Quick Win
```

```
## [P0] Implement Tunnel Reconnection Logic
**Problem**: DevOps reports tunnels die silently. Health monitor infrastructure exists (keepalive timers, backoff calculation, retry counters) but is stub-only — logs events and does nothing.
**Solution**: Implement the reconnection logic in the existing health monitor. Send SSH keepalive packets, detect failures, trigger reconnection with exponential backoff, update TunnelStatus to reflect reality.
**Backend scope**: `src-tauri/src/tunnel/health.rs` — implement actual keepalive sends and reconnection. `tunnel/manager.rs` — add reconnect method. Update `TunnelStatus` on state changes.
**Frontend scope**: None initially (status already displayed, just never updates).
**Effort**: Medium
```

```
## [P0] Fix Connection Health Monitoring
**Problem**: All 3 personas note connection status is unreliable. `TunnelStatus` never updates after creation. No periodic health checks. Health monitor only logs debug messages.
**Solution**: Implement periodic background health checks. Update connection/tunnel status in real-time. Send desktop notifications on failures.
**Backend scope**: `services/connection_pool.rs` — add periodic `is_alive()` checks. New `health_service.rs` — background task running health checks at configurable intervals. Emit Tauri events for status changes.
**Frontend scope**: Listen for Tauri health events, update connection status indicators in real-time. Add notification permission request.
**Effort**: Medium
```

### P1 — Should-Have (Significant UX Improvement)

```
## [P1] Add Keyboard Navigation for Connection List
**Problem**: Developer reports only 50% keyboard-navigable. No arrow key navigation in connections, no shortcut to focus query editor.
**Solution**: Add arrow key navigation in connection list (Up/Down to move, Enter to select). Add Cmd+L to focus query editor. Add Tab cycling between panels.
**Backend scope**: None
**Frontend scope**: `components/connection/ConnectionList.vue` — add keyboard event handlers. `composables/useKeyboard.ts` — register new shortcuts. `pages/project/[id].vue` — panel focus management.
**Effort**: Quick Win
```

```
## [P1] Improve Connection Test Error Messages
**Problem**: Developer and Newcomer both report generic/unhelpful error messages. "connection refused" without context.
**Solution**: Implement step-by-step connection diagnostics: DNS resolution → port reachability → SSL/TLS handshake → authentication. Show which step failed with actionable hints.
**Backend scope**: `commands/connection.rs` — new `diagnose_connection` command that runs checks sequentially and returns structured results. Enhance error types in `drivers/traits.rs` to distinguish DNS/network/auth/SSL failures.
**Frontend scope**: `components/connection/ConnectionStatus.vue` — show diagnostic steps with pass/fail indicators. Add troubleshooting hints below error messages.
**Effort**: Medium
```

```
## [P1] Add Native Directory Picker to Scan Dialog
**Problem**: Developer and Newcomer both note the scan dialog requires typing a full filesystem path — no OS-native folder picker despite Tauri's `dialog.open()` API being available.
**Solution**: Add a "Browse" button next to the path text input that opens Tauri's native directory picker dialog.
**Backend scope**: None — Tauri's dialog API is built-in.
**Frontend scope**: `components/scanner/ScanDialog.vue` — add browse button, call `@tauri-apps/plugin-dialog` `open()` with `directory: true`.
**Effort**: Quick Win
```

```
## [P1] Add Tooltips & Contextual Help Throughout UI
**Problem**: Newcomer reports sparse tooltips. No explanation of environment colors, PROD badge, status indicators, or keyboard shortcuts.
**Solution**: Systematic tooltip pass across the UI. Add info icons next to terminology (Environment, Confidence, SSL modes). Add keyboard shortcut hints on welcome screen. Add placeholder in query editor.
**Backend scope**: None
**Frontend scope**: Multiple components — `ConnectionStatus.vue` (status tooltips), `EnvironmentTabs.vue` (color explanation), query editor (placeholder text), welcome screen (Cmd+K hint), PROD badge (tooltip). Create reusable `InfoTooltip.vue` component.
**Effort**: Quick Win
```

```
## [P1] Clarify Welcome Screen Value Proposition
**Problem**: Newcomer reports "DevBox" name is unclear, tagline "Manage all your project connections" is vague, no mention of supported databases.
**Solution**: Add subtitle "Database connections for PostgreSQL, MySQL, MongoDB, Redis, and 8 more" below tagline. Add supported database type icons. Add "Tip: Press Cmd+K to search anything" hint.
**Backend scope**: None
**Frontend scope**: `pages/index.vue` — enhance welcome screen content. Add database type icon row.
**Effort**: Quick Win
```

```
## [P1] Test Connection Before Saving
**Problem**: Developer reports Test button is disabled during new connection creation. Must save first, test, then delete if wrong.
**Solution**: Add a `test_connection_config` command that accepts connection config directly (not by ID) and tests connectivity.
**Backend scope**: `commands/connection.rs` — new `test_connection_config` command that creates a temporary driver instance from provided config, tests it, and returns result without persisting.
**Frontend scope**: `components/connection/ConnectionForm.vue` — enable Test button during creation, call new command with current form values.
**Effort**: Quick Win
```

```
## [P1] Add Connection Cloning Across Environments
**Problem**: Developer notes no "Clone to staging" action. Setting up same service across 3 environments means 3 manual form fills.
**Solution**: Add "Clone to..." context menu action on connection cards. Show environment picker, pre-fill form with cloned config (user changes host/credentials).
**Backend scope**: `commands/connection.rs` — new `clone_connection` command that duplicates a connection to a target environment.
**Frontend scope**: Connection context menu — add "Clone to..." option. `ConnectionForm.vue` — accept pre-filled data from clone source.
**Effort**: Quick Win
```

```
## [P1] Add Read-Only Connection Mode
**Problem**: DevOps needs to investigate production during incidents without risking accidental writes. No way to enforce read-only.
**Solution**: Add a "Read-Only" toggle on connection config. When enabled, intercept all queries and reject any that aren't SELECT/SHOW/DESCRIBE/EXPLAIN. Show a lock icon on the connection card.
**Backend scope**: `models/connection.rs` — add `read_only: bool` field. `commands/query.rs` — check read_only before execution, reject write queries with clear error.
**Frontend scope**: `ConnectionForm.vue` — add Read-Only toggle. `ConnectionCard.vue` — show lock icon. Query editor — show "Read-Only" indicator.
**Effort**: Quick Win
```

```
## [P1] Implement Quick Connect Flow
**Problem**: Newcomer reports 3 dialogs needed (project → environment → connection) just to connect to a database. Too much friction for first-time use.
**Solution**: Add a "Quick Connect" button on welcome screen. Paste a connection string or fill minimal fields. Auto-create a "Default" project and "Default" environment behind the scenes. Let users organize later.
**Backend scope**: `commands/connection.rs` — new `quick_connect` command that creates project + environment + connection in one transaction if none exist.
**Frontend scope**: New `components/connection/QuickConnectDialog.vue` — minimal form (URI paste or type + host + port + credentials). Wire to welcome screen.
**Effort**: Medium
```

### P2 — Nice-to-Have (Polish)

```
## [P2] Add Getting Started Checklist
**Problem**: Newcomer has no onboarding guidance after creating first project. No sense of progress or next steps.
**Solution**: Dismissible checklist banner after first project creation: ✓ Create project → Add environment → Add connection → Test connection → Run first query. Show success celebration on first successful connection test.
**Backend scope**: `commands/settings.rs` — track onboarding_completed flag.
**Frontend scope**: New `components/onboarding/GettingStartedChecklist.vue`. Wire to project page. Track completion state in settings.
**Effort**: Medium
```

```
## [P2] Add Saved Query Library to Editor Toolbar
**Problem**: Developer notes saved queries exist in backend but no UI to access them from query editor.
**Solution**: Add a "Saved Queries" dropdown button in the query editor toolbar. Show project-scoped saved queries. Allow save current query, load saved query, and delete.
**Backend scope**: None — `create_saved_query`, `list_saved_queries`, `delete_saved_query` commands already exist.
**Frontend scope**: `components/query/QueryEditor.vue` — add saved query dropdown. `composables/useQuery.ts` — wire up saved query CRUD.
**Effort**: Quick Win
```

```
## [P2] Parallel Environment Loading
**Problem**: Developer reports sequential `await` in loop for loading environments causes visible waterfall delay with 5 projects.
**Solution**: Change to `Promise.all()` for parallel loading.
**Backend scope**: None
**Frontend scope**: `pages/index.vue` — refactor environment loading to use `Promise.all()`.
**Effort**: Quick Win
```

```
## [P2] Add Collapsible Query History Panel
**Problem**: Developer reports query history takes 25% of vertical space, leaving minimal room for results on laptop screens.
**Solution**: Make query history panel collapsible with a toggle button. Remember collapsed state in settings.
**Backend scope**: None
**Frontend scope**: `pages/connection/[id].vue` — add collapse toggle for history panel. Persist state via `useSettings`.
**Effort**: Quick Win
```

```
## [P2] Add Connection Favorites / Pinning
**Problem**: Developer and DevOps both need quick access to most-used connections.
**Solution**: Add a star/pin icon on connection cards. Show pinned connections at top of list. Persist pin state.
**Backend scope**: `models/connection.rs` — add `pinned: bool` field. Update repository.
**Frontend scope**: `ConnectionCard.vue` — add pin icon. `ConnectionList.vue` — sort pinned to top.
**Effort**: Quick Win
```

```
## [P2] Add Accessibility Improvements
**Problem**: Newcomer reports no aria-labels on status indicators, no visible focus rings, color-only indicators.
**Solution**: Add aria-labels to all icon-only buttons and status indicators. Add focus-visible ring styles. Add text labels alongside color indicators for screen readers.
**Backend scope**: None
**Frontend scope**: Multiple components — systematic pass for aria-labels, focus styles, and screen reader text.
**Effort**: Quick Win
```

```
## [P2] Improve Empty State Content
**Problem**: Newcomer reports empty states lack context about supported databases. Connection empty state just says "No connections yet."
**Solution**: Enhance empty states with supported database types, quick action suggestions, and ghost/preview cards showing what populated state looks like.
**Backend scope**: None
**Frontend scope**: `ConnectionList.vue` empty state, `QueryResults.vue` empty state — add database type icons and contextual help text.
**Effort**: Quick Win
```

---

## 3. New Feature Designs

### Feature: Quick Connect (P1)

**Description**: One-step connection flow that skips the Project > Environment hierarchy for first-time users.

**User Story**: As a newcomer, I want to paste a connection string and immediately test/use it, without understanding projects and environments.

**UI Wireframe**:
```
┌──────────────────────────────────────────────┐
│  Quick Connect                           [X] │
│                                              │
│  Paste a connection URI:                     │
│  ┌──────────────────────────────────────────┐│
│  │ postgres://user:pass@host:5432/mydb      ││
│  └──────────────────────────────────────────┘│
│                                              │
│  ── or fill in manually ──                   │
│                                              │
│  Type:  [PostgreSQL ▾]                       │
│  Host:  [____________]  Port: [5432]         │
│  Database: [__________]                      │
│  Username: [__________]                      │
│  Password: [__________]                      │
│                                              │
│  [Test Connection]        [Connect & Save]   │
└──────────────────────────────────────────────┘
```

**Backend API**: New `quick_connect` Tauri command:
- Input: connection config (same as `CreateConnection` but without project/environment IDs)
- Logic: Find or create "Quick Connections" project + "Default" environment, then create connection
- Output: Connection ID + project ID for navigation

**Frontend Components**:
- `components/connection/QuickConnectDialog.vue` — the dialog above
- Modify `pages/index.vue` — add Quick Connect card to welcome screen

**Implementation Notes**: Reuse existing `ConnectionForm` fields as sub-components. Auto-fill from URI paste using existing `parse_connection_uri`.

---

### Feature: Connection Search & Cmd+K Enhancement (P0)

**Description**: Full-text search across connections within a project, plus Cmd+K searching connections globally.

**User Story**: As a DevOps engineer during an incident, I want to type part of a connection name and instantly find it across 20+ connections.

**UI Wireframe**:
```
Sidebar search (within project):
┌─────────────────────────────┐
│ 🔍 Search connections...    │
│ [prod-analytics____________]│
├─────────────────────────────┤
│ ● prod-analytics-primary    │
│ ● prod-analytics-replica    │
└─────────────────────────────┘

Cmd+K overlay (global):
┌──────────────────────────────────────────┐
│ > prod redis                             │
├──────────────────────────────────────────┤
│ 🔴 Project Alpha > prod > Redis Cache    │
│ 🔴 Project Beta > prod > Redis Sessions  │
│ 📁 Open Project Alpha          Cmd+1     │
└──────────────────────────────────────────┘
```

**Backend API**: New `search_connections` command:
- Input: `query: String, project_id: Option<String>`
- Logic: SQL LIKE search across connection name, host, tags, connection_type
- Output: `Vec<Connection>` with project/environment info for display

**Frontend Components**:
- Modify `components/connection/ConnectionList.vue` — wire up existing search input
- Modify `components/layout/CommandPalette.vue` — add connection results to search

**Implementation Notes**: Client-side filtering is sufficient for <100 connections. Use fuzzy matching (already in Cmd+K palette). Backend search only needed for cross-project Cmd+K.

---

### Feature: Connection Diagnostics (P1)

**Description**: Step-by-step connection troubleshooting that identifies exactly where a connection fails.

**User Story**: As a newcomer getting "connection refused," I want to know whether it's a DNS issue, port issue, or auth issue, with actionable fix suggestions.

**UI Wireframe**:
```
┌──────────────────────────────────────────┐
│  Connection Diagnostics                  │
│                                          │
│  ✅ DNS Resolution     host → 10.0.1.5  │
│  ✅ Port Reachable     5432 open         │
│  ✅ TLS Handshake      TLS 1.3          │
│  ❌ Authentication     Access denied     │
│                                          │
│  💡 Check your username and password.    │
│     The database server rejected the     │
│     credentials for user "admin".        │
│                                          │
│  [Retry]  [Edit Connection]  [Close]     │
└──────────────────────────────────────────┘
```

**Backend API**: New `diagnose_connection` Tauri command:
- Input: `connection_id: String`
- Logic: Run sequential checks (DNS lookup, TCP connect, TLS handshake, driver-specific auth), return results for each step
- Output: `Vec<DiagnosticStep { name, status, detail, hint }>`

**Frontend Components**:
- New `components/connection/ConnectionDiagnostics.vue`
- Modify `components/connection/ConnectionStatus.vue` — add "Diagnose" button on failure

**Implementation Notes**: Use `tokio::net::TcpStream::connect` for port check, `trust-dns-resolver` or `tokio::net::lookup_host` for DNS. Each step runs only if previous passed.

---

## 4. Trade-off Decisions

### What NOT to Implement

| Feature | Reason |
|---------|--------|
| **Dedicated Redis/S3/RabbitMQ browsers** | High effort, high value — but out of scope for this improvement cycle. These are entire sub-applications. Track as future epic. |
| **Multi-connection tabs** | Major architectural change to routing/layout. Requires rethinking page structure. Track as future epic alongside dedicated browsers. |
| **Schema-aware auto-completion** | Requires schema introspection per driver, CompletionItemProvider registration, caching. Medium-high effort. Future improvement. |
| **External secret manager integration** (Vault, AWS SM) | Each integration is a significant backend feature. Enterprise-tier feature for future. |
| **Audit log export / SIEM integration** | Important for compliance but not blocking core usability. Future enterprise feature. |
| **Session state preservation per project** | Complex state serialization/restoration. Future quality-of-life improvement. |
| **Interactive onboarding tour** | Requires a tour library (driver.js/shepherd.js) integration. The Getting Started checklist + tooltips cover 80% of the value at 20% of the effort. |
| **Credential groups / shared credentials** | Data model change + migration + UI. Important for DevOps but can be deferred. |
| **Sample/demo project** | Requires bundling mock data and fake connection endpoints. Tooltips + Quick Connect address the core onboarding friction more directly. |

### Over-Engineering to Avoid

- **Don't build a full RBAC system** for team sharing. Export/import with encryption is sufficient for v1.
- **Don't add Prometheus metrics export**. Desktop notification on failure is the right scope.
- **Don't implement virtual scrolling yet**. Search/filter reduces visible items enough for <100 connections.
- **Don't build a visual query builder**. Monaco with better completion is the right investment.
- **Don't add connection multiplexing/session reuse**. Simple reconnection is sufficient.

---

## 5. Implementation Order

### Phase 1: Backend Engineer (Task #5)

These improvements require Rust changes in `src-tauri/src/`:

| # | Improvement | Key Files |
|---|------------|-----------|
| 1 | **[P0] Search connections command** | `commands/connection.rs`, `db/repository.rs` |
| 2 | **[P0] Tunnel reconnection logic** | `tunnel/health.rs`, `tunnel/manager.rs` |
| 3 | **[P0] Health monitoring implementation** | New `services/health_service.rs`, `services/connection_pool.rs` |
| 4 | **[P1] Test connection by config** | `commands/connection.rs` |
| 5 | **[P1] Connection diagnostics command** | `commands/connection.rs`, new diagnostic module |
| 6 | **[P1] Clone connection command** | `commands/connection.rs`, `db/repository.rs` |
| 7 | **[P1] Read-only mode enforcement** | `models/connection.rs`, `commands/query.rs`, `db/migrations/` |
| 8 | **[P1] Quick connect command** | `commands/connection.rs` |
| 9 | **[P2] Connection pinned field** | `models/connection.rs`, `db/repository.rs`, `db/migrations/` |

### Phase 2: Frontend Engineer (Task #6)

These improvements are frontend-only (Vue/Nuxt in `app/`):

| # | Improvement | Key Files |
|---|------------|-----------|
| 1 | **[P0] Wire up connection search UI** | `components/connection/ConnectionList.vue` |
| 2 | **[P0] URI paste auto-fill** | `components/connection/ConnectionForm.vue` |
| 3 | **[P1] Keyboard navigation** | `ConnectionList.vue`, `useKeyboard.ts` |
| 4 | **[P1] Tooltips & contextual help** | Multiple components |
| 5 | **[P1] Welcome screen improvements** | `pages/index.vue` |
| 6 | **[P1] Native directory picker** | `components/scanner/ScanDialog.vue` |
| 7 | **[P2] Saved query library in editor** | `components/query/QueryEditor.vue` |
| 8 | **[P2] Parallel environment loading** | `pages/index.vue` |
| 9 | **[P2] Collapsible query history** | `pages/connection/[id].vue` |
| 10 | **[P2] Accessibility improvements** | Multiple components |
| 11 | **[P2] Empty state improvements** | Multiple components |

### Phase 3: Both (After Phases 1 & 2)

These require backend + frontend coordination:

| # | Improvement | Backend | Frontend |
|---|------------|---------|----------|
| 1 | **[P1] Connection diagnostics UI** | `diagnose_connection` cmd | `ConnectionDiagnostics.vue` |
| 2 | **[P1] Test before save UI** | `test_connection_config` cmd | `ConnectionForm.vue` |
| 3 | **[P1] Clone connection UI** | `clone_connection` cmd | Context menu + form |
| 4 | **[P1] Read-only mode UI** | DB migration + enforcement | Form toggle + icons |
| 5 | **[P1] Quick Connect dialog** | `quick_connect` cmd | `QuickConnectDialog.vue` |
| 6 | **[P2] Connection favorites** | DB migration + field | Pin icon + sorting |
| 7 | **[P2] Getting Started checklist** | Settings flag | Checklist component |

### Parallelization Strategy

Backend and Frontend can work **fully in parallel** on Phase 1 & 2. The backend engineer builds commands and the frontend engineer builds UI against the existing Tauri IPC interface — they connect in Phase 3.

**Backend should prioritize**: Search command (#1) and test-by-config (#4) first, as these unblock the most frontend work.

**Frontend should prioritize**: Search UI (#1) and URI auto-fill (#2) first, as these are the highest-impact P0 items that only need existing backend commands.
