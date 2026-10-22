import { apiRequest } from './client';
import type { PowerWorkspace } from '../types/power';
const root = (p: string) => `/projects/${encodeURIComponent(p)}`;
export const powerApi = {
  history: (p: string, id: string) =>
    apiRequest<unknown[]>(`${root(p)}/power-records/${encodeURIComponent(id)}/history`),
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<PowerWorkspace>(`${root(p)}/power-workspace`, { signal }),
  mutate: (p: string, path: string, body?: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
};
