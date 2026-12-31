import type { FunctionalWorkspace } from './functional';
export type Json = null | string | number | boolean | Json[] | { [key: string]: Json };
export type Schema = {
  type?: string;
  enum?: string[];
  anyOf?: Schema[];
  properties?: Record<string, Schema>;
  items?: Schema;
};
export interface PowerEntity {
  kind: string;
  input: Record<string, Json>;
}
export interface PowerRecord {
  id: string;
  architecture_id: string;
  entity: PowerEntity;
  original: PowerEntity;
  status: string;
  origin: string;
  revision: number;
  created_at: string;
  updated_at: string;
}
export interface Demand {
  typical: number | null;
  maximum: number | null;
  peak: number | null;
}
export interface NodeBudget {
  id: string;
  power: Demand;
  current: Demand;
  loss: Demand;
  margin_w: number | null;
  power_margin_percent: number | null;
  power_margin_status: string;
  margin_a: number | null;
  margin_percent: number | null;
  margin_status: string;
}
export interface ScenarioBudget {
  id: string;
  name: string;
  duty_percent: number;
  sources: NodeBudget[];
  rails: NodeBudget[];
  stages: NodeBudget[];
  total_source_power: Demand;
  total_conversion_loss: Demand;
  completeness_percent: number;
}
export interface Runtime {
  battery_id: string;
  energy_wh: number | null;
  usable_energy_wh: number | null;
  average_source_power_w: number | null;
  runtime_h: number | null;
  target_h: number | null;
  margin_h: number | null;
  required_energy_wh: number | null;
  required_capacity_ah: number | null;
  status: string;
  peak_discharge_a: number | null;
  discharge_status: string;
  assumptions: string[];
}
export interface Trace {
  id: string;
  scenario_id: string | null;
  entity_id: string;
  calculation_type: string;
  formula: string;
  inputs: Record<string, number | null>;
  result: number | null;
  unit: string;
  status: string;
  assumptions: string[];
  warnings: string[];
}
export interface PowerIssue {
  id: string;
  category: string;
  severity: string;
  description: string;
  related_ids: string[];
  evidence_ids: string[];
  status: string;
  rationale: string;
}
export interface Calculation {
  id: string;
  fingerprint: string;
  status: string;
  calculated_at: string;
  scenarios: ScenarioBudget[];
  average_power_w: number | null;
  peak_power_w: number | null;
  runtimes: Runtime[];
  traces: Trace[];
  issues: PowerIssue[];
  feasibility: string;
  inputs: PowerRecord[];
}
export interface PowerBaseline {
  id: string;
  status: string;
  fingerprint: string;
  approved_at: string;
  rationale: string;
  calculation: Calculation;
  records: PowerRecord[];
}
export interface PowerArchitecture {
  revision: number;
  id: string;
  name: string;
  description: string;
  status: string;
  functional_baseline_id: string;
  selected_architecture_id: string;
  warning_margin_percent: number;
}
export interface PowerWorkspace {
  prerequisite_met: boolean;
  architecture: PowerArchitecture | null;
  architectures: PowerArchitecture[];
  records: PowerRecord[];
  calculations: Calculation[];
  baselines: PowerBaseline[];
  fingerprint: string;
  functional: FunctionalWorkspace;
  schema: Schema;
  templates: Record<string, Record<string, Json>>;
}
export const emptyPower: PowerWorkspace = {
  prerequisite_met: false,
  architecture: null,
  architectures: [],
  records: [],
  calculations: [],
  baselines: [],
  fingerprint: '',
  functional: null as unknown as FunctionalWorkspace,
  schema: {},
  templates: {},
};
export const display = (value: number | null | undefined, unit = '') =>
  value == null ? 'Unknown' : `${Number(value.toPrecision(6))} ${unit}`.trim();
