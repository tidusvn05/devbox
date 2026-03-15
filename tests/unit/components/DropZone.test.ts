import { describe, it, expect, vi, beforeEach } from "vitest";
import { mount } from "@vue/test-utils";

// Stub composables used by DropZone (Nuxt auto-imports)
const mockScanner = {
  scanDirectory: vi.fn(),
  scanFile: vi.fn(),
  openScanDialog: vi.fn(),
};
const mockImportExport = {
  importFromDevbox: vi.fn(),
  importFromJson: vi.fn(),
  showExportDialog: { value: false },
  exportAsDevbox: vi.fn(),
  exportAsJson: vi.fn(),
  isExporting: { value: false },
};

vi.stubGlobal("useScanner", () => mockScanner);
vi.stubGlobal("useImportExport", () => mockImportExport);

import DropZone from "~/components/shared/DropZone.vue";

describe("DropZone", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("mounts without errors", () => {
    const wrapper = mount(DropZone, {
      global: { stubs: { UIcon: true, Transition: false } },
    });
    expect(wrapper.exists()).toBe(true);
  });

  it("registers document-level drag event listeners on mount", () => {
    const addSpy = vi.spyOn(document, "addEventListener");

    const wrapper = mount(DropZone, {
      global: { stubs: { UIcon: true, Transition: false } },
    });

    expect(addSpy).toHaveBeenCalledWith("dragenter", expect.any(Function));
    expect(addSpy).toHaveBeenCalledWith("dragleave", expect.any(Function));
    expect(addSpy).toHaveBeenCalledWith("dragover", expect.any(Function));
    expect(addSpy).toHaveBeenCalledWith("drop", expect.any(Function));

    wrapper.unmount();
    addSpy.mockRestore();
  });

  it("removes event listeners on unmount", () => {
    const removeSpy = vi.spyOn(document, "removeEventListener");

    const wrapper = mount(DropZone, {
      global: { stubs: { UIcon: true, Transition: false } },
    });
    wrapper.unmount();

    expect(removeSpy).toHaveBeenCalledWith("dragenter", expect.any(Function));
    expect(removeSpy).toHaveBeenCalledWith("drop", expect.any(Function));
    removeSpy.mockRestore();
  });

  it("does not show overlay by default (isDragging is false)", () => {
    const wrapper = mount(DropZone, {
      global: { stubs: { UIcon: true, Transition: false } },
    });
    // The overlay div only renders when isDragging is true
    expect(wrapper.find(".fixed").exists()).toBe(false);
  });
});
