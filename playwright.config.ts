import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'e2e',
  // Sync needs the v2 app and the API; it runs from tools/api_test.sh.
  testIgnore: ['**/sync.spec.ts', '**/board.spec.ts', '**/capturas.spec.ts', '**/layout.spec.ts', '**/v3.spec.ts'],
  timeout: 60_000,
  fullyParallel: true,
  reporter: [['list']],
  use: {
    baseURL: 'http://localhost:4173/scouting-2027/',
    viewport: { width: 1180, height: 820 }, // iPad Air, landscape
    hasTouch: true,
    trace: 'off',
  },
  webServer: {
    command: 'npm run build && npm run preview',
    url: 'http://localhost:4173/scouting-2027/',
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
