import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// Development only. A production deployment would need its own server or reverse proxy.
const apiTarget = process.env.API_PROXY_TARGET ?? 'http://127.0.0.1:3000';

export default defineConfig({
  plugins: [react()],
  server: {
    // Reachable for remote development. The API has no authentication, and neither does this.
    host: '0.0.0.0',
    port: 5173,
    strictPort: true,
    proxy: {
      '^/api/': {
        target: apiTarget,
        rewrite: (path) => path.replace(/^\/api/, ''),
      },
    },
  },
  test: {
    environment: 'jsdom',
    setupFiles: './src/test/setup.ts',
  },
});
