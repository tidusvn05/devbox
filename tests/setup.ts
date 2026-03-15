import { vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";

// Mock Tauri API globally for unit tests - must be before other imports
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
  emit: vi.fn(),
}));

vi.mock("@tauri-apps/plugin-store", () => ({
  Store: vi.fn(() => ({
    get: vi.fn(),
    set: vi.fn(),
    delete: vi.fn(),
    clear: vi.fn(),
    save: vi.fn(),
  })),
  load: vi.fn(),
}));

// Stub window.__TAURI__ for environments that check it
Object.defineProperty(window, "__TAURI__", {
  value: {},
  writable: true,
});

// Stub Nuxt auto-imported composables and Vue lifecycle hooks as globals.
// These are used without import statements in Nuxt source files.

vi.stubGlobal("useToast", () => ({ add: vi.fn() }));

// Vue lifecycle hooks are auto-imported by Nuxt — provide them from Vue
import {
  onMounted,
  onUnmounted,
  onBeforeMount,
  onBeforeUnmount,
  watch,
  watchEffect,
  nextTick,
  computed,
  ref,
  reactive,
  toRef,
  toRefs,
} from "vue";
vi.stubGlobal("onMounted", onMounted);
vi.stubGlobal("onUnmounted", onUnmounted);
vi.stubGlobal("onBeforeMount", onBeforeMount);
vi.stubGlobal("onBeforeUnmount", onBeforeUnmount);
vi.stubGlobal("watch", watch);
vi.stubGlobal("watchEffect", watchEffect);
vi.stubGlobal("nextTick", nextTick);
vi.stubGlobal("computed", computed);
vi.stubGlobal("ref", ref);
vi.stubGlobal("reactive", reactive);
vi.stubGlobal("toRef", toRef);
vi.stubGlobal("toRefs", toRefs);

// useColorMode returns an object with a mutable 'preference' field
vi.stubGlobal("useColorMode", () => {
  const mode = { preference: "system", value: "light" };
  return mode;
});

// useTauri delegates to the mocked invoke so tests can control responses
// via vi.mocked(invoke).mockResolvedValue(...)
vi.stubGlobal("useTauri", () => ({
  listProjects: () => invoke("list_projects"),
  getProject: (id: string) => invoke("get_project", { id }),
  createProject: (args: unknown) => invoke("create_project", args),
  updateProject: (id: string, args: unknown) =>
    invoke("update_project", { id, ...(args as object) }),
  deleteProject: (id: string) => invoke("delete_project", { id }),
  listEnvironments: (projectId: string) =>
    invoke("list_environments", { projectId }),
  createEnvironment: (args: unknown) => invoke("create_environment", args),
  updateEnvironment: (id: string, args: unknown) =>
    invoke("update_environment", { id, ...(args as object) }),
  deleteEnvironment: (id: string) => invoke("delete_environment", { id }),
  listConnections: (environmentId: string) =>
    invoke("list_connections", { environmentId }),
  getConnection: (id: string) => invoke("get_connection", { id }),
  createConnection: (args: unknown) => invoke("create_connection", args),
  updateConnection: (id: string, args: unknown) =>
    invoke("update_connection", { id, ...(args as object) }),
  deleteConnection: (id: string) => invoke("delete_connection", { id }),
  testConnection: (id: string) => invoke("test_connection", { id }),
  storeCredential: (connectionId: string, secret: string) =>
    invoke("store_credential", { connectionId, secret }),
  getDriverSchema: (driverType: string) =>
    invoke("get_driver_schema", { driverType }),
  executeQuery: (connectionId: string, query: string) =>
    invoke("execute_query", { connectionId, query }),
  getQueryHistory: (connectionId: string, limit?: number) =>
    invoke("get_query_history", { connectionId, limit }),
  createSavedQuery: (args: unknown) => invoke("create_saved_query", args),
  listSavedQueries: (projectId: string) =>
    invoke("list_saved_queries", { projectId }),
  deleteSavedQuery: (id: string) => invoke("delete_saved_query", { id }),
  scanDirectory: (path: string) => invoke("scan_directory", { path }),
  scanFile: (path: string) => invoke("scan_file", { path }),
  parseConnectionUri: (uri: string) =>
    invoke("parse_connection_uri", { uri }),
  getSetting: (key: string) => invoke("get_setting", { key }),
  setSetting: (key: string, value: string) =>
    invoke("set_setting", { key, value }),
  getAllSettings: () => invoke("get_all_settings"),
  exportProjects: (
    projectIds: string[],
    includeCredentials: boolean,
    password?: string
  ) => invoke("export_projects", { projectIds, includeCredentials, password }),
  importProjects: (data: number[], password?: string) =>
    invoke("import_projects", { data, password }),
  exportJson: (projectIds: string[]) => invoke("export_json", { projectIds }),
  importJson: (json: string) => invoke("import_json", { json }),
  startTunnel: (connectionId: string) => invoke("start_tunnel", { connectionId }),
  stopTunnel: (connectionId: string) => invoke("stop_tunnel", { connectionId }),
  getTunnelStatus: (connectionId: string) => invoke("get_tunnel_status", { connectionId }),
  listTunnels: () => invoke("list_tunnels"),
}));
