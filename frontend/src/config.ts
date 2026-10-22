const rawBaseUrl = import.meta.env.VITE_API_BASE_URL?.trim();

export const runtime = {
  apiBaseUrl: rawBaseUrl?.replace(/\/$/, '') || '',
  // An unconfigured static build is a preview and never probes local services.
  demoMode: import.meta.env.VITE_DEMO_MODE === 'true' || !rawBaseUrl,
};
