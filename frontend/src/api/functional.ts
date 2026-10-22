import { apiRequest } from './client';
import type {
  BlockInput,
  DependencyInput,
  InterfaceInput,
  FunctionalWorkspace,
  Review,
  FunctionalIssue,
} from '../types/functional';
const root = (p: string) => `/projects/${encodeURIComponent(p)}`;

const blockInput = ({
  name,
  description,
  category,
  roles,
  necessity,
  integration,
  integrated_into,
  parent_block_id,
  reason,
  requirement_ids,
  evidence_ids,
  capability_ids,
  assumptions,
  limitations,
}: BlockInput): BlockInput => ({
  name,
  description,
  category,
  roles,
  necessity,
  integration,
  integrated_into,
  parent_block_id,
  reason,
  requirement_ids,
  evidence_ids,
  capability_ids,
  assumptions,
  limitations,
});
const dependencyInput = ({
  source_block_id,
  target_block_id,
  dependency_type,
  necessity,
  reason,
  evidence_ids,
}: DependencyInput): DependencyInput => ({
  source_block_id,
  target_block_id,
  dependency_type,
  necessity,
  reason,
  evidence_ids,
});
const interfaceInput = ({
  source_block_id,
  target_block_id,
  interface_type,
  direction,
  description,
  parameters,
  evidence_ids,
  assumptions,
}: InterfaceInput): InterfaceInput => ({
  source_block_id,
  target_block_id,
  interface_type,
  direction,
  description,
  parameters,
  evidence_ids,
  assumptions,
});

export const functionalApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<FunctionalWorkspace>(`${root(p)}/functional-workspace`, { signal }),
  block: (p: string, input: BlockInput, id?: string, revision?: number) =>
    apiRequest<{ id: string }>(`${root(p)}/functional-blocks${id ? `/${id}` : ''}`, {
      method: id ? 'PATCH' : 'POST',
      body: id ? { input: blockInput(input), expected_revision: revision } : blockInput(input),
    }),
  blockReview: (p: string, id: string, expected_revision: number, status: Review) =>
    apiRequest(`${root(p)}/functional-blocks/${id}/review`, {
      method: 'POST',
      body: { expected_revision, status },
    }),
  delete: (p: string, id: string, expected_revision: number) =>
    apiRequest(`${root(p)}/functional-blocks/${id}`, {
      method: 'DELETE',
      body: { expected_revision },
    }),
  generate: (p: string, ai: boolean) =>
    apiRequest(`${root(p)}/functional-blocks/${ai ? 'generate' : 'derive'}`, { method: 'POST' }),
  dependency: (p: string, input: DependencyInput, id?: string, revision?: number) =>
    apiRequest(`${root(p)}/functional-dependencies${id ? `/${id}` : ''}`, {
      method: id ? 'PATCH' : 'POST',
      body: id
        ? { input: dependencyInput(input), expected_revision: revision }
        : dependencyInput(input),
    }),
  interface: (p: string, input: InterfaceInput, id?: string, revision?: number) =>
    apiRequest(`${root(p)}/functional-interfaces${id ? `/${id}` : ''}`, {
      method: id ? 'PATCH' : 'POST',
      body: id
        ? { input: interfaceInput(input), expected_revision: revision }
        : interfaceInput(input),
    }),
  review: (
    p: string,
    kind: 'dependencies' | 'interfaces' | 'allocations',
    id: string,
    expected_revision: number,
    status: Review,
  ) =>
    apiRequest(`${root(p)}/functional-${kind}/${id}/review`, {
      method: 'POST',
      body: { expected_revision, status },
    }),
  allocation: (
    p: string,
    body: {
      block_id: string;
      requirement_id: string;
      reason: string;
      partial: boolean;
      evidence_ids: string[];
    },
  ) => apiRequest(`${root(p)}/functional-allocations`, { method: 'PUT', body }),
  issueReview: (p: string, id: string, status: FunctionalIssue['status'], rationale: string) =>
    apiRequest(`${root(p)}/functional-issues/${id}/review`, {
      method: 'POST',
      body: { status, rationale },
    }),
  validate: (p: string) =>
    apiRequest(`${root(p)}/functional-architecture/validate`, { method: 'POST' }),
  approve: (p: string, expected_fingerprint: string, rationale: string, acknowledged: boolean) =>
    apiRequest(`${root(p)}/functional-architecture/approve`, {
      method: 'POST',
      body: { expected_fingerprint, rationale, acknowledged },
    }),
  history: (p: string, id: string) =>
    apiRequest<unknown[]>(`${root(p)}/functional-blocks/${id}/history`),
};
