import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const BACKEND_URL = process.env.VITE_BACKEND_URL ?? 'http://127.0.0.1:3000';

// Pure SPA: Vite dev server proxies API, health and docs to the Rust backend.
export default defineConfig({
  plugins: [svelte()],
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    proxy: {
      '/api': { target: BACKEND_URL, changeOrigin: false },
      '/health': { target: BACKEND_URL, changeOrigin: false },
      '/openapi.json': { target: BACKEND_URL, changeOrigin: false },
      '/scalar': { target: BACKEND_URL, changeOrigin: false },
    },
  },
  build: {
    target: 'es2022',
    sourcemap: false,
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
});
