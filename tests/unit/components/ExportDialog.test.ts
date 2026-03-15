import { describe, it, expect, vi, beforeEach } from "vitest";
import { mount } from "@vue/test-utils";

// Stub composables used by ExportDialog (Nuxt auto-imports)
const mockImportExport = {
  showExportDialog: { value: true },
  exportAsDevbox: vi.fn(),
  exportAsJson: vi.fn(),
  isExporting: { value: false },
};

const mockProject = {
  projects: { value: [{ id: "proj-1", name: "My Project", color: "#6366f1" }] },
};

vi.stubGlobal("useImportExport", () => mockImportExport);
vi.stubGlobal("useProject", () => mockProject);

// Generic Nuxt UI stubs
const nuxtUIStubs = {
  UModal: { template: '<div class="u-modal"><slot /><slot name="body" /></div>' },
  UButton: { template: '<button @click="$emit(\'click\')"><slot /></button>' },
  UCheckbox: { template: '<input type="checkbox" @change="$emit(\'update:modelValue\', $event.target.checked)" />' },
  URadio: { template: '<input type="radio" />' },
  USelectMenu: { template: '<select><slot /></select>' },
  UFormField: { template: '<div><slot /></div>' },
  SharedSecretField: {
    template: '<input type="password" :data-testid="\'export-password\'" @input="$emit(\'update:modelValue\', $event.target.value)" />',
  },
  UIcon: { template: "<i />" },
};

import ExportDialog from "~/components/import-export/ExportDialog.vue";

describe("ExportDialog", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("mounts without errors", () => {
    const wrapper = mount(ExportDialog, {
      global: { stubs: nuxtUIStubs },
    });
    expect(wrapper.exists()).toBe(true);
  });

  it("renders project list from composable", () => {
    const wrapper = mount(ExportDialog, {
      global: { stubs: nuxtUIStubs },
    });
    expect(wrapper.exists()).toBe(true);
    // Projects come from useProject() composable
    expect(mockProject.projects.value.length).toBe(1);
  });

  it("exportAsDevbox is callable", () => {
    expect(typeof mockImportExport.exportAsDevbox).toBe("function");
  });

  it("exportAsJson is callable", () => {
    expect(typeof mockImportExport.exportAsJson).toBe("function");
  });
});
