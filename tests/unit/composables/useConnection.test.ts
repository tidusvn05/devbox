import { describe, it, expect, vi, beforeEach } from "vitest";

// Mock useTauri at global scope before composable imports
const mockTauri = {
  listConnections: vi.fn(),
  getConnection: vi.fn(),
  createConnection: vi.fn(),
  deleteConnection: vi.fn(),
  testConnection: vi.fn(),
};

vi.stubGlobal("useTauri", () => mockTauri);
vi.stubGlobal("useToast", () => ({ add: vi.fn() }));

const mockConnection = {
  id: "conn-uuid-1234",
  environmentId: "env-uuid-5678",
  name: "Local Postgres",
  connectionType: "postgres",
  config: { host: "localhost", port: 5432, database: "mydb", username: "postgres" },
  credentialRef: null,
  tunnelConfig: null,
  sslConfig: null,
  proxyConfig: null,
  tags: ["local", "dev"],
  sortOrder: 0,
  createdAt: "2024-01-01T00:00:00Z",
  updatedAt: "2024-01-01T00:00:00Z",
  lastConnectedAt: null,
};

const mockTestResult = {
  success: true,
  latency_ms: 5,
  server_version: "PostgreSQL 16.1",
  error: null,
};

// Import composable AFTER stubbing globals
const { useConnection } = await import("~/composables/useConnection");

describe("useConnection", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe("loadConnections", () => {
    it("populates connection state for an environment", async () => {
      mockTauri.listConnections.mockResolvedValue([mockConnection]);

      const { loadConnections, getConnections } = useConnection();
      await loadConnections("env-uuid-5678");

      expect(mockTauri.listConnections).toHaveBeenCalledWith("env-uuid-5678");
      expect(getConnections("env-uuid-5678")).toHaveLength(1);
    });
  });

  describe("createConnection", () => {
    it("creates a connection and adds it to state", async () => {
      mockTauri.createConnection.mockResolvedValue(mockConnection);

      const { createConnection } = useConnection();
      const conn = await createConnection({
        environmentId: "env-uuid-5678",
        name: "Local Postgres",
        connectionType: "postgres",
        config: { host: "localhost", port: 5432, database: "mydb" },
      });

      expect(conn).not.toBeNull();
      expect(conn?.name).toBe("Local Postgres");
    });

    it("returns null when creation fails", async () => {
      mockTauri.createConnection.mockRejectedValue(new Error("Connection error"));

      const { createConnection } = useConnection();
      const conn = await createConnection({
        environmentId: "env-uuid-5678",
        name: "Bad",
        connectionType: "postgres",
        config: {},
      });

      expect(conn).toBeNull();
    });
  });

  describe("testConnection", () => {
    it("returns success result and sets status to connected", async () => {
      mockTauri.testConnection.mockResolvedValue(mockTestResult);

      const { testConnection, getStatus } = useConnection();
      const result = await testConnection(mockConnection.id);

      expect(mockTauri.testConnection).toHaveBeenCalledWith(mockConnection.id);
      expect(result?.success).toBe(true);
      expect(result?.latency_ms).toBe(5);
      expect(getStatus(mockConnection.id)).toBe("connected");
    });

    it("sets connection status to error on failure", async () => {
      mockTauri.testConnection.mockRejectedValue(new Error("Connection refused"));

      const { testConnection, getStatus } = useConnection();
      await testConnection("bad-conn-id");

      expect(getStatus("bad-conn-id")).toBe("error");
    });
  });

  describe("deleteConnection", () => {
    it("calls delete and returns true on success", async () => {
      mockTauri.deleteConnection.mockResolvedValue(undefined);

      const { deleteConnection } = useConnection();
      const success = await deleteConnection(mockConnection.id, "env-uuid-5678");

      expect(mockTauri.deleteConnection).toHaveBeenCalledWith(mockConnection.id);
      expect(success).toBe(true);
    });

    it("returns false when delete fails", async () => {
      mockTauri.deleteConnection.mockRejectedValue(new Error("Not found"));

      const { deleteConnection } = useConnection();
      const success = await deleteConnection("bad-id", "env-id");
      expect(success).toBe(false);
    });
  });

  describe("getStatus / activeConnectionCount", () => {
    it("returns disconnected for unknown connection", () => {
      const { getStatus } = useConnection();
      expect(getStatus("nonexistent-id")).toBe("disconnected");
    });

    it("counts connected connections after successful test", async () => {
      mockTauri.testConnection.mockResolvedValue(mockTestResult);

      const { testConnection, activeConnectionCount } = useConnection();
      await testConnection(mockConnection.id);

      expect(activeConnectionCount.value).toBeGreaterThanOrEqual(1);
    });
  });
});
