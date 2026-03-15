import { test, expect } from "@playwright/test";

test.describe("First Launch Onboarding", () => {
  test("shows welcome screen on first launch", async ({ page }) => {
    await page.goto("/");

    // Welcome screen should be visible
    await expect(page.getByRole("heading", { name: /welcome to devbox/i })).toBeVisible();
  });

  test("can create first project from onboarding", async ({ page }) => {
    await page.goto("/");

    // Click through the onboarding
    const getStartedBtn = page.getByRole("button", { name: /get started/i });
    if (await getStartedBtn.isVisible()) {
      await getStartedBtn.click();
    }

    // Should show project creation form
    await page.getByLabel(/project name/i).fill("My First Project");
    await page.getByRole("button", { name: /create project/i }).click();

    // Should navigate to the project
    await expect(page.getByText("My First Project")).toBeVisible();
  });
});
