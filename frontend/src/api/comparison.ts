import { apiRequest } from './client';
import type {
  ArchitectureInput,
  ComparisonData,
  Criterion,
  RatingInput,
  RiskInput,
  SystemStatus,
  ArchitectureRisk,
} from '../types/comparison';
const root = (p: string) => `/projects/${encodeURIComponent(p)}`;
export const comparisonApi = {
  load: (p: string, signal?: AbortSignal) =>
    apiRequest<ComparisonData>(`${root(p)}/comparison-workspace`, { signal }),
  create: (p: string, input: ArchitectureInput) =>
    apiRequest<{ id: string }>(`${root(p)}/system-architectures`, { method: 'POST', body: input }),
  transition: (p: string, id: string, revision: number, status: SystemStatus) =>
    apiRequest(`${root(p)}/system-architectures/${id}/status`, {
      method: 'PATCH',
      body: { expected_revision: revision, status },
    }),
  edit: (p: string, id: string, input: ArchitectureInput, revision: number, status: SystemStatus) =>
    apiRequest(`${root(p)}/system-architectures/${id}`, {
      method: 'PATCH',
      body: { input, expected_revision: revision, status },
    }),
  fromReferences: (p: string, name: string, reference_ids: string[]) =>
    apiRequest(`${root(p)}/system-architectures/from-references`, {
      method: 'POST',
      body: { name, reference_ids },
    }),
  generate: (p: string) =>
    apiRequest(`${root(p)}/system-architectures/generate`, { method: 'POST' }),
  compare: (p: string, name: string, architecture_ids: string[]) =>
    apiRequest<{ id: string }>(`${root(p)}/comparisons`, {
      method: 'POST',
      body: { name, architecture_ids },
    }),
  criteria: (p: string, id: string, revision: number, criteria: Criterion[]) =>
    apiRequest(`${root(p)}/comparisons/${id}/criteria`, {
      method: 'PUT',
      body: { expected_revision: revision, criteria },
    }),
  rating: (p: string, id: string, input: RatingInput) =>
    apiRequest(`${root(p)}/comparisons/${id}/ratings`, { method: 'PUT', body: input }),
  evaluate: (p: string, id: string) =>
    apiRequest(`${root(p)}/comparisons/${id}/evaluate`, { method: 'POST' }),
  analyze: (p: string, id: string) =>
    apiRequest(`${root(p)}/comparisons/${id}/ai-analysis`, { method: 'POST' }),
  importAiRisk: (p: string, id: string, rid: string, architecture_id: string, risk_index: number) =>
    apiRequest(`${root(p)}/comparisons/${id}/recommendations/${rid}/risks`, {
      method: 'POST',
      body: { architecture_id, risk_index },
    }),
  reviewRecommendation: (p: string, id: string, rid: string, status: string) =>
    apiRequest(`${root(p)}/comparisons/${id}/recommendations/${rid}/review`, {
      method: 'POST',
      body: { status },
    }),
  select: (
    p: string,
    id: string,
    body: {
      comparison_id: string;
      evaluation_id: string;
      expected_fingerprint: string;
      rationale: string;
      acknowledged: boolean;
      known_risks: string[];
      unverified_requirements: string[];
    },
  ) => apiRequest(`${root(p)}/system-architectures/${id}/select`, { method: 'POST', body }),
  risk: (p: string, id: string, input: RiskInput, edit?: ArchitectureRisk) =>
    apiRequest(`${root(p)}/system-architectures/${id}/risks${edit ? `/${edit.id}` : ''}`, {
      method: edit ? 'PATCH' : 'POST',
      body: edit ? { input, expected_revision: edit.revision } : input,
    }),
  riskReview: (p: string, id: string, r: ArchitectureRisk, status: string) =>
    apiRequest(`${root(p)}/system-architectures/${id}/risks/${r.id}/review`, {
      method: 'POST',
      body: { expected_revision: r.revision, status },
    }),
  assumption: (p: string, id: string, aid: string, status: string) =>
    apiRequest(`${root(p)}/system-architectures/${id}/assumptions/${aid}`, {
      method: 'PATCH',
      body: { status },
    }),
  bands: (p: string, body: { medium: number; high: number; critical: number }) =>
    apiRequest(`${root(p)}/comparison-risk-bands`, { method: 'PUT', body }),
};
