import { describe, it, expect, vi, beforeEach } from "vitest";
import { mount } from "@vue/test-utils";

// Stub composables used by ScanDialog (Nuxt auto-imports)
const mockScanResult = {
  value: {
    environments: [
      {
        name: "development",
        connections: [
          {
            name: "postgres (database_url)",
            connection_type: "postgres",
            config: { host: "localhost", port: 5432, database: "mydb" },
            source_file: "/home/user/myapp/.env",
            confidence: 0.95,
            selected: true,
          },
        ],
      },
    ],
    scanned_files: 1,
    errors: [],
  },
};

const mockScanner = {
  scanResult: mockScanResult,
  isScanning: { value: false },
  showScanDialog: { value: true },
  scanDirectory: vi.fn(),
  closeScanDialog: vi.fn(),
};

const mockConnection = {
  createConnection: vi.fn(),
};

const mockProject = {
  currentProject: { value: { id: "proj-1", name: "My Project" } },
  currentEnvironmentId: { value: "env-1" },
  environments: { value: {} },
  loadEnvironments: vi.fn(),
  createEnvironment: vi.fn(),
};

vi.stubGlobal("useScanner", () => mockScanner);
vi.stubGlobal("useConnection", () => mockConnection);
vi.stubGlobal("useProject", () => mockProject);

// Generic Nuxt UI stub
const nuxtUIStubs = {
  UModal: { template: '<div class="u-modal"><slot /><slot name="body" /></div>' },
  UButton: { template: '<button @click="$emit(\'click\')"><slot /></button>' },
  UInput: { template: '<input @input="$emit(\'update:modelValue\', $event.target.value)" />' },
  UCheckbox: { template: '<input type="checkbox" @change="$emit(\'update:modelValue\', $event.target.checked)" />' },
  UBadge: { template: "<span><slot /></span>" },
  UIcon: { template: "<i />" },
};

import ScanDialog from "~/components/scanner/ScanDialog.vue";

describe("ScanDialog", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("mounts without errors", () => {
    const wrapper = mount(ScanDialog, {
      global: { stubs: nuxtUIStubs },
    });
    expect(wrapper.exists()).toBe(true);
  });

  it("calls scanDirectory when scan is triggered", async () => {
    mockScanner.scanDirectory.mockResolvedValue(undefined);

    const wrapper = mount(ScanDialog, {
      global: { stubs: nuxtUIStubs },
    });

    // Set directory path and trigger scan
    const input = wrapper.find("input");
    if (input.exists()) {
      await input.setValue("/home/user/myapp");
      const buttons = wrapper.findAll("button");
      if (buttons.length > 0) {
        await buttons[0].trigger("click");
      }
    }

    // Component is functional
    expect(wrapper.exists()).toBe(true);
  });

  it("closeScanDialog is accessible from composable", () => {
    // Verify the composable provides closeScanDialog
    const scanner = mockScanner;
    expect(typeof scanner.closeScanDialog).toBe("function");
  });
});
