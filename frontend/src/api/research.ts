import { apiRequest } from './client';
import type {
  ResearchWorkspace,
  ResearchConfiguration,
  ResearchSource,
  Locator,
} from '../types/research';
const path = (project: string) => `/projects/${encodeURIComponent(project)}`;
export const researchApi = {
  list: (project: string, signal?: AbortSignal) =>
    apiRequest<ResearchWorkspace>(`${path(project)}/research`, { signal }),
  config: (signal?: AbortSignal) =>
    apiRequest<ResearchConfiguration>('/research/config', { signal }),
  start: (project: string, requirement_ids: string[]) =>
    apiRequest<{ session_id: string }>(`${path(project)}/research`, {
      method: 'POST',
      body: { requirement_ids },
    }),
  import: (project: string, requirement_ids: string[], urls: string[]) =>
    apiRequest<{ session_id: string }>(`${path(project)}/sources/import`, {
      method: 'POST',
      body: { requirement_ids, urls },
    }),
  source: (project: string, id: string, signal?: AbortSignal) =>
    apiRequest<{
      source: ResearchSource;
      chunks: { index: number; text: string; locator: Locator }[];
    }>(`${path(project)}/sources/${encodeURIComponent(id)}`, { signal }),
  review: (
    project: string,
    kind: 'sources' | 'evidence' | 'architectures',
    id: string,
    revision: number,
    status: string,
    claim?: string,
  ) => {
    const action =
      kind === 'sources'
        ? 'review'
        : status === 'APPROVED' || status === 'ENGINEER_APPROVED'
          ? 'approve'
          : status === 'REJECTED' || status === 'ENGINEER_REJECTED'
            ? 'reject'
            : '';
    return apiRequest<{ saved: boolean }>(
      `${path(project)}/${kind}/${encodeURIComponent(id)}${action ? `/${action}` : ''}`,
      {
        method: action ? 'POST' : 'PATCH',
        body:
          kind === 'sources' || !action
            ? { expected_revision: revision, status, ...(claim === undefined ? {} : { claim }) }
            : { expected_revision: revision },
      },
    );
  },
};
