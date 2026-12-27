import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const BACKEND_URL = process.env.VITE_BACKEND_URL ?? 'http://127.0.0.1:3000';
const DEV_PORT = Number(process.env.VITE_DEV_PORT ?? '5173');

// Pure SPA: Vite dev server proxies API, health and docs to the Rust backend.
// Ports are overridable (VITE_DEV_PORT / VITE_BACKEND_URL) so another local
// project can keep using the defaults when they are already taken.
export default defineConfig({
  plugins: [svelte()],
  server: {
    host: '127.0.0.1',
    port: DEV_PORT,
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
