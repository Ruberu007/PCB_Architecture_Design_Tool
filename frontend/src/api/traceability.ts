import { apiRequest } from './client';
import type { TraceWorkspace, TraceTraversal, TraceExport, TraceNode } from '../types/traceability';
const root = (p: string) => `/projects/${encodeURIComponent(p)}/traceability`;
export const traceabilityApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<TraceWorkspace>(`${root(p)}/workspace`, { signal }),
  mutate: (p: string, path: string, body?: unknown, method = 'POST') =>
    apiRequest(`${root(p)}/${path}`, { method, body }),
  traverse: (
    p: string,
    node: TraceNode,
    direction: 'forward' | 'backward',
    depth: number,
    offset: number,
    includeNoncurrent: boolean,
  ) =>
    apiRequest<TraceTraversal>(
      `${root(p)}/${direction}/${encodeURIComponent(node.artifact_type)}/${encodeURIComponent(node.artifact_id)}?depth=${depth}&limit=100&offset=${offset}&include_noncurrent=${includeNoncurrent}`,
    ),
  export: (p: string, format: string, report: string, baselineVersion?: string) =>
    apiRequest<TraceExport>(
      `${root(p)}/export?format=${encodeURIComponent(format)}&report=${encodeURIComponent(report)}${baselineVersion ? `&baseline_version=${encodeURIComponent(baselineVersion)}` : ''}`,
    ),
};
