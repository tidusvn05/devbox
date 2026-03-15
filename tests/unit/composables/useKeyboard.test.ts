import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";

// useKeyboard is a plain composable — import directly (no Tauri stubs needed)
const { useKeyboard, useShortcut } = await import("~/composables/useKeyboard");

describe("useKeyboard", () => {
  let keyboard: ReturnType<typeof useKeyboard>;

  beforeEach(() => {
    keyboard = useKeyboard();
    keyboard.setupGlobalShortcuts();
  });

  afterEach(() => {
    keyboard.teardownGlobalShortcuts();
  });

  describe("registerShortcut / dispatch", () => {
    it("calls handler when matching key is pressed", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "k", meta: true, handler });

      const event = new KeyboardEvent("keydown", { key: "k", metaKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).toHaveBeenCalledOnce();
    });

    it("does not call handler when modifier does not match", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "k", meta: true, handler });

      // Press K without meta
      const event = new KeyboardEvent("keydown", { key: "k", metaKey: false, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).not.toHaveBeenCalled();
    });

    it("does not call handler for different key", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "k", meta: true, handler });

      const event = new KeyboardEvent("keydown", { key: "j", metaKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).not.toHaveBeenCalled();
    });

    it("matches Ctrl as meta on non-Mac platforms", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "l", meta: true, handler });

      // ctrlKey should also match when meta: true (cross-platform)
      const event = new KeyboardEvent("keydown", { key: "l", ctrlKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).toHaveBeenCalledOnce();
    });

    it("unregister function removes the handler", () => {
      const handler = vi.fn();
      const unregister = keyboard.registerShortcut({ key: "x", meta: true, handler });

      unregister();

      const event = new KeyboardEvent("keydown", { key: "x", metaKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).not.toHaveBeenCalled();
    });

    it("handles shift modifier correctly", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "t", meta: true, shift: true, handler });

      // Without shift: no match
      const noShift = new KeyboardEvent("keydown", { key: "t", metaKey: true, shiftKey: false, bubbles: true });
      document.dispatchEvent(noShift);
      expect(handler).not.toHaveBeenCalled();

      // With shift: match
      const withShift = new KeyboardEvent("keydown", { key: "t", metaKey: true, shiftKey: true, bubbles: true });
      document.dispatchEvent(withShift);
      expect(handler).toHaveBeenCalledOnce();
    });

    it("only one shortcut fires when multiple registered", () => {
      const handlerK = vi.fn();
      const handlerL = vi.fn();
      keyboard.registerShortcut({ key: "k", meta: true, handler: handlerK });
      keyboard.registerShortcut({ key: "l", meta: true, handler: handlerL });

      const event = new KeyboardEvent("keydown", { key: "k", metaKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handlerK).toHaveBeenCalledOnce();
      expect(handlerL).not.toHaveBeenCalled();
    });
  });

  describe("teardownGlobalShortcuts", () => {
    it("stops handling events after teardown", () => {
      const handler = vi.fn();
      keyboard.registerShortcut({ key: "k", meta: true, handler });

      keyboard.teardownGlobalShortcuts();

      const event = new KeyboardEvent("keydown", { key: "k", metaKey: true, bubbles: true });
      document.dispatchEvent(event);

      expect(handler).not.toHaveBeenCalled();
    });
  });
});
