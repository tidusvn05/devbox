import { describe, it, expect, vi, beforeEach } from "vitest";

// Mock useTauri at global scope before composable imports
const mockTauri = {
  listProjects: vi.fn(),
  getProject: vi.fn(),
  createProject: vi.fn(),
  updateProject: vi.fn(),
  deleteProject: vi.fn(),
  listEnvironments: vi.fn(),
  createEnvironment: vi.fn(),
  updateEnvironment: vi.fn(),
  deleteEnvironment: vi.fn(),
};

vi.stubGlobal("useTauri", () => mockTauri);
vi.stubGlobal("useToast", () => ({ add: vi.fn() }));

const mockProject = {
  id: "proj-uuid-1234",
  name: "My Project",
  color: "#6366f1",
  description: "A test project",
  icon: null,
  directory: null,
  sort_order: 0,
  folder: null,
  created_at: "2024-01-01T00:00:00Z",
  updated_at: "2024-01-01T00:00:00Z",
  last_accessed_at: null,
};

// Import composable AFTER stubbing globals
const { useProject } = await import("~/composables/useProject");

describe("useProject", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe("loadProjects", () => {
    it("populates projects reactive state", async () => {
      mockTauri.listProjects.mockResolvedValue([mockProject]);

      const { loadProjects, projects } = useProject();
      await loadProjects();

      expect(mockTauri.listProjects).toHaveBeenCalledOnce();
      expect(projects.value).toContainEqual(expect.objectContaining({ id: mockProject.id }));
    });
  });

  describe("createProject", () => {
    it("creates a project and returns it", async () => {
      mockTauri.createProject.mockResolvedValue(mockProject);

      const { createProject } = useProject();
      const result = await createProject({ name: "My Project", color: "#6366f1" });

      expect(mockTauri.createProject).toHaveBeenCalledWith(
        expect.objectContaining({ name: "My Project" })
      );
      expect(result?.name).toBe("My Project");
    });

    it("returns null when tauri throws", async () => {
      mockTauri.createProject.mockRejectedValue(new Error("Name conflict"));

      const { createProject } = useProject();
      const result = await createProject({ name: "Duplicate", color: "#000" });
      expect(result).toBeNull();
    });
  });

  describe("updateProject", () => {
    it("updates project fields and returns updated project", async () => {
      const updated = { ...mockProject, name: "Renamed" };
      mockTauri.updateProject.mockResolvedValue(updated);

      const { updateProject } = useProject();
      const result = await updateProject(mockProject.id, { name: "Renamed" });

      expect(mockTauri.updateProject).toHaveBeenCalledWith(
        mockProject.id,
        expect.objectContaining({ name: "Renamed" })
      );
      expect(result?.name).toBe("Renamed");
    });
  });

  describe("deleteProject", () => {
    it("calls tauri delete and returns true on success", async () => {
      mockTauri.deleteProject.mockResolvedValue(undefined);

      const { deleteProject } = useProject();
      const success = await deleteProject(mockProject.id);

      expect(mockTauri.deleteProject).toHaveBeenCalledWith(mockProject.id);
      expect(success).toBe(true);
    });

    it("returns false when delete fails", async () => {
      mockTauri.deleteProject.mockRejectedValue(new Error("Not found"));

      const { deleteProject } = useProject();
      const success = await deleteProject("bad-id");
      expect(success).toBe(false);
    });
  });

  describe("getProject", () => {
    it("returns project from cached list by id", async () => {
      mockTauri.listProjects.mockResolvedValue([mockProject]);

      const { loadProjects, getProject } = useProject();
      await loadProjects();
      const found = getProject(mockProject.id);

      expect(found?.id).toBe(mockProject.id);
    });
  });
});
