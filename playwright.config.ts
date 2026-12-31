import { defineConfig } from "@playwright/test";
// Each worker runs its own copy of the real engine on a temporary library. See e2e/app.ts.
export default defineConfig({
  testDir: "e2e",
  globalSetup: "./e2e/setup.ts",
  workers: process.env.CI ? 2 : 4,
  timeout: 30_000,
  expect: { timeout: 6_000 },
  reporter: process.env.CI ? [["github"], ["list"]] : "list",
  use: { viewport: { width: 1180, height: 760 }, permissions: [] },
});
