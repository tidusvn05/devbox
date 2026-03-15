# Frontend Code Review Report

**Reviewer**: Frontend Review Agent
**Date**: 2026-03-15
**Scope**: All files in `app/` and `tests/`

---

## Executive Summary

The frontend is architecturally sound: a Nuxt 3 + NuxtUI 4 app with proper Composition API usage, singleton composable state management, and typed Tauri IPC wrappers. The code is clean and well-organized. However, there are **several critical bugs** (broken edit flow, stub test connection, inverted safety logic, wrong file path on drop), **significant missing features** compared to the spec (Redis/S3/Mongo browsers, most keyboard shortcuts, clipboard paste, responsive panels), and **type-safety issues** with untyped config fields and `unknown`-typed third-party instances.

---

## Findings

### CRITICAL

#### C1. ConnectionForm edit mode is broken — no `updateConnection` invoke
- **Files**: `app/composables/useTauri.ts`, `app/components/connection/ConnectionForm.vue:73-104`
- **Description**: `useTauri.ts` exposes `createConnection` but has **no `updateConnection` wrapper**. The Rust backend does not appear to have an `update_connection` command either. `ConnectionForm.vue`'s `onSubmit()` always calls `createConnection`, even in edit mode (`isEdit` is computed but never checked in `onSubmit`). Editing a connection will create a duplicate instead of updating.
- **Fix**: Add `updateConnection` to both Rust commands and `useTauri.ts`. In `onSubmit`, branch on `isEdit.value`.

#### C2. `confirmDestructive` has inverted logic (dead code, but dangerous if called)
- **File**: `app/composables/useQuery.ts:103-107`
- **Description**: `return !databaseName` means: if a database name IS provided, return `false` (block execution). If NO database name, return `true` (allow). This is backwards — it blocks safe queries and allows unsafe ones. Currently this function is bypassed (the component handles confirmation directly), but if anyone calls it, destructive queries would be silently allowed in the dangerous case.
- **Fix**: Remove this dead code or implement it properly with a UI confirmation dialog.

#### C3. ConnectionForm "Test Connection" button is a non-functional stub
- **File**: `app/components/connection/ConnectionForm.vue:106-113`
- **Description**: `onTest()` does not invoke the Tauri backend. It immediately sets `testResult = { success: true, message: 'Connection test would run here' }`. Users will believe their connection is working when it hasn't been tested.
- **Fix**: Save connection (or create temp config), call `tauri.testConnection()`, and display actual result.

#### C4. DropZone passes file name instead of full path to `scanFile`
- **File**: `app/components/shared/DropZone.vue:57`
- **Description**: `await scanFile(file.name)` passes just the filename (e.g., `.env.local`), not the full filesystem path. The Tauri `scan_file` command expects an absolute path. This will always fail at runtime.
- **Fix**: Use `file.path` (available in Tauri's enhanced drag-and-drop) or use Tauri's file dialog to get the real path. Web `File` objects don't expose full paths for security reasons — this entire flow needs rethinking for Tauri.

#### C5. `useKeyboard.ts` `matchesShortcut` has dead variables and redundant logic
- **File**: `app/composables/useKeyboard.ts:15-25`
- **Description**: The function computes `metaOrCtrl`, `shift`, and `ctrl` local variables but then ignores them — the return statement uses separate inline expressions. The dead variables are misleading. Additionally, when `shortcut.meta` is false, the condition `(shortcut.meta ? (e.metaKey || e.ctrlKey) : true)` always passes, meaning any keypress with the right `key` will match shortcuts that don't require meta/ctrl. This could cause unintended shortcut triggers.
- **Fix**: Remove dead variables; fix logic to require exact modifier matching (no modifiers pressed when none specified).

---

### IMPORTANT

#### I1. Missing Redis Browser view (FR-5.1, UX spec 3.5)
- **Description**: The spec describes a key browser with pattern filter, value viewer, TTL display, edit/delete/TTL actions, and server info. None of this exists. The only connection interaction view is the SQL query editor.
- **Impact**: Redis connections have no useful interaction beyond test/connect.

#### I2. Missing S3 Browser view (FR-5.1, UX spec 3.6)
- **Description**: Spec describes bucket/object browsing, upload/download, pre-signed URLs, metadata viewer. Not implemented.

#### I3. Missing MongoDB viewer (FR-5.1)
- **Description**: FR-5.1 specifies collection browsing, document viewer, aggregation pipeline execution. Not implemented.

#### I4. Missing keyboard shortcuts (FR-9.3)
- **File**: `app/layouts/default.vue:21-26`, `app/composables/useKeyboard.ts`
- **Description**: Only 6 of 11 required shortcuts are registered. Missing:
  - `Cmd+N` — New connection
  - `Cmd+T` — New terminal tab
  - `Cmd+W` — Close current tab
  - `Cmd+1-9` — Switch environments
  - `Cmd+Shift+T` — Test current connection
  - `Cmd+S` — Save current query
  - `Cmd+Enter` — Execute query (only works inside Monaco editor, not globally)

#### I5. `config` field typed as `Record<string, unknown>` requires unsafe casts everywhere
- **Files**: `app/types/connection.ts:44`, used in `ConnectionCard.vue:101-104`, `project/[id].vue:75-79`, `connection/[id].vue:52`, `DetectedConnections.vue:49-51`
- **Description**: `Connection.config` is `Record<string, unknown>`, and every usage casts it to `Record<string, string>` with `as`. If values are numbers, booleans, or null, these casts silently produce wrong output (e.g., `port` would be a number, not a string).
- **Fix**: Define typed config interfaces per connection type (e.g., `PostgresConfig { host: string; port: number; database: string; ... }`), or at minimum use `Record<string, string | number | boolean | null>`.

#### I6. No `Cmd/Ctrl+V` clipboard paste handling (FR-4.5)
- **File**: `app/utils/clipboard.ts` (exists but unused)
- **Description**: The `detectPasteContent` utility is fully implemented and tested but **never wired into the UI**. FR-4.5 requires paste-to-create-connection behavior. The CommandPalette "Paste Connection String" action just navigates to `/?new-conn=1`.

#### I7. Export dialog missing YAML and env format support
- **File**: `app/components/import-export/ExportDialog.vue:31-44`
- **Description**: Format options include YAML and env, but `onExport()` only handles `devbox` and `json`. Selecting YAML or env does nothing.

#### I8. `connectionCounts` always returns 0 on index page
- **File**: `app/pages/index.vue:49-56`
- **Description**: The computed property sets `counts[projectId] = 0` for every project. The comment acknowledges it: "We don't have connection counts here without loading all connections". Project cards always show "0" connections badge.
- **Fix**: Either preload connection counts via a dedicated Tauri command, or load them lazily.

#### I9. `useProject.selectProject` doesn't switch environments for new project
- **File**: `app/composables/useProject.ts:120-126`
- **Description**: `if (envs?.length && !currentEnvironmentId.value)` — if `currentEnvironmentId` is already set from a previous project, switching projects won't update it to the new project's first environment. The detail panel will show stale connections.
- **Fix**: Always reset `currentEnvironmentId` when selecting a different project.

#### I10. ProjectCard context menu items are no-ops
- **File**: `app/components/project/ProjectCard.vue:24-25`
- **Description**: "Scan Directory" and "Export Project" have `onSelect: () => {}`. Users clicking these get no feedback and no action.

#### I11. Tunnel management commands not exposed to frontend
- **Files**: `src-tauri/src/commands/tunnel.rs` (has `start_tunnel`, `stop_tunnel`, `get_tunnel_status`, `list_tunnels`), `app/composables/useTauri.ts` (missing)
- **Description**: The Rust backend has tunnel management commands, but `useTauri.ts` has no wrappers for them. SSH tunnel UI in ConnectionForm can't actually start/manage tunnels.

#### I12. No native file/directory picker
- **Files**: `app/components/scanner/ScanDialog.vue`, `app/components/project/ProjectDialog.vue`
- **Description**: Directory/file paths are entered as text input. Tauri provides `@tauri-apps/plugin-dialog` for native file/directory pickers. Manual path entry is error-prone and non-standard for desktop apps.

#### I13. EmbeddedTerminal is non-functional
- **File**: `app/components/terminal/EmbeddedTerminal.vue:37-43`
- **Description**: Terminal renders xterm.js but doesn't connect to any PTY or shell. Shows "Terminal integration coming in full release." Users see a dead terminal with no input handling.

#### I14. `uses confirm()/prompt()` instead of styled modals
- **Files**: `app/pages/index.vue:41`, `app/pages/project/[id].vue:64`, `app/components/layout/Sidebar.vue:57`, `app/components/shared/DropZone.vue:43`
- **Description**: Multiple places use `window.confirm()` and `window.prompt()` for destructive action confirmation and password input. These are unstyled browser dialogs that don't match the app's design system and block the main thread.

#### I15. No responsive panel behavior (UX spec section 6)
- **Description**: The spec defines three viewport breakpoints with different panel sizing behavior. The sidebar has a manual collapse toggle but no automatic responsive behavior. No panel resizing or draggable dividers are implemented.

#### I16. Missing context menus per spec (UX spec 4.3)
- **Description**: Spec defines right-click context menus on Projects, Environments, and Connections with specific actions. The implementation uses `UDropdownMenu` triggered on left click (not right click). Missing actions: "Open in Finder", "Clone Environment", "Duplicate to...", etc.

#### I17. Query editor `queryText` initialized with invalid SQL
- **File**: `app/pages/connection/[id].vue:19`
- **Description**: `const queryText = ref('SELECT * FROM ;\n')` — the initial value is a syntax error (`FROM ;`). Should be empty or a valid template like `SELECT * FROM table_name LIMIT 100;`.

---

### NICE-TO-HAVE

#### N1. Duplicate connection metadata maintained in 3 places
- **Files**: `app/types/connection.ts:106-119` (`CONNECTION_TYPE_INFO`), `app/utils/connections.ts:63-97` (`getConnectionIcon`, `getConnectionColor`), `app/utils/connections.ts:45-61` (`getConnectionDisplayName`)
- **Description**: Icon, color, and display name data is duplicated across the type info constant and utility functions. Should use `CONNECTION_TYPE_INFO` as the single source of truth.

#### N2. Trivial wrapper composables add no value
- **Files**: `app/composables/useConnectionUtils.ts`, `app/composables/useEnvironmentUtils.ts`, `app/composables/useUtils.ts`
- **Description**: These composables just re-export functions from `~/utils/connections.ts`. With Nuxt auto-imports, components could import the utils directly. The wrapper adds an unnecessary layer.

#### N3. Missing ARIA attributes and roles for accessibility
- **Files**: `app/components/shared/CommandPalette.vue` (search input, result list), `app/components/layout/Sidebar.vue` (nav), `app/components/environment/EnvironmentTabs.vue` (tab list)
- **Description**: CommandPalette search input lacks `role="combobox"`, `aria-expanded`, `aria-controls`, `aria-activedescendant`. Tabs lack `role="tablist"`/`role="tab"`. Sidebar nav items lack `aria-current`.

#### N4. No i18n support (FR-9.6)
- **Description**: All user-facing strings are hardcoded in English. FR-9.6 requires i18n-ready architecture and Vietnamese as secondary language.

#### N5. Monaco/xterm typed as `unknown` with repeated `as` casts
- **Files**: `app/components/query/QueryEditor.vue:18,47-64`, `app/components/terminal/EmbeddedTerminal.vue:9-10,33-52`
- **Description**: `monacoEditor: unknown` and `terminal: unknown` require verbose type assertions on every method call. Should use proper types from `monaco-editor` and `@xterm/xterm` packages.

#### N6. Module-level singleton refs have no reset/cleanup
- **Files**: All composables with module-level `ref()` declarations
- **Description**: There's no way to reset global state (useful for tests, logout, app reset per FR-10.3). The singleton pattern works for the app lifecycle but makes testing harder and doesn't support FR-10.3's "Delete all data (factory reset)" requirement.

#### N7. Shallow test coverage — most tests only verify mounting
- **Files**: `tests/unit/components/ConnectionForm.test.ts`, `ExportDialog.test.ts`, `ScanDialog.test.ts`
- **Description**: Most component tests only assert `wrapper.exists() === true` and check that composable functions are callable. They don't test form validation, user interactions, error states, or data flow. The composable tests (`useConnection.test.ts`, `useProject.test.ts`) are better — they test actual behavior.

#### N8. Environment color not applied from database
- **File**: `app/components/project/ProjectCard.vue:77-80`
- **Description**: `env.color ?? '#6366f1'` falls back to a hardcoded indigo instead of using `getEnvironmentColor(env.name)` which would apply semantic colors (green for local, amber for staging, red for production).

#### N9. Production safety: no visual distinction for production connection cards' border color
- **File**: `app/components/connection/ConnectionCard.vue:74`
- **Description**: Production connections get `border-l-2 border-l-red-500` but only when `isProduction` prop is passed. The UX spec (section 4.4) calls for a distinct red underline on environment tabs and a "PRODUCTION" badge visible at all times — the env tab badge is implemented but could be more prominent.

#### N10. Sidebar search only filters projects, not connections
- **File**: `app/components/layout/Sidebar.vue:13-18`
- **Description**: FR-1.5 specifies global search finding projects, environments, AND connections. The sidebar search only filters projects by name. The CommandPalette (`Cmd+K`) also only searches projects and actions, not individual connections.

---

## Summary Statistics

| Category | Count |
|----------|-------|
| CRITICAL | 5 |
| IMPORTANT | 17 |
| NICE-TO-HAVE | 10 |
| **Total findings** | **32** |

### Files reviewed
- **Type definitions**: 6 files (`app/types/*.ts`)
- **Composables**: 9 files (`app/composables/*.ts`)
- **Utilities**: 2 files (`app/utils/*.ts`)
- **Components**: 15 `.vue` files
- **Pages**: 4 `.vue` files
- **Layout/Config**: 3 files
- **Tests**: 10 files (`tests/unit/**/*.ts`, `tests/setup.ts`)
- **Total**: 49 files

### Test coverage assessment
- Unit tests exist for 4/9 composables (missing: `useQuery`, `useScanner`, `useKeyboard`, `useImportExport`, `useUtils`)
- Unit tests exist for 4/15 components (missing: all layout, query, environment, terminal components)
- `clipboard.test.ts` is the highest-quality test file — tests actual parsing logic
- E2E test files exist but were not reviewed (Playwright specs)
- Composable tests (`useConnection`, `useProject`, `useSettings`) test meaningful state transitions and error handling — good quality
