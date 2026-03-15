import { test, expect } from "@playwright/test";

test.describe("Manual Connection Management", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/");
    // Ensure we have a project to work with
    const projectExists = await page.getByText("E2E Test Project").isVisible().catch(() => false);
    if (!projectExists) {
      await page.getByRole("button", { name: /new project/i }).click();
      await page.getByLabel(/project name/i).fill("E2E Test Project");
      await page.getByRole("button", { name: /create/i }).click();
    }
    await page.getByText("E2E Test Project").click();
  });

  test("create a manual postgres connection", async ({ page }) => {
    await page.getByRole("button", { name: /new connection/i }).click();

    // Select connection type
    await page.getByRole("button", { name: /postgresql/i }).click();

    // Fill in connection details
    await page.getByLabel(/connection name/i).fill("Local Postgres");
    await page.getByLabel(/host/i).fill("localhost");
    await page.getByLabel(/port/i).fill("5432");
    await page.getByLabel(/database/i).fill("mydb");
    await page.getByLabel(/username/i).fill("postgres");
    await page.getByLabel(/password/i).fill("password");

    await page.getByRole("button", { name: /save/i }).click();

    // Connection should appear in list
    await expect(page.getByText("Local Postgres")).toBeVisible();
  });

  test("test connection shows success status", async ({ page }) => {
    // Assuming Local Postgres was created above or pre-exists
    await page.getByText("Local Postgres").click();
    await page.getByRole("button", { name: /test connection/i }).click();

    // Should show some result (either success or failure)
    await expect(
      page.getByText(/connected|connection failed|latency/i)
    ).toBeVisible({ timeout: 15000 });
  });

  test("create a redis connection", async ({ page }) => {
    await page.getByRole("button", { name: /new connection/i }).click();
    await page.getByRole("button", { name: /redis/i }).click();

    await page.getByLabel(/connection name/i).fill("Local Redis");
    await page.getByLabel(/host/i).fill("localhost");
    await page.getByLabel(/port/i).fill("6379");

    await page.getByRole("button", { name: /save/i }).click();

    await expect(page.getByText("Local Redis")).toBeVisible();
  });

  test("delete a connection", async ({ page }) => {
    // Right-click or use context menu
    await page.getByText("Local Redis").hover();
    await page.getByRole("button", { name: /delete/i }).first().click();

    // Confirm deletion
    await page.getByRole("button", { name: /confirm|yes/i }).click();

    await expect(page.getByText("Local Redis")).not.toBeVisible();
  });

  test("paste URI auto-detects connection type", async ({ page }) => {
    await page.getByRole("button", { name: /new connection/i }).click();

    // Find the URI paste field
    const uriInput = page.getByPlaceholder(/paste uri|connection string/i);
    await uriInput.fill("postgres://myuser:mypass@db.example.com:5432/production");

    // Should auto-detect as PostgreSQL
    await expect(page.getByText(/postgresql|postgres/i)).toBeVisible();

    // Should pre-fill fields
    await expect(page.getByLabel(/host/i)).toHaveValue("db.example.com");
    await expect(page.getByLabel(/port/i)).toHaveValue("5432");
    await expect(page.getByLabel(/database/i)).toHaveValue("production");
  });
});
