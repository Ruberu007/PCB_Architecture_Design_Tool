import { createContext, useContext } from 'react';
import type {
  CreateProject,
  EngineeringRequirement,
  HumanDecision,
  Project,
  ProjectMetadata,
} from '../types/domain';
export interface DraftVersion {
  id: string;
  lineageId: string;
  name: string;
  description: string;
  savedAt: string;
  requirements: string;
  isDemo: boolean;
}
export interface WorkspaceState {
  projects: Project[];
  project: Project | null;
  isDemo: boolean;
  loading: boolean;
  error: string;
  selectProject: (id: string) => void;
  refreshProjects: () => Promise<void>;
  /** Saves into the selected project. Leave `requirements` out to keep the stored text. */
  updateProject: (name: string, description: string, requirements?: string) => Promise<void>;
  /** True when the editor differs from the saved project. */
  draftChanged: boolean;
  createProject: (input: CreateProject) => Promise<Project>;
  draft: CreateProject;
  updateDraft: (draft: CreateProject) => void;
  versions: DraftVersion[];
  saveDemoDraft: () => void;
  requirements: EngineeringRequirement[];
  setRequirements: (values: EngineeringRequirement[]) => void;
  comparisonIds: string[];
  setComparisonIds: (ids: string[]) => void;
  selectedArchitectureId: string | null;
  selectArchitecture: (id: string) => void;
  decisions: Record<string, HumanDecision>;
  decideComponent: (id: string, blockId: string, decision: HumanDecision) => void;
  metadata: ProjectMetadata;
  saveMetadata: (values: ProjectMetadata) => void;
  notice: string;
  notify: (message: string) => void;
}
export const WorkspaceContext = createContext<WorkspaceState | null>(null);
export function useWorkspace() {
  const value = useContext(WorkspaceContext);
  if (!value) throw new Error('Workspace provider is missing');
  return value;
}
