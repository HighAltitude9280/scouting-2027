import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { VitePWA } from 'vite-plugin-pwa';

// Served from GitHub Pages at /scouting-2027/.
export default defineConfig({
  base: '/scouting-2027/',
  plugins: [
    react(),
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['snapshot/*.json', 'icon.svg'],
      manifest: {
        name: 'Scouting HighAltitude 26333',
        short_name: 'Scouting 26333',
        description: 'Scouting FTC BIOBUZZ sin conexión',
        lang: 'es',
        display: 'standalone',
        orientation: 'landscape',
        background_color: '#0b0d12',
        theme_color: '#0b0d12',
        start_url: '/scouting-2027/',
        icons: [{ src: 'icon.svg', sizes: 'any', type: 'image/svg+xml', purpose: 'any' }],
      },
      workbox: {
        globPatterns: ['**/*.{js,css,html,svg,json}'],
        navigateFallback: '/scouting-2027/index.html',
        // The Rust app lives under /v2/ with its own service worker.
        navigateFallbackDenylist: [/^\/scouting-2027\/v2\//],
        globIgnores: ['v2/**'],
      },
    }),
  ],
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
});
