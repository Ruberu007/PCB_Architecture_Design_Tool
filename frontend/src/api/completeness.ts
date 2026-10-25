import { apiRequest } from './client';
import type { CompletenessWorkspace } from '../types/completeness';
const root = (p: string) => `/projects/${encodeURIComponent(p)}/completeness`;
export const completenessApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<CompletenessWorkspace>(`${root(p)}/workspace`, { signal }),
  mutate: (p: string, path: string, body?: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
};
