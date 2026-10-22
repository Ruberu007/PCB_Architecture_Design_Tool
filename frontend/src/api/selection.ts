import { apiRequest } from './client';
import type { SelectionWorkspace } from '../types/selection';
const root = (p: string) => `/projects/${encodeURIComponent(p)}/component-selection`;
export const selectionApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<SelectionWorkspace>(`${root(p)}/workspace`, { signal }),
  mutate: (p: string, path: string, body?: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
  history: (p: string) =>
    apiRequest<
      {
        id: string;
        entity_id: string;
        entity_kind: string;
        action: string;
        actor: string;
        rationale: string;
        created_at: string;
      }[]
    >(`${root(p)}/history`),
};
