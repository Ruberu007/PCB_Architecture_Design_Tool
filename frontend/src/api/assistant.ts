import { apiRequest } from './client';
import type { ComponentInput } from '../types/components';
export interface OpenPoint {
  key: string;
  title: string;
  detail: string;
}
export interface ReviewNote {
  key: string;
  justification: string;
  known_risk: string;
  corrective_action: string;
}
const root = (p: string) => `/projects/${encodeURIComponent(p)}/assistant`;
/** Drafts only. The backend saves nothing for these two requests. */
export const assistantApi = {
  parts: (p: string, functional_block_id: string) =>
    apiRequest<{
      parts: { component: ComponentInput; reason: string }[];
      refused: { part: string; why: string }[];
    }>(`${root(p)}/parts`, { method: 'POST', body: { functional_block_id } }),
  notes: (p: string, stage: string, items: OpenPoint[]) =>
    apiRequest<{ notes: ReviewNote[] }>(`${root(p)}/review-notes`, {
      method: 'POST',
      body: { stage, items },
    }),
};
