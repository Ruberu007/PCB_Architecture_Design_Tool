// QA2 mirror of frontend/vite.config.ts. Differences: cache and build output go to the scratch directory.
import react from '../../../../../frontend/node_modules/@vitejs/plugin-react/dist/index.js';
import tailwindcss from '../../../../../frontend/node_modules/@tailwindcss/vite/dist/index.mjs';
import { fileURLToPath } from 'node:url';
const F = fileURLToPath(new URL('../../../../../frontend/', import.meta.url));
export default {
  root: F,
  base: '/',
  cacheDir: process.env.QA2_VITE_CACHE,
  plugins: [react(), tailwindcss()],
  server: { port: 5173, strictPort: true },
  preview: { port: 5173, strictPort: true, host: '127.0.0.1' },
  build: { outDir: process.env.QA2_DIST, emptyOutDir: true },
  clearScreen: false,
};
