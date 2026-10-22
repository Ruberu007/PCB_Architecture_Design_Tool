import { apiRequest } from './client';
import type { ComponentsWorkspace, Ranked } from '../types/components';
import type { Locator } from '../types/research';
const root = (p: string) => `/projects/${encodeURIComponent(p)}`;
export const componentsApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<ComponentsWorkspace>(`${root(p)}/component-workspace`, { signal }),
  mutate: (p: string, path: string, body?: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
  comparison: (p: string) => apiRequest<Ranked[]>(`${root(p)}/component-comparison`),
  chunks: (p: string, id: string) =>
    apiRequest<{ index: number; text: string; locator: Locator }[]>(
      `${root(p)}/component-sources/${encodeURIComponent(id)}/chunks`,
    ),
};
