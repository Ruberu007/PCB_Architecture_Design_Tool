import { emptyComponents } from './components';
import type {
  ComponentsWorkspace,
  ElectronicComponent,
  ComponentParameter,
  Evaluation,
} from './components';
export interface SelectionInput {
  component_id: string;
  status: string;
  role: string;
  origin: string;
  quantity: number;
  rationale: string;
  evidence_ids: string[];
  acknowledged_unknowns: boolean;
  reference_designators: string[];
}
export interface AllocationInput {
  selection_id: string;
  block_id: string;
  allocation_type: string;
  status: string;
  capability_description: string;
  rationale: string;
  evidence_ids: string[];
}
export interface DecisionInput {
  selection_id: string;
  decision_type: string;
  rationale: string;
  alternatives_considered: string[];
  tradeoffs: string[];
  known_risks: string[];
  unresolved_questions: string[];
  evidence_ids: string[];
}
export interface AlternativeInput {
  selection_id: string;
  component_id: string;
  status: string;
  classification: string;
  substitution_constraints: string[];
  evidence_ids: string[];
  rationale: string;
}
export interface DependencyInput {
  requirement_key: string | null;
  selection_id: string;
  dependency_type: string;
  description: string;
  related_block_id: string | null;
  related_selection_id: string | null;
  allocation_id: string | null;
  integrated: boolean;
  status: string;
  evidence_ids: string[];
  rationale: string;
}
export interface ExceptionInput {
  issue_key: string;
  exception_type: string;
  requirement_ids: string[];
  selection_id: string | null;
  technical_justification: string;
  known_risk: string;
  corrective_action: string;
}
export interface IssueReviewInput {
  issue_key: string;
  status: string;
  rationale: string;
}
export interface SelectionRecord<T> {
  id: string;
  project_id: string;
  input: T;
  revision: number;
  upstream_stamp: string;
  actor: string;
  created_at: string;
  updated_at: string;
  deleted: boolean;
}
export type Selection = SelectionRecord<SelectionInput>;
export type Allocation = SelectionRecord<AllocationInput>;
export type Decision = SelectionRecord<DecisionInput>;
export type Alternative = SelectionRecord<AlternativeInput>;
export type Dependency = SelectionRecord<DependencyInput>;
export type Exception = SelectionRecord<ExceptionInput>;
export type IssueReview = SelectionRecord<IssueReviewInput>;
export type Kind =
  | 'selections'
  | 'allocations'
  | 'decisions'
  | 'alternatives'
  | 'dependencies'
  | 'exceptions'
  | 'issue-reviews';
export type SelectionEntity =
  Selection | Allocation | Decision | Alternative | Dependency | Exception | IssueReview;
export interface SelectionIssue {
  key: string;
  issue_type: string;
  severity: string;
  description: string;
  selection_id: string | null;
  block_ids: string[];
  requirement_ids: string[];
  component_ids: string[];
  evidence_ids: string[];
  origin: string;
  status: string;
  blocking: boolean;
  waivable: boolean;
  exception_id: string | null;
}
export interface Completeness {
  block_id: string;
  status: string;
  selection_ids: string[];
  rationale: string;
}
export interface PowerImpact {
  selection_id: string;
  power_baseline_id: string | null;
  rail_ids: string[];
  load_ids: string[];
  status: string;
  observed_differences: string[];
  proposed_updates: string[];
  evidence_ids: string[];
}
export interface IntegrationCheck {
  key: string;
  selection_id: string;
  dependency_type: string;
  description: string;
  related_block_id: string | null;
  status: string;
  evidence_ids: string[];
}
export interface SelectionSummary {
  functional_blocks: number;
  implemented: number;
  partial: number;
  not_implemented: number;
  not_verified: number;
  component_types: number;
  physical_components: number;
  power_review_required: number;
  critical_issues: number;
}
export interface SelectionValidation {
  id: string;
  fingerprint: string;
  status: string;
  can_approve: boolean;
  summary: SelectionSummary;
  completeness: Completeness[];
  issues: SelectionIssue[];
  integration: IntegrationCheck[];
  power_impacts: PowerImpact[];
  created_at: string;
}
export interface SelectionBaseline {
  id: string;
  project_id: string;
  version: number;
  fingerprint: string;
  architecture_id: string;
  functional_baseline_id: string;
  power_baseline_id: string;
  candidate_baseline_id: string;
  approval_status: string;
  approved_by: string;
  approved_at: string;
  rationale: string;
  validation: SelectionValidation;
  selections: Selection[];
  instances?: {
    id: string;
    selection_id: string;
    component_id: string;
    ordinal: number;
    reference_designator: string | null;
  }[];
  allocations: Allocation[];
  alternatives: Alternative[];
  dependencies: Dependency[];
  decisions: Decision[];
  exceptions: Exception[];
  components: ElectronicComponent[];
  parameters: ComponentParameter[];
  evaluations: Evaluation[];
}
export interface AdvisoryReview {
  id: string;
  fingerprint: string;
  status: string;
  input: {
    selection_id: string;
    strengths: string[];
    weaknesses: string[];
    integration_risks: string[];
    power_impacts: string[];
    missing_information: string[];
    alternative_considerations: string[];
    evidence_ids: string[];
  };
  created_at: string;
}
export interface SelectionWorkspace {
  prerequisite_met: boolean;
  prerequisite_message: string;
  fingerprint: string;
  upstream_stamp: string;
  technical_stamp: string;
  candidates: ComponentsWorkspace;
  candidate_baseline_id: string | null;
  architecture_id: string | null;
  selections: Selection[];
  instances?: {
    id: string;
    selection_id: string;
    component_id: string;
    ordinal: number;
    reference_designator: string | null;
  }[];
  allocations: Allocation[];
  decisions: Decision[];
  alternatives: Alternative[];
  dependencies: Dependency[];
  exceptions: Exception[];
  issue_reviews: IssueReview[];
  validation: SelectionValidation;
  saved_validations: SelectionValidation[];
  baselines: SelectionBaseline[];
  ai_reviews: AdvisoryReview[];
}

export const emptySelectionWorkspace: SelectionWorkspace = {
  prerequisite_met: false,
  prerequisite_message: 'Current approved engineering and reviewed candidate baselines required',
  fingerprint: '',
  upstream_stamp: '',
  technical_stamp: '',
  candidates: emptyComponents,
  candidate_baseline_id: null,
  architecture_id: null,
  selections: [],
  allocations: [],
  decisions: [],
  alternatives: [],
  dependencies: [],
  exceptions: [],
  issue_reviews: [],
  validation: {
    id: '',
    fingerprint: '',
    status: 'CURRENT',
    can_approve: false,
    summary: {
      functional_blocks: 0,
      implemented: 0,
      partial: 0,
      not_implemented: 0,
      not_verified: 0,
      component_types: 0,
      physical_components: 0,
      power_review_required: 0,
      critical_issues: 0,
    },
    completeness: [],
    issues: [],
    integration: [],
    power_impacts: [],
    created_at: '',
  },
  saved_validations: [],
  baselines: [],
  ai_reviews: [],
};
