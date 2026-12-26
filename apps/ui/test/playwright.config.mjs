import { defineConfig, devices } from '@playwright/test'

// Each worker starts its own mock desk (ui.spec.mjs), so tests run in parallel without sharing state.
export default defineConfig({
  testDir: '.',
  testMatch: /\.spec\.mjs$/,
  outputDir: '../../../output/ui-test/results',
  fullyParallel: true,
  workers: process.env.CI ? 2 : undefined,
  timeout: 15000,
  expect: { timeout: 4000 },
  reporter: [['list']],
  use: { ...devices['Desktop Chrome'], viewport: { width: 1280, height: 800 }, trace: 'retain-on-failure' },
})
