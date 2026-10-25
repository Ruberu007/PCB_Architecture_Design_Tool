import type {
  Conditions,
  ParameterValue,
  ElectronicComponent,
  ComponentParameter,
} from './components';
import type { ResearchSource, ResearchEvidence } from './research';
import type { ProjectRequirement } from './requirements';
import type { Selection } from './selection';
import type { FunctionalBlock, FunctionalInterface } from './functional';
export type Outcome = 'PASS' | 'FAIL' | 'WARNING' | 'NOT_VERIFIED';
export const methods = [
  'ANALYSIS',
  'INSPECTION',
  'TEST',
  'DEMONSTRATION',
  'CERTIFICATION',
  'OTHER',
] as const;
export const scopes = [
  'COMPONENT_LEVEL',
  'INTERFACE_LEVEL',
  'FUNCTIONAL_BLOCK_LEVEL',
  'POWER_ARCHITECTURE_LEVEL',
  'SYSTEM_ARCHITECTURE_LEVEL',
  'PHYSICAL_HARDWARE_LEVEL',
  'REGULATORY_LEVEL',
] as const;
export interface CheckSpec {
  key: string;
  requirement_ids: string[];
  check_type: string;
  parameter: string;
  operation: string;
  expected: ParameterValue;
  unit: string;
  conditions: Conditions;
  peer_conditions: Conditions;
  selection_ids: string[];
  peer_selection_id: string | null;
  implementation_id: string | null;
  quantity_mode: string;
  mandatory: boolean;
  critical: boolean;
  rationale: string;
}
export interface PlanInput {
  requirement_id: string;
  method: string;
  scope: string;
  classification: string;
  acceptance_criteria: string;
  required_inputs: string[];
  required_evidence: {
    evidence_type: string;
    required_scope: string;
    required_conditions: Conditions;
    rationale: string;
  }[];
  planned_checks: CheckSpec[];
  status: string;
  rationale: string;
}
export interface Plan {
  id: string;
  project_id: string;
  input: PlanInput;
  requirement_revision: number;
  revision: number;
  actor: string;
  created_at: string;
  updated_at: string;
  origin: string;
}
export interface LinkInput {
  requirement_id: string;
  implementation_type: string;
  implementation_id: string;
  relationship: string;
  evidence_ids: string[];
  rationale: string;
}
export interface VerificationLink {
  id: string;
  input: LinkInput;
  revision: number;
  actor: string;
  origin: string;
  created_at: string;
}
export interface ManualInput {
  requirement_ids: string[];
  parameter: string;
  evidence_type: string;
  method: string;
  scope: string;
  description: string;
  value: ParameterValue;
  unit: string;
  conditions: Conditions;
  date: string;
  engineer: string;
  subject_baseline: string;
  report_reference: string;
  attachment_reference: string | null;
  performed: boolean;
}
export interface ManualEvidence {
  id: string;
  input: ManualInput;
  source: ResearchSource;
  evidence: ResearchEvidence;
  revision: number;
  review_status: string;
  actor: string;
  reviewed_at: string | null;
  review_rationale: string | null;
  created_at: string;
  attachment_status: string;
}
export interface AssumptionInput {
  requirement_ids: string[];
  description: string;
  source: string;
  impact: string;
  accepted: boolean;
}
export interface Assumption {
  id: string;
  input: AssumptionInput;
  revision: number;
  actor: string;
  created_at: string;
}
export interface Review {
  id: string;
  input: {
    verification_id: string | null;
    issue_id: string | null;
    requirement_ids: string[];
    action: string;
    rationale: string;
    known_risk: string | null;
    corrective_action: string | null;
  };
  fingerprint: string;
  revision: number;
  actor: string;
  created_at: string;
}
export interface InputValue {
  reference: string;
  label: string;
  value: ParameterValue;
  unit: string;
  conditions: Conditions;
  source_hash: string | null;
  document_revision: string | null;
}
export interface Calculation {
  id: string;
  check_id: string;
  formula: string;
  inputs: InputValue[];
  result: ParameterValue;
  unit: string;
  calculation_version: string;
  assumptions: string[];
  calculated_at: string;
}
export interface VerificationCheck {
  id: string;
  plan_id: string;
  spec: CheckSpec;
  status: Outcome;
  actual_value: ParameterValue;
  actual_unit?: string | null;
  explanation: string;
  evidence_ids: string[];
  input_references: string[];
  calculation_ids: string[];
  missing_information: string[];
  limitations: string[];
  calculated_at: string;
}
export interface VerificationResult {
  id: string;
  requirement_id: string;
  plan_id: string;
  method: string;
  scope: string;
  outcome: Outcome;
  execution_state: string;
  summary: string;
  checks: VerificationCheck[];
  evidence_ids: string[];
  calculation_ids: string[];
  assumptions: string[];
  limitations: string[];
  dependency_fingerprint: string;
  reviewed_status: string;
  created_at: string;
}
export interface VerificationIssue {
  id: string;
  requirement_id: string;
  verification_id: string;
  issue_type: string;
  related_selection_ids?: string[];
  severity: string;
  description: string;
  evidence_ids: string[];
  status: string;
  origin: string;
}
export interface Coverage {
  total_requirements: number;
  with_plans: number;
  with_evidence: number;
  evaluated: number;
  pass: number;
  fail: number;
  warning: number;
  not_verified: number;
  stale: number;
  planning_percent: number;
  evaluation_percent: number;
  pass_percent: number;
  success_rate_percent: number;
}
export interface VerificationRun {
  id: string;
  project_id: string;
  fingerprint: string;
  requirements_baseline: string;
  architecture_id: string;
  functional_baseline_id: string;
  power_baseline_id: string;
  component_baseline_id: string;
  component_baseline_version: number;
  status: string;
  requested_requirement_ids: string[];
  results: VerificationResult[];
  calculations: Calculation[];
  issues: VerificationIssue[];
  coverage: Coverage;
  started_at: string;
  completed_at: string | null;
  error_summary: string | null;
  engine_version: string;
}
export interface VerificationBaseline {
  id: string;
  project_id: string;
  version: number;
  run_id: string;
  fingerprint: string;
  approval_status: string;
  actor: string;
  rationale: string;
  approved_at: string;
  run: VerificationRun;
  plans: Plan[];
  links: VerificationLink[];
  reviews: Review[];
  assumptions: Assumption[];
  manual_evidence: ManualEvidence[];
}
export interface VerificationWorkspace {
  prerequisite_met: boolean;
  prerequisite_message: string;
  fingerprint: string;
  review_stamp: string;
  baseline_refs: {
    requirements_baseline: string;
    architecture_id: string;
    functional_baseline_id: string;
    power_baseline_id: string;
    component_baseline_id: string;
    component_baseline_version: number;
  } | null;
  requirements: ProjectRequirement[];
  plans: Plan[];
  links: VerificationLink[];
  evidence: ManualEvidence[];
  assumptions: Assumption[];
  reviews: Review[];
  runs: VerificationRun[];
  results: VerificationResult[];
  calculations: Calculation[];
  issues: VerificationIssue[];
  coverage: Coverage;
  baselines: VerificationBaseline[];
  ai_suggestions: {
    id: string;
    fingerprint: string;
    status: string;
    input: {
      requirement_id: string;
      suggested_methods: string[];
      suggested_checks: string[];
      missing_information: string[];
      evidence_requirements: string[];
      engineering_risks: string[];
      explanation: string;
      evidence_ids: string[];
    };
  }[];
  selections: Selection[];
  components: ElectronicComponent[];
  parameters: ComponentParameter[];
  sources: ResearchSource[];
  blocks: FunctionalBlock[];
  interfaces: FunctionalInterface[];
  implementation_options: [string, string][];
}
