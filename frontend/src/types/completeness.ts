import type { Selection } from './selection';
import type { ElectronicComponent } from './components';
import type { ResearchSource, ResearchEvidence } from './research';
import type { FunctionalInterface } from './functional';
export interface HardwareFunction {
  id: string;
  name: string;
  category: string;
  obligation_type: string;
  origin: string;
  requirement_ids: string[];
  block_ids: string[];
  dependency_ids: string[];
  selection_ids: string[];
  interface_ids: string[];
  power_rail_ids: string[];
  evidence_ids: string[];
  applicability: string;
  implementation_status: string;
  implementation_type: string;
  reason: string;
}
export interface CompletenessFinding {
  id: string;
  key: string;
  function_id: string;
  finding_type: string;
  category: string;
  title: string;
  description: string;
  severity: string;
  confidence: string;
  determination: string;
  origin: string;
  rule_id: string;
  applicability: string;
  requirement_ids: string[];
  block_ids: string[];
  selection_ids: string[];
  interface_ids: string[];
  power_rail_ids: string[];
  verification_ids: string[];
  evidence_ids: string[];
  input_records: string[];
  investigation: string;
  review_status: string;
  resolution_status: string;
  state: string;
}
export interface CompletenessMetrics {
  required_functions: number;
  required_functional_blocks?: number;
  implemented_required_blocks?: number;
  unallocated_required_blocks?: number;
  unverified_implementation?: number;
  missing_evidence?: number;
  implemented: number;
  partially_implemented: number;
  missing: number;
  not_verified: number;
  confirmed_missing: number;
  likely_missing: number;
  unverified_dependencies: number;
  open_critical: number;
  resolved: number;
  functional_coverage_percent: number | null;
  dependency_review_percent: number | null;
  resolution_rate_percent: number | null;
  status: string;
}
export interface ManufacturerDependencyInput {
  name: string;
  target_function_id: string | null;
  category: string;
  selection_id: string;
  classification: string;
  applicability: string;
  condition: string;
  implementation_status: string;
  implementation_type: string;
  implementation_selection_ids: string[];
  requirement_ids: string[];
  block_ids: string[];
  interface_ids: string[];
  power_rail_ids: string[];
  evidence_ids: string[];
  rationale: string;
}
export interface CompletenessDependency {
  id: string;
  input: ManufacturerDependencyInput;
  revision: number;
  fingerprint: string;
  actor: string;
  created_at: string;
  evidence_valid: boolean;
}
export interface CompletenessReview {
  id: string;
  finding_id: string;
  run_id: string;
  fingerprint: string;
  actor: string;
  created_at: string;
  input: {
    decision: string;
    rationale: string;
    evidence_ids: string[];
    accept_risk: boolean;
    known_risk: string | null;
    corrective_action: string | null;
  };
}
export interface CompletenessResolution {
  id: string;
  finding_id: string;
  run_id: string;
  fingerprint: string;
  actor: string;
  created_at: string;
  status: string;
  input: {
    action: string;
    required_function: string;
    proposed_action: string;
    implementation_options: string[];
    verification_requirements: string[];
  };
}
export interface CompletenessRun {
  id: string;
  project_id: string;
  fingerprint: string;
  baseline_refs: unknown;
  verification_baseline_id: string;
  verification_baseline_version: number;
  rule_set_version: string;
  status: string;
  started_at: string;
  completed_at: string;
  affected_only: boolean;
  reused_function_ids: string[];
  input_snapshot: unknown;
  analysis: {
    functions: HardwareFunction[];
    findings: CompletenessFinding[];
    groups: unknown[];
    metrics: CompletenessMetrics;
  };
}
export interface CompletenessBaseline {
  id: string;
  version: number;
  run: CompletenessRun;
  reviews: CompletenessReview[];
  resolutions: CompletenessResolution[];
  approval_status: string;
  actor: string;
  rationale: string;
  approved_at: string;
}
export interface CompletenessWorkspace {
  prerequisite_met: boolean;
  prerequisite_message: string;
  fingerprint: string;
  review_stamp: string;
  runs: CompletenessRun[];
  findings: CompletenessFinding[];
  functions: HardwareFunction[];
  dependencies: CompletenessDependency[];
  metrics: CompletenessMetrics;
  reviews: CompletenessReview[];
  resolutions: CompletenessResolution[];
  baselines: CompletenessBaseline[];
  ai_suggestions: {
    id: string;
    status: string;
    input: {
      suggested_function: string;
      rationale: string;
      recommended_investigation: string;
      evidence_ids: string[];
    };
  }[];
  selections: Selection[];
  components: ElectronicComponent[];
  sources: ResearchSource[];
  evidence: ResearchEvidence[];
  power_records: {
    id: string;
    status: string;
    entity: { kind: string; input: { name: string } };
  }[];
  interfaces: FunctionalInterface[];
  groups: unknown[];
  rules?: {
    id: string;
    description: string;
    applicability: string;
    evidence_requirements: string[];
  }[];
}
