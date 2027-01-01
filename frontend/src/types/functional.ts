import type { Selection } from './comparison';
import type { ProjectRequirement } from './requirements';
import type { ResearchEvidence, ResearchSource } from './research';
export const categories = [
  'PROCESSING',
  'CELLULAR',
  'GNSS',
  'BLE',
  'WIFI',
  'RF',
  'POWER',
  'BATTERY',
  'CHARGING',
  'PROTECTION',
  'INTERFACE',
  'SENSOR',
  'STORAGE',
  'SECURITY',
  'CLOCK',
  'RESET',
  'DEBUG',
  'USER_INTERFACE',
  'ACTUATOR',
  'ANALOG',
  'DIGITAL',
  'ISOLATION',
  'COMMUNICATION',
  'MECHANICAL_INTERFACE',
  'OTHER',
] as const;
export const blockRoles = [
  'PRIMARY_FUNCTION',
  'SUPPORTING_FUNCTION',
  'INTERFACE_FUNCTION',
  'PROTECTION_FUNCTION',
  'INFRASTRUCTURE_FUNCTION',
] as const;
export const necessities = ['REQUIRED', 'CONDITIONALLY_REQUIRED', 'OPTIONAL'] as const;
export const integrations = ['INTEGRATED', 'EXTERNAL', 'UNDECIDED'] as const;
export const dependencyTypes = [
  'REQUIRES',
  'SUPPLIES',
  'CONTROLS',
  'COMMUNICATES_WITH',
  'CLOCKS',
  'RESETS',
  'PROTECTS',
  'MEASURES',
  'OTHER',
] as const;
export const interfaceTypes = [
  'UART',
  'SPI',
  'I2C',
  'USB',
  'CAN',
  'CAN_FD',
  'ETHERNET',
  'GPIO',
  'PWM',
  'ADC',
  'DAC',
  'I2S',
  'SDIO',
  'PCIE',
  'LVDS',
  'RF',
  'ANALOG',
  'DIGITAL',
  'POWER',
  'CLOCK',
  'RESET',
  'SWD',
  'JTAG',
  'OTHER',
] as const;
export const directions = ['INPUT', 'OUTPUT', 'BIDIRECTIONAL', 'UNSPECIFIED'] as const;
export const reviews = [
  'DRAFT',
  'PENDING_REVIEW',
  'APPROVED',
  'REJECTED',
  'NEEDS_CLARIFICATION',
  'SUPERSEDED',
] as const;
export const origins = [
  'REQUIREMENT_DERIVED',
  'ARCHITECTURE_DERIVED',
  'EVIDENCE_DERIVED',
  'AI_SUGGESTED',
  'ENGINEER_ADDED',
] as const;
export const issueStatuses = [
  'OPEN',
  'UNDER_REVIEW',
  'RESOLVED',
  'ACCEPTED_RISK',
  'NOT_APPLICABLE',
] as const;
export type Review = (typeof reviews)[number];
export type Origin = (typeof origins)[number];
export interface BlockInput {
  name: string;
  description: string;
  category: (typeof categories)[number];
  roles: (typeof blockRoles)[number][];
  necessity: (typeof necessities)[number];
  integration: (typeof integrations)[number];
  integrated_into: string | null;
  parent_block_id: string | null;
  reason: string;
  requirement_ids: string[];
  evidence_ids: string[];
  capability_ids: string[];
  assumptions: string[];
  limitations: string[];
}
export interface FunctionalBlock extends BlockInput {
  id: string;
  project_id: string;
  architecture_id: string;
  selection_id: string;
  origin: Origin;
  status: Review;
  revision: number;
  created_at: string;
  updated_at: string;
  original: BlockInput;
  review_required: boolean;
  verification_status: string;
}
export interface DependencyInput {
  source_block_id: string;
  target_block_id: string;
  dependency_type: (typeof dependencyTypes)[number];
  necessity: (typeof necessities)[number];
  reason: string;
  evidence_ids: string[];
}
export interface Dependency extends DependencyInput {
  id: string;
  origin: Origin;
  status: Review;
  revision: number;
}
export interface Parameter {
  name: string;
  value: string | null;
  unit: string | null;
  evidence_ids: string[];
}
export interface InterfaceInput {
  source_block_id: string;
  target_block_id: string;
  interface_type: (typeof interfaceTypes)[number];
  direction: (typeof directions)[number];
  description: string;
  parameters: Parameter[];
  evidence_ids: string[];
  assumptions: string[];
}
export interface FunctionalInterface extends InterfaceInput {
  id: string;
  origin: Origin;
  status: Review;
  revision: number;
}
export interface Allocation {
  id: string;
  block_id: string;
  requirement_id: string;
  reason: string;
  partial: boolean;
  evidence_ids: string[];
  origin: Origin;
  status: Review;
  revision: number;
}
export interface AllocationRow {
  requirement_id: string;
  title: string;
  mandatory: boolean;
  block_ids: string[];
  evidence_ids: string[];
  status: string;
  explanation: string;
}
export interface FunctionalIssue {
  id: string;
  category: string;
  severity: string;
  description: string;
  block_ids: string[];
  requirement_ids: string[];
  evidence_ids: string[];
  origin: string;
  status: (typeof issueStatuses)[number];
  rationale: string;
  suggested_category: (typeof categories)[number] | null;
  suggested_name: string | null;
}
export interface FunctionalBaseline {
  id: string;
  project_id: string;
  selection_id: string;
  architecture_id: string;
  fingerprint: string;
  status: string;
  rationale: string;
  acknowledged: boolean;
  actor: string;
  created_at: string;
  blocks: FunctionalBlock[];
  dependencies: Dependency[];
  interfaces: FunctionalInterface[];
  allocations: Allocation[];
  issues: FunctionalIssue[];
  assumptions: string[];
  requirement_revisions: [string, number][];
  evidence_revisions: [string, number][];
}
export interface FunctionalWorkspace {
  issue_review_history?: {
    issue_id: string;
    selection_id: string;
    status: string;
    rationale: string;
    applicable: boolean;
  }[];
  selection: Selection | null;
  selection_current: boolean;
  fingerprint: string;
  blocks: FunctionalBlock[];
  dependencies: Dependency[];
  interfaces: FunctionalInterface[];
  allocations: Allocation[];
  allocation_matrix: AllocationRow[];
  issues: FunctionalIssue[];
  validations: {
    id: string;
    fingerprint: string;
    created_at: string;
    issues: FunctionalIssue[];
    allocations: AllocationRow[];
  }[];
  baselines: FunctionalBaseline[];
  approved_requirements: ProjectRequirement[];
  evidence: ResearchEvidence[];
  sources: ResearchSource[];
  decomposition_runs: {
    id: string;
    origin: Origin;
    provider: string | null;
    model: string | null;
    created_at: string;
    assumptions: string[];
    risks: string[];
    missing_capabilities: string[];
  }[];
}
export const emptyFunctional: FunctionalWorkspace = {
  selection: null,
  selection_current: false,
  fingerprint: '',
  blocks: [],
  dependencies: [],
  interfaces: [],
  allocations: [],
  allocation_matrix: [],
  issues: [],
  validations: [],
  baselines: [],
  approved_requirements: [],
  evidence: [],
  sources: [],
  decomposition_runs: [],
};
export const emptyBlock: BlockInput = {
  name: '',
  description: '',
  category: 'OTHER',
  roles: ['PRIMARY_FUNCTION'],
  necessity: 'CONDITIONALLY_REQUIRED',
  integration: 'UNDECIDED',
  integrated_into: null,
  parent_block_id: null,
  reason: '',
  requirement_ids: [],
  evidence_ids: [],
  capability_ids: [],
  assumptions: [],
  limitations: [],
};
