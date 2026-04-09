import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  outputDir: "./test-results",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  reporter: [
    ["html", { outputFolder: "./playwright-report", open: "never" }],
    ["json", { outputFile: "./playwright-report/results.json" }],
    ["list"],
  ],
  use: {
    baseURL: "http://localhost:8080",
    screenshot: "only-on-failure",
    video: "retain-on-failure",
    trace: "on-first-retry",
  },
  projects: [
    {
      name: "web",
      use: { ...devices["Desktop Chrome"] },
    },
    {
      name: "android",
      use: { ...devices["Pixel 7"] },
    },
    // Desktop project placeholder — requires Electron/WebView driver setup
    // {
    //   name: "desktop",
    //   use: { ... },
    // },
  ],
});
