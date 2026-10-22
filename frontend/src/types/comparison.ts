export type SystemType =
  'MANUFACTURER_REFERENCE' | 'COMPOSITE_REFERENCE' | 'CUSTOM_PROPOSED' | 'ENGINEER_DEFINED';
export type SystemStatus =
  | 'DRAFT'
  | 'READY_FOR_COMPARISON'
  | 'UNDER_REVIEW'
  | 'SELECTED_BY_ENGINEER'
  | 'REJECTED'
  | 'SUPERSEDED';
export type CapabilityKind =
  | 'PROCESSING'
  | 'CELLULAR'
  | 'GNSS'
  | 'BLE'
  | 'WIFI'
  | 'POWER'
  | 'CHARGING'
  | 'BATTERY'
  | 'USB'
  | 'SENSORS'
  | 'STORAGE'
  | 'SECURITY'
  | 'RF'
  | 'DEBUG'
  | 'USER_INTERFACE'
  | 'OTHER';
export type CoverageStatus =
  'SUPPORTED' | 'PARTIALLY_SUPPORTED' | 'NOT_SUPPORTED' | 'UNKNOWN' | 'CONFLICTING';
export type Eligibility =
  'ELIGIBLE' | 'CONDITIONALLY_ELIGIBLE' | 'INELIGIBLE' | 'INSUFFICIENT_EVIDENCE';
export interface CapabilityInput {
  kind: CapabilityKind;
  name: string;
  description: string;
  requirement_ids: string[];
  evidence_ids: string[];
  assumptions: string[];
  limitations: string[];
}
export interface ArchitectureInput {
  name: string;
  description: string;
  architecture_type: SystemType;
  reference_ids: string[];
  capabilities: CapabilityInput[];
  assumptions: string[];
  limitations: string[];
}
export interface SystemArchitecture extends Omit<ArchitectureInput, 'assumptions'> {
  id: string;
  project_id: string;
  origin: 'MANUFACTURER' | 'AI_PROPOSED' | 'ENGINEER_CREATED';
  status: SystemStatus;
  revision: number;
  capabilities: (CapabilityInput & { id: string; coverage_status: CoverageStatus })[];
  assumptions: { id: string; text: string; status: string; verification_status: string }[];
  integration_compatibility: string;
  verification_status: string;
  created_at: string;
  updated_at: string;
}
export interface CoverageCell {
  architecture_id: string;
  requirement_id: string;
  status: CoverageStatus;
  evidence_ids: string[];
  explanation: string;
  missing_information: string[];
  assessment_method: string;
  mandatory: boolean;
  missing_capability: boolean;
}
export interface Criterion {
  id: string;
  name: string;
  category:
    | 'REQUIREMENT_COVERAGE'
    | 'POWER'
    | 'MECHANICAL'
    | 'COST'
    | 'PROCESSING'
    | 'INTERFACES'
    | 'RF'
    | 'SUPPLY_CHAIN'
    | 'ENGINEERING_RISK';
  description: string;
  weight: number;
  direction: 'HIGHER_IS_BETTER' | 'LOWER_IS_BETTER' | 'TARGET_MATCH' | 'QUALITATIVE';
  evaluation_method: 'DETERMINISTIC' | 'EVIDENCE_BASED' | 'ENGINEER_RATED' | 'AI_ASSISTED';
  enabled: boolean;
  normalization: 'THRESHOLD_BASED' | 'TARGET_BASED' | 'MIN_MAX' | 'ENGINEER_RATED';
  minimum: number | null;
  maximum: number | null;
  target: number | null;
  unit: string | null;
}
export interface RatingInput {
  architecture_id: string;
  criterion_id: string;
  value: number | null;
  rationale: string;
  evidence_ids: string[];
}
export interface RiskInput {
  category:
    | 'ELECTRICAL'
    | 'POWER'
    | 'RF'
    | 'FIRMWARE'
    | 'MECHANICAL'
    | 'THERMAL'
    | 'REGULATORY'
    | 'SUPPLY_CHAIN'
    | 'MANUFACTURING'
    | 'INTEGRATION'
    | 'RELIABILITY'
    | 'OTHER';
  description: string;
  likelihood: number | null;
  impact: number | null;
  mitigation: string;
  evidence_ids: string[];
}
export interface ArchitectureRisk extends RiskInput {
  id: string;
  architecture_id: string;
  origin: string;
  status: 'PENDING_REVIEW' | 'APPROVED' | 'DISMISSED' | 'MITIGATED';
  score: number | null;
  severity: string;
  revision: number;
  updated_at: string;
}
export interface Assessment {
  architecture_id: string;
  architecture_revision: number;
  coverage: CoverageCell[];
  eligibility: Eligibility;
  feasibility: string;
  scores: {
    criterion_id: string;
    normalized: number | null;
    raw_value: number | null;
    contribution: number | null;
    method: string;
    rationale: string;
    evidence_ids: string[];
  }[];
  score_completeness: number;
  weighted_score: number | null;
  known_contribution: number;
  risk_ids: string[];
  unresolved: string[];
}
export interface EvaluationRun {
  inputs: unknown;
  id: string;
  fingerprint: string;
  status: string;
  evaluated_at: string;
  results: Assessment[];
}
export interface Recommendation {
  id: string;
  comparison_id: string;
  evaluation_id: string;
  provider: string;
  model: string;
  created_at: string;
  review_status: string;
  outcome: string;
  recommended_architecture_ids: string[];
  rationale: string;
  strengths: string[];
  weaknesses: string[];
  risks: string[];
  unresolved_questions: string[];
  evidence_ids: string[];
  confidence: string;
}
export interface ComparisonSession {
  id: string;
  name: string;
  architecture_ids: string[];
  criteria: Criterion[];
  ratings: (RatingInput & { actor: string; timestamp: string })[];
  revision: number;
  status: string;
  created_at: string;
  evaluations: EvaluationRun[];
  recommendations: Recommendation[];
}
export interface Selection {
  id: string;
  architecture_id: string;
  architecture_revision: number;
  comparison_id: string;
  evaluation_id: string;
  fingerprint: string;
  rationale: string;
  actor: string;
  acknowledged: boolean;
  known_risks: string[];
  unverified_requirements: string[];
  selected_at: string;
  status: string;
  baseline: SystemArchitecture;
  requirement_revisions: [string, number][];
  evidence_revisions: [string, number][];
}
export interface ComparisonData {
  workspace: {
    architectures: SystemArchitecture[];
    risks: ArchitectureRisk[];
    comparisons: ComparisonSession[];
    selections: Selection[];
    severity_bands: { medium: number; high: number; critical: number };
    fingerprint: string;
  };
  assessments: Assessment[];
}
export const emptyComparison: ComparisonData = {
  workspace: {
    architectures: [],
    risks: [],
    comparisons: [],
    selections: [],
    severity_bands: { medium: 5, high: 10, critical: 17 },
    fingerprint: '',
  },
  assessments: [],
};
export const capabilityKinds: CapabilityKind[] = [
  'PROCESSING',
  'CELLULAR',
  'GNSS',
  'BLE',
  'WIFI',
  'POWER',
  'CHARGING',
  'BATTERY',
  'USB',
  'SENSORS',
  'STORAGE',
  'SECURITY',
  'RF',
  'DEBUG',
  'USER_INTERFACE',
  'OTHER',
];
export function architectureInput(a: SystemArchitecture): ArchitectureInput {
  return {
    name: a.name,
    description: a.description,
    architecture_type: a.architecture_type,
    reference_ids: a.reference_ids,
    capabilities: a.capabilities.map(
      ({ kind, name, description, requirement_ids, evidence_ids, assumptions, limitations }) => ({
        kind,
        name,
        description,
        requirement_ids,
        evidence_ids,
        assumptions,
        limitations,
      }),
    ),
    assumptions: a.assumptions.map((s) => s.text),
    limitations: a.limitations,
  };
}
