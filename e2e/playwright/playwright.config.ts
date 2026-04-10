import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  webServer: {
    command: "dx serve --platform web --port 8080",
    port: 8080,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000, // dx serve compile time can be long
  },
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
