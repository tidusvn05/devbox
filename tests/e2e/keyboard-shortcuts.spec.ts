import { test, expect } from "@playwright/test";

test.describe("Keyboard Shortcuts", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/");
  });

  test("Cmd+K opens command palette / search", async ({ page }) => {
    const isMac = process.platform === "darwin";
    const modifier = isMac ? "Meta" : "Control";

    await page.keyboard.press(`${modifier}+k`);

    // Command palette or search should open
    await expect(
      page.getByRole("dialog").or(page.getByRole("searchbox")).or(
        page.getByPlaceholder(/search|command/i)
      )
    ).toBeVisible({ timeout: 3000 });
  });

  test("Cmd+N creates a new connection", async ({ page }) => {
    const isMac = process.platform === "darwin";
    const modifier = isMac ? "Meta" : "Control";

    // Navigate to a project first
    const projectLink = page.getByText("E2E Test Project");
    if (await projectLink.isVisible()) {
      await projectLink.click();
    }

    await page.keyboard.press(`${modifier}+n`);

    // New connection dialog should open
    await expect(
      page.getByRole("dialog").or(page.getByText(/new connection|choose type/i))
    ).toBeVisible({ timeout: 3000 });
  });

  test("Escape closes open dialogs", async ({ page }) => {
    const isMac = process.platform === "darwin";
    const modifier = isMac ? "Meta" : "Control";

    // Open command palette
    await page.keyboard.press(`${modifier}+k`);
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible({ timeout: 3000 });

    // Close with Escape
    await page.keyboard.press("Escape");
    await expect(dialog).not.toBeVisible({ timeout: 2000 });
  });

  test("Cmd+, opens settings", async ({ page }) => {
    const isMac = process.platform === "darwin";
    const modifier = isMac ? "Meta" : "Control";

    await page.keyboard.press(`${modifier}+,`);

    await expect(page.getByText(/settings|preferences/i)).toBeVisible({ timeout: 3000 });
  });
});
