import type { TraceNode, TraceEdge, TraceAssessment } from './traceability';
export const diagramTypes = [
  'SYSTEM_OVERVIEW',
  'FUNCTIONAL_ARCHITECTURE',
  'COMPONENT_ARCHITECTURE',
  'POWER_DISTRIBUTION',
  'INTERFACE_ARCHITECTURE',
] as const;
export type DiagramType = (typeof diagramTypes)[number];
export interface DiagramPosition {
  x: number;
  y: number;
  width: number;
  height: number;
}
export interface DiagramLayout {
  navigation_path?: string[];
  mode: string;
  groups: { id: string; name: string; parent_id: string | null; artifact_ids: string[] }[];
  styles: Record<string, string>;
  edge_routes: Record<string, string>;
  positions: Record<string, DiagramPosition>;
  viewport: { x: number; y: number; zoom: number };
  collapsed_groups: string[];
  visible_layers: string[];
  annotations: { id: string; text: string; position: DiagramPosition }[];
}
export interface Diagram {
  id: string;
  project_id: string;
  name: string;
  diagram_type: DiagramType;
  revision: number;
  lifecycle_status: string;
  source_fingerprint: string;
  source_baseline_context: unknown;
  created_at: string;
  layout: DiagramLayout;
  nodes: {
    id: string;
    artifact: TraceNode;
    node_type: string;
    parent_node_id: string | null;
    verification_summary?: string;
    evidence_reviews?: [string, string][];
    completeness_states?: [string, string][];
    verification: [string, string][];
    traceability: [string, string][];
    finding_ids: string[];
  }[];
  edges: {
    id: string;
    source_node_id: string;
    target_node_id: string;
    edge_type: string;
    label: string;
    engineering_status: string;
    source_artifact_reference: TraceEdge;
  }[];
}
export interface DiagramWorkspace {
  project_id: string;
  project_name: string;
  fingerprint: string;
  prerequisite_met: boolean;
  message: string;
  diagrams: Diagram[];
  reviews: Record<string, unknown>[];
  final_baselines: Record<string, unknown>[];
  packages: { id: string; package_version: number; generation_status: string }[];
  issues: unknown[];
}
export interface DiagramDetail {
  diagram: Diagram;
  validation: { status: string; issues: string[] };
  source: TraceAssessment;
}
