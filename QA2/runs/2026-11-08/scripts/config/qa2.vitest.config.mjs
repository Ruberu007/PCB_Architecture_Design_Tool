// QA2 mirror of frontend/vitest.config.ts. Only difference: caches go to the scratch directory.
import react from '../../../../../frontend/node_modules/@vitejs/plugin-react/dist/index.js';
import { fileURLToPath } from 'node:url';
const F = fileURLToPath(new URL('../../../../../frontend/', import.meta.url));
export default {
  root: F,
  cacheDir: process.env.QA2_VITE_CACHE,
  plugins: [react()],
  test: { environment: 'jsdom', maxWorkers: 1, setupFiles: ['./src/test/setup.ts'], restoreMocks: true, clearMocks: true },
};
