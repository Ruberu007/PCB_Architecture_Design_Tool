import { apiRequest } from './client';
import type { CreateProject, Project } from '../types/domain';

export const projectsApi = {
  list: () => apiRequest<Project[]>('/projects'),
  get: (id: string) => apiRequest<Project>(`/projects/${encodeURIComponent(id)}`),
  create: (body: CreateProject) => apiRequest<Project>('/projects', { method: 'POST', body }),
};
