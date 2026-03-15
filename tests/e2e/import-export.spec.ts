import { test, expect } from "@playwright/test";
import * as path from "path";
import * as os from "os";

test.describe("Import/Export Round-trip", () => {
  const exportPath = path.join(os.tmpdir(), "devbox-e2e-export.devbox");

  test.beforeEach(async ({ page }) => {
    await page.goto("/");
  });

  test("export project to .devbox file", async ({ page }) => {
    await page.getByText("E2E Test Project").click();

    // Open export dialog
    await page.getByRole("button", { name: /export/i }).click();

    // Select .devbox format
    await page.getByLabel(/\.devbox/i).check();

    // Set password
    await page.getByLabel(/password/i).fill("test-export-password");

    // Choose download path
    const downloadPromise = page.waitForEvent("download");
    await page.getByRole("button", { name: /export/i }).click();
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toMatch(/\.devbox$/);
  });

  test("export to JSON format", async ({ page }) => {
    await page.getByText("E2E Test Project").click();
    await page.getByRole("button", { name: /export/i }).click();
    await page.getByLabel(/json/i).check();

    const downloadPromise = page.waitForEvent("download");
    await page.getByRole("button", { name: /export/i }).click();
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toMatch(/\.json$/);
  });

  test("import .devbox file restores connections", async ({ page }) => {
    // Click import
    await page.getByRole("button", { name: /import/i }).click();

    // Upload file
    const fileInput = page.locator('input[type="file"]');
    await fileInput.setInputFiles(exportPath);

    // Enter password if required
    const passwordField = page.getByLabel(/password/i);
    if (await passwordField.isVisible()) {
      await passwordField.fill("test-export-password");
    }

    await page.getByRole("button", { name: /import/i }).click();

    // Verify project was imported
    await expect(page.getByText("E2E Test Project")).toBeVisible();
  });

  test("import detects and reports conflicts", async ({ page }) => {
    // Try importing same file again (project already exists)
    await page.getByRole("button", { name: /import/i }).click();

    const fileInput = page.locator('input[type="file"]');
    await fileInput.setInputFiles(exportPath);

    const passwordField = page.getByLabel(/password/i);
    if (await passwordField.isVisible()) {
      await passwordField.fill("test-export-password");
    }

    await page.getByRole("button", { name: /import/i }).click();

    // Should warn about conflict
    await expect(page.getByText(/conflict|already exists|overwrite/i)).toBeVisible();
  });
});
