import { defineConfig } from "@playwright/test";

// A developer's machine uses the installed Edge rather than downloading a
// browser; PW_CHANNEL picks another. CI installs Playwright's Chromium.
const channel = process.env.PW_CHANNEL ?? (process.env.CI ? undefined : "msedge");

export default defineConfig({
  testDir: "e2e",
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [["github"], ["list"]] : "list",
  use: {
    baseURL: "http://localhost:4317",
    channel,
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "phone-390",
      use: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
    },
    { name: "computer-1360", use: { viewport: { width: 1360, height: 860 } } },
  ],
  // Always the real production build, never the dev server.
  webServer: {
    command: "npm run build && npm run preview",
    url: "http://localhost:4317",
    reuseExistingServer: false,
    timeout: 120_000,
  },
});
