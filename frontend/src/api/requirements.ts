import { apiRequest } from './client';
import type {
  IssueStatus,
  ProjectRequirement,
  RequirementContent,
  RequirementWorkspace,
  ReviewStatus,
} from '../types/requirements';
const root = (projectId: string) => `/projects/${encodeURIComponent(projectId)}/requirements`;
const item = (projectId: string, id: string) => `${root(projectId)}/${encodeURIComponent(id)}`;
export const requirementsApi = {
  list: (projectId: string, signal?: AbortSignal) =>
    apiRequest<RequirementWorkspace>(root(projectId), { signal }),
  analyze: (projectId: string, text: string) =>
    apiRequest<RequirementWorkspace>(`${root(projectId)}/analyze`, {
      method: 'POST',
      body: { text },
    }),
  create: (projectId: string, content: RequirementContent) =>
    apiRequest<RequirementWorkspace>(root(projectId), { method: 'POST', body: { content } }),
  edit: (projectId: string, r: ProjectRequirement, content: RequirementContent) =>
    apiRequest<RequirementWorkspace>(item(projectId, r.id), {
      method: 'PATCH',
      body: { content, expected_revision: r.revision },
    }),
  review: (projectId: string, r: ProjectRequirement, status: ReviewStatus) =>
    apiRequest<RequirementWorkspace>(`${item(projectId, r.id)}/review`, {
      method: 'POST',
      body: { status, expected_revision: r.revision },
    }),
  delete: (projectId: string, r: ProjectRequirement) =>
    apiRequest<RequirementWorkspace>(item(projectId, r.id), {
      method: 'DELETE',
      body: { expected_revision: r.revision },
    }),
  issue: (projectId: string, id: string, status: IssueStatus, answer: string | null = null) =>
    apiRequest<RequirementWorkspace>(
      `/projects/${encodeURIComponent(projectId)}/requirement-issues/${encodeURIComponent(id)}`,
      { method: 'PATCH', body: { status, answer } },
    ),
  accept: (projectId: string, id: string, content: RequirementContent) =>
    apiRequest<RequirementWorkspace>(
      `/projects/${encodeURIComponent(projectId)}/requirement-issues/${encodeURIComponent(id)}/accept`,
      { method: 'POST', body: { content } },
    ),
};
