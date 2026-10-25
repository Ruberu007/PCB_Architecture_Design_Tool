import { apiRequest } from './client';
import { runtime } from '../config';
import type { DiagramWorkspace, DiagramDetail } from '../types/diagrams';
const root = (p: string) => `/projects/${encodeURIComponent(p)}`;
export const diagramApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<DiagramWorkspace>(`${root(p)}/diagrams`, { signal }),
  detail: (p: string, id: string) =>
    apiRequest<DiagramDetail>(`${root(p)}/diagrams/${encodeURIComponent(id)}`),
  mutate: (p: string, path: string, body: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
  download: async (p: string, path: string, name: string) => {
    const r = await fetch(`${runtime.apiBaseUrl}/api${root(p)}/${path}`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
      signal: AbortSignal.timeout(60000),
    });
    if (!r.ok) {
      const v = await r.json();
      throw new Error(v.error?.message || 'Export failed');
    }
    const blob = await r.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = name;
    a.click();
    URL.revokeObjectURL(url);
  },
};
