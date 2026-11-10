/// <reference types="vite/client" />

interface Window {
  __PCB_DESKTOP__?: Readonly<{
    apiBaseUrl: string;
    sessionToken: string;
    version: string;
    firstRun: boolean;
  }>;
  __TAURI__?: {
    core: { invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown> };
  };
}
