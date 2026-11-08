// QA3 mirror of frontend/vite.config.ts. Differences: cache and build output go to an external scratch directory.
import react from '../../../frontend/node_modules/@vitejs/plugin-react/dist/index.js';
import tailwindcss from '../../../frontend/node_modules/@tailwindcss/vite/dist/index.mjs';
import { fileURLToPath } from 'node:url';
const F = fileURLToPath(new URL('../../../frontend/', import.meta.url));
export default {
  root: F,
  base: '/',
  cacheDir: process.env.QA3_VITE_CACHE,
  plugins: [react(), tailwindcss()],
  server: { port: Number(process.env.QA3_VITE_PORT || 5174), strictPort: true, host: '127.0.0.1' },
  preview: { port: Number(process.env.QA3_VITE_PORT || 5174), strictPort: true, host: '127.0.0.1' },
  build: { outDir: process.env.QA3_DIST, emptyOutDir: true },
  clearScreen: false,
};
