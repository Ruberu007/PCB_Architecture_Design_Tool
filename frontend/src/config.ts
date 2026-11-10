const desktop = window.__PCB_DESKTOP__;
const rawBaseUrl = desktop?.apiBaseUrl || import.meta.env.VITE_API_BASE_URL?.trim();
export const runtime = {
  apiBaseUrl: rawBaseUrl?.replace(/\/$/, '') || '',
  demoMode: !desktop && (import.meta.env.VITE_DEMO_MODE === 'true' || !rawBaseUrl),
};
