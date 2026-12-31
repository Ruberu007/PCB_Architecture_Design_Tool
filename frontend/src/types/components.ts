import type { FunctionalBlock, FunctionalInterface } from './functional';
import type { ProjectRequirement } from './requirements';
import type { ResearchEvidence, ResearchSource, Locator } from './research';
export type ParameterValue =
  | { kind: 'NUMERIC'; minimum: number | null; typical: number | null; maximum: number | null }
  | { kind: 'RANGE'; minimum: number | null; maximum: number | null }
  | { kind: 'BOOLEAN'; value: boolean }
  | { kind: 'ENUM' | 'TEXT'; value: string }
  | { kind: 'LIST'; values: string[] }
  | { kind: 'DIMENSION'; values: number[] }
  | { kind: 'CURVE'; points: number[][] }
  | { kind: 'TABLE'; columns: string[]; rows: number[][] }
  | { kind: 'UNKNOWN' };
export interface Conditions {
  basis: string;
  operating_mode: string | null;
  supply_domain: string | null;
  temperature: [number, number] | null;
  supply_voltage: [number, number] | null;
  sampling: string;
  notes: string;
}
export const emptyConditions: Conditions = {
  basis: 'OTHER',
  operating_mode: null,
  supply_domain: null,
  temperature: null,
  supply_voltage: null,
  sampling: 'UNSPECIFIED',
  notes: '',
};
export interface ComponentInput {
  manufacturer: string;
  manufacturer_part_number: string;
  description: string;
  category: string;
  package: string | null;
  mounting_type: string | null;
  product_url: string | null;
  datasheet_url: string | null;
}
export interface ElectronicComponent extends ComponentInput {
  id: string;
  project_id: string;
  normalized_manufacturer: string;
  normalized_mpn: string;
  identity_status: string;
  lifecycle: string;
  source_ids: string[];
  identity_evidence_ids: string[];
  revision: number;
  created_at: string;
  updated_at: string;
}
export interface Candidate {
  id: string;
  component_id: string;
  functional_block_id: string;
  status: string;
  rationale: string;
  revision: number;
  created_at: string;
}
export interface ParameterInput {
  parameter: string;
  value: ParameterValue;
  unit: string;
  conditions: Conditions;
  source_id: string;
  chunk_index: number;
  excerpt: string;
  locator: Locator;
  rationale: string;
}
export interface ComponentParameter extends ParameterInput {
  id: string;
  component_id: string;
  evidence: ResearchEvidence;
  source_authority: string;
  review_status: string;
  revision: number;
  original: ParameterInput;
  extraction_method: string;
}
export interface Constraint {
  id: string;
  parameter: string;
  operation: string;
  required: ParameterValue;
  unit: string;
  conditions: Conditions;
  mandatory: boolean;
  requirement_ids: string[];
  origin: string;
  rationale: string;
}
export interface SearchPlan {
  id: string;
  functional_block_id: string;
  functional_baseline_id: string;
  power_baseline_id: string;
  fingerprint: string;
  constraints: Constraint[];
  queries: string[];
  unknown_constraints: string[];
  preferred_manufacturers: string[];
  excluded_manufacturers: string[];
  maximum_candidates: number;
  revision: number;
}
export interface Compatibility {
  id: string;
  component_id: string;
  functional_block_id: string;
  constraint_id: string;
  requirement_ids: string[];
  parameter: string;
  required: ParameterValue;
  component_value: ParameterValue | null;
  unit: string;
  status: string;
  mandatory: boolean;
  explanation: string;
  evidence_ids: string[];
  missing_information: string[];
}
export interface Evaluation {
  id: string;
  component_id: string;
  functional_block_id: string;
  fingerprint: string;
  status: string;
  suitability: string;
  results: Compatibility[];
  warnings: string[];
  evaluated_at: string;
}
export interface ComponentSession {
  id: string;
  functional_block_id: string;
  plan_id: string;
  status: string;
  search_provider: string;
  search_queries: string[];
  sources_discovered: number;
  candidates_found: number;
  candidates_verified: number;
  ai_calls: number;
  errors: string[];
  started_at: string;
  completed_at: string | null;
}
export interface Recommendation {
  id: string;
  origin: string;
  fingerprint: string;
  status: string;
  functional_block_id: string;
  recommended_component_ids: string[];
  rationale: string;
  strengths: string[];
  weaknesses: string[];
  risks: string[];
  missing_information: string[];
  evidence_ids: string[];
  created_at: string;
}
export interface CandidateBaseline {
  id: string;
  fingerprint: string;
  status: string;
  functional_baseline_id: string;
  power_baseline_id: string;
  candidates: Candidate[];
  evaluations: Evaluation[];
  rankings: Ranked[];
  unresolved_issues: string[];
  rationale: string;
  created_at: string;
}
export interface Ranked {
  component_id: string;
  suitability: string;
  score: number | null;
  completeness_percent: number;
  rank: number | null;
  evaluation_id: string;
}
export interface PowerUpdate {
  id: string;
  component_id: string;
  functional_block_id: string;
  parameter_id: string;
  power_baseline_id: string;
  evidence_id: string;
  status: string;
  rationale: string;
}
export interface DistributorOffer {
  component_id: string;
  distributor: string;
  distributor_part_number: string;
  stock_quantity: number | null;
  price: number | null;
  currency: string | null;
  minimum_order_quantity: number | null;
  price_break_quantity: number | null;
  observed_at: string;
  source_url: string;
  status: string;
}
export interface ComponentsWorkspace {
  prerequisite_met: boolean;
  prerequisite_message: string;
  fingerprint: string;
  functional_baseline_id: string | null;
  power_baseline_id: string | null;
  blocks: FunctionalBlock[];
  interfaces: FunctionalInterface[];
  requirements: ProjectRequirement[];
  components: ElectronicComponent[];
  candidates: Candidate[];
  sources: ResearchSource[];
  parameters: ComponentParameter[];
  identity_evidence: ResearchEvidence[];
  plans: SearchPlan[];
  sessions: ComponentSession[];
  evaluations: Evaluation[];
  recommendations: Recommendation[];
  baselines: CandidateBaseline[];
  proposed_power_updates: PowerUpdate[];
  distributor_offers: DistributorOffer[];
  ranking_settings: { block_id: string; weights: { parameter: string; weight: number }[] }[];
  search_provider: string;
  distributor_provider: string;
}
export const emptyComponents: ComponentsWorkspace = {
  prerequisite_met: false,
  prerequisite_message: 'Current approved functional and power baselines are required',
  fingerprint: '',
  functional_baseline_id: null,
  power_baseline_id: null,
  blocks: [],
  interfaces: [],
  requirements: [],
  components: [],
  candidates: [],
  sources: [],
  parameters: [],
  identity_evidence: [],
  plans: [],
  sessions: [],
  evaluations: [],
  recommendations: [],
  baselines: [],
  proposed_power_updates: [],
  distributor_offers: [],
  ranking_settings: [],
  search_provider: 'UNKNOWN',
  distributor_provider: 'NOT_CONFIGURED',
};
export const parameterText = (v: ParameterValue | null | undefined): string => {
  if (!v || v.kind === 'UNKNOWN') return 'Unknown';
  if (v.kind === 'NUMERIC')
    return `Min ${v.minimum ?? 'Unknown'} · Typ ${v.typical ?? 'Unknown'} · Max ${v.maximum ?? 'Unknown'}`;
  if (v.kind === 'RANGE') return `${v.minimum ?? 'Unknown'} to ${v.maximum ?? 'Unknown'}`;
  if ('value' in v) return String(v.value);
  if ('values' in v) return v.values.join(', ');
  if (v.kind === 'CURVE') return v.points.map((p) => p.join(':')).join('; ');
  return v.rows.map((r) => r.join(', ')).join('; ');
};

export const units = [
  'none',
  'V',
  'mV',
  'A',
  'mA',
  'uA',
  'W',
  'mW',
  'Hz',
  'kHz',
  'MHz',
  'GHz',
  'S/s',
  'kS/s',
  'MS/s',
  'GS/s',
  'bit/s',
  'Mbit/s',
  'Gbit/s',
  'mm',
  'cm',
  'm',
  'C',
  'bit',
  'byte',
  'KiB',
  'MiB',
  's',
  'ms',
  'us',
  'Ohm',
  'dBm',
  'dB',
  'ratio',
  '%',
  'count',
  'min',
  'h',
  'day',
  'ns',
  'J',
  'Wh',
  'mWh',
  'Ah',
  'mAh',
  'byte/s',
  'MB/s',
  'MiB/s',
  'K',
  'F',
];
