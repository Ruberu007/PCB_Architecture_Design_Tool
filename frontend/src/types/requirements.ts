import type { EvidenceState } from './domain';
export const requirementCategories = [
  'SYSTEM',
  'FUNCTIONAL',
  'PROCESSING',
  'POWER',
  'BATTERY',
  'CHARGING',
  'CELLULAR',
  'GNSS',
  'BLE',
  'WIFI',
  'RF',
  'INTERFACE',
  'SENSOR',
  'STORAGE',
  'SECURITY',
  'MECHANICAL',
  'ENVIRONMENTAL',
  'THERMAL',
  'REGULATORY',
  'MANUFACTURING',
  'COST',
  'FIRMWARE',
  'USER_INTERFACE',
  'RELIABILITY',
  'TEST',
  'OTHER',
] as const;
export const requirementTypes = [
  'BOOLEAN',
  'NUMERIC',
  'RANGE',
  'ENUM',
  'TEXT',
  'INTERFACE',
  'DIMENSION',
  'DURATION',
  'QUANTITY',
] as const;
export const priorities = ['MANDATORY', 'HIGH', 'MEDIUM', 'LOW', 'OPTIONAL', 'UNRESOLVED'] as const;
export type RequirementCategory = (typeof requirementCategories)[number];
export type RequirementType = (typeof requirementTypes)[number];
export type RequirementPriority = (typeof priorities)[number];
export type Origin = 'USER_STATED' | 'AI_INFERRED' | 'ENGINEER_ADDED';
export type ReviewStatus =
  'PENDING_REVIEW' | 'APPROVED' | 'REJECTED' | 'NEEDS_CLARIFICATION' | 'MODIFIED_BY_ENGINEER';
export type RequirementValue =
  | { kind: 'NUMBER'; value: number }
  | { kind: 'BOOLEAN'; value: boolean }
  | { kind: 'TEXT'; value: string }
  | { kind: 'RANGE'; value: { minimum: number; maximum: number } }
  | { kind: 'LIST'; value: string[] }
  | { kind: 'DIMENSIONS'; value: number[] };
export interface RequirementContent {
  category: RequirementCategory;
  title: string;
  description: string;
  requirement_type: RequirementType;
  target: RequirementValue | null;
  unit: string | null;
  tolerance: number | null;
  minimum: number | null;
  maximum: number | null;
  priority: RequirementPriority;
}
/** Milestone 2 HTTP DTO; demo fixtures retain their separate Milestone 1 presentation model. */
export interface ProjectRequirement {
  id: string;
  project_id: string;
  analysis_id: string | null;
  content: RequirementContent;
  origin: Origin;
  confidence: 'HIGH' | 'MEDIUM' | 'LOW' | null;
  verification_status: EvidenceState;
  review_status: ReviewStatus;
  rationale: string;
  source_text: string;
  assumptions: string[];
  dependencies: string[];
  revision: number;
  content_revision: number;
  created_at: string;
  updated_at: string;
}
export type IssueStatus =
  'OPEN' | 'ANSWERED' | 'DISMISSED' | 'NOT_APPLICABLE' | 'ACCEPTED' | 'REJECTED';
export interface RequirementIssue {
  id: string;
  analysis_id: string;
  kind: 'MISSING_INFORMATION' | 'AMBIGUITY' | 'ASSUMPTION';
  category: RequirementCategory;
  source_text: string;
  question: string;
  reason: string;
  importance: RequirementPriority;
  status: IssueStatus;
  answer: string | null;
}
export interface RequirementConflict {
  id: string;
  requirement_ids: string[];
  reason: string;
  method: 'AI_SUGGESTED' | 'RULE_DETECTED';
}
export interface RequirementAnalysis {
  id: string;
  project_id: string;
  source_text: string;
  provider: string;
  model: string;
  prompt_version: string;
  summary: string;
  created_at: string;
}
export interface RequirementWorkspace {
  requirements: ProjectRequirement[];
  analyses: RequirementAnalysis[];
  missing_information: RequirementIssue[];
  ambiguities: RequirementIssue[];
  assumptions: RequirementIssue[];
  conflicts: RequirementConflict[];
}
export const emptyRequirementWorkspace: RequirementWorkspace = {
  requirements: [],
  analyses: [],
  missing_information: [],
  ambiguities: [],
  assumptions: [],
  conflicts: [],
};
export function formatRequirementTarget(content: RequirementContent): string {
  const target = content.target;
  if (content.minimum !== null || content.maximum !== null)
    return [
      content.minimum !== null ? `≥ ${content.minimum}` : '',
      content.maximum !== null ? `≤ ${content.maximum}` : '',
    ]
      .filter(Boolean)
      .join(' · ');
  if (!target) return 'Not specified';
  if (target.kind === 'RANGE') return `${target.value.minimum} to ${target.value.maximum}`;
  if (target.kind === 'DIMENSIONS') return target.value.join(' × ');
  if (target.kind === 'LIST') return target.value.join(', ');
  if (target.kind === 'BOOLEAN') return target.value ? 'Required' : 'Not required';
  return String(target.value);
}

export const newRequirement: RequirementContent = {
  category: 'SYSTEM',
  title: '',
  description: '',
  requirement_type: 'TEXT',
  target: null,
  unit: null,
  tolerance: null,
  minimum: null,
  maximum: null,
  priority: 'UNRESOLVED',
};
