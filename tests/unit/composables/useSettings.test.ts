import { describe, it, expect, vi, beforeEach } from "vitest";

// Mock useTauri at global scope before composable imports
const mockTauri = {
  getAllSettings: vi.fn(),
  setSetting: vi.fn(),
};

const mockColorMode = { preference: "system", value: "light" };

vi.stubGlobal("useTauri", () => mockTauri);
vi.stubGlobal("useToast", () => ({ add: vi.fn() }));
vi.stubGlobal("useColorMode", () => mockColorMode);

// Import composable AFTER stubbing globals
const { useSettings } = await import("~/composables/useSettings");

describe("useSettings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // Reset colorMode preference
    mockColorMode.preference = "system";
  });

  describe("loadSettings", () => {
    it("loads and parses settings from tauri", async () => {
      mockTauri.getAllSettings.mockResolvedValue({
        theme: '"dark"',
        autoLockTimeout: "600",
      });

      const { loadSettings, settings, loaded } = useSettings();
      await loadSettings();

      expect(mockTauri.getAllSettings).toHaveBeenCalledOnce();
      expect(loaded.value).toBe(true);
      expect(settings.value.theme).toBe("dark");
    });

    it("uses defaults and marks loaded when tauri call fails", async () => {
      mockTauri.getAllSettings.mockRejectedValue(new Error("DB error"));

      const { loadSettings, loaded } = useSettings();
      await loadSettings();

      expect(loaded.value).toBe(true);
    });

    it("applies theme to colorMode when loading settings", async () => {
      mockTauri.getAllSettings.mockResolvedValue({ theme: '"light"' });

      const { loadSettings } = useSettings();
      await loadSettings();

      expect(mockColorMode.preference).toBe("light");
    });
  });

  describe("setSetting", () => {
    it("updates reactive settings and calls tauri", async () => {
      mockTauri.setSetting.mockResolvedValue(undefined);

      const { setSetting, settings } = useSettings();
      await setSetting("theme", "dark");

      expect(mockTauri.setSetting).toHaveBeenCalledWith("theme", '"dark"');
      expect(settings.value.theme).toBe("dark");
    });

    it("applies theme change to colorMode", async () => {
      mockTauri.setSetting.mockResolvedValue(undefined);

      const { setSetting } = useSettings();
      await setSetting("theme", "light");

      expect(mockColorMode.preference).toBe("light");
    });
  });
});
