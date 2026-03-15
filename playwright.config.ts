import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./tests/e2e",
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: 1,
  reporter: [
    ["html", { outputFolder: "tests/e2e/report" }],
    ["list"],
  ],
  timeout: 60000,
  expect: {
    timeout: 10000,
  },
  use: {
    // Tauri app URL served by Vite dev server during E2E
    baseURL: "http://localhost:3000",
    trace: "on-first-retry",
    screenshot: "only-on-failure",
    video: "retain-on-failure",
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
  // Start the Tauri dev server before running E2E tests
  webServer: {
    command: "bun run tauri:dev",
    url: "http://localhost:3000",
    reuseExistingServer: !process.env.CI,
    timeout: 120000,
  },
  outputDir: "tests/e2e/results",
});
