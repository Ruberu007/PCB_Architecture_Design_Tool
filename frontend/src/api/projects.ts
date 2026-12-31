import { apiRequest } from './client';
import type { CreateProject, Project } from '../types/domain';

export const projectsApi = {
  update: (
    id: string,
    body: {
      name: string;
      description: string;
      natural_language_requirements?: string;
      expected_revision: number;
    },
  ) => apiRequest<Project>(`/projects/${encodeURIComponent(id)}`, { method: 'PATCH', body }),
  list: () => apiRequest<Project[]>('/projects'),
  get: (id: string) => apiRequest<Project>(`/projects/${encodeURIComponent(id)}`),
  create: (body: CreateProject) => apiRequest<Project>('/projects', { method: 'POST', body }),
};
