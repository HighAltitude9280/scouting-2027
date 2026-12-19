import { defineConfig } from '@playwright/test';
import base from './playwright.config';

// Same e2e stories, run against the Rust/Leptos app served at /scouting-2027/v2/.
export default defineConfig({
  ...base,
  testIgnore: [...(process.env.SYNC_API ? [] : ['**/sync.spec.ts']), ...(process.env.CAPTURAS ? [] : ['**/capturas.spec.ts'])],
  use: { ...base.use, baseURL: 'http://localhost:4173/scouting-2027/v2/' },
  webServer: {
    command: 'npm run build && npm run build:v2 && npm run preview',
    url: 'http://localhost:4173/scouting-2027/v2/',
    reuseExistingServer: !process.env.CI,
    timeout: 600_000,
  },
});
