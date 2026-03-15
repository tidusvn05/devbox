import { test, expect } from "@playwright/test";
import * as fs from "fs";
import * as os from "os";
import * as path from "path";

test.describe("Directory Scan → Detected Connections → Import", () => {
  let testDir: string;

  test.beforeAll(() => {
    // Create a temp directory with .env files for scanning
    testDir = fs.mkdtempSync(path.join(os.tmpdir(), "devbox-e2e-"));
    fs.writeFileSync(
      path.join(testDir, ".env"),
      [
        "DATABASE_URL=postgres://user:pass@localhost:5432/myapp",
        "REDIS_URL=redis://localhost:6379",
        "MONGO_URI=mongodb://admin:secret@localhost:27017/myapp",
      ].join("\n")
    );
    fs.writeFileSync(
      path.join(testDir, ".env.staging"),
      "DATABASE_URL=postgres://staging-user:pass@staging-host:5432/myapp_staging\n"
    );
  });

  test.afterAll(() => {
    fs.rmSync(testDir, { recursive: true });
  });

  test("scan directory detects connections from .env files", async ({ page }) => {
    await page.goto("/");

    // Create a project first
    await page.getByRole("button", { name: /new project/i }).click();
    await page.getByLabel(/project name/i).fill("Scan Test Project");
    await page.getByLabel(/directory/i).fill(testDir);
    await page.getByRole("button", { name: /create/i }).click();

    // Trigger scan
    await page.getByRole("button", { name: /scan/i }).click();

    // Wait for scan results
    await page.waitForSelector("[data-testid='scan-results']", { timeout: 10000 });

    // Should find connections
    await expect(page.getByText(/postgres/i)).toBeVisible();
    await expect(page.getByText(/redis/i)).toBeVisible();
    await expect(page.getByText(/mongodb/i)).toBeVisible();
  });

  test("can import detected connections", async ({ page }) => {
    await page.goto("/");

    // Navigate to scan results (assuming project exists from above)
    await page.getByText("Scan Test Project").click();
    await page.getByRole("button", { name: /scan/i }).click();
    await page.waitForSelector("[data-testid='scan-results']");

    // Select all detected connections
    await page.getByLabel(/select all/i).check();

    // Import
    await page.getByRole("button", { name: /import selected/i }).click();

    // Confirm import dialog
    await page.getByRole("button", { name: /confirm/i }).click();

    // Connections should appear in the project
    await expect(page.getByText("DATABASE_URL")).toBeVisible();
  });

  test("shows environment grouping for .env.staging files", async ({ page }) => {
    await page.goto("/");

    await page.getByText("Scan Test Project").click();
    await page.getByRole("button", { name: /scan/i }).click();
    await page.waitForSelector("[data-testid='scan-results']");

    // Should show staging environment separately
    await expect(page.getByText(/staging/i)).toBeVisible();
  });
});
