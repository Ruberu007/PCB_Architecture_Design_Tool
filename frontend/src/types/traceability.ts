export interface TraceNode {
  id: string;
  project_id: string;
  artifact_type: string;
  artifact_id: string;
  artifact_version: string;
  title: string;
  summary: string;
  lifecycle_status: string;
  source_baseline_id: string | null;
  data: Record<string, unknown>;
}
export interface TraceEdge {
  id: string;
  project_id: string;
  source_node_id: string;
  target_node_id: string;
  source_version: string;
  target_version: string;
  relationship_type: string;
  origin: string;
  review_status: string;
  source_record_ids: string[];
  evidence_ids: string[];
  rationale: string;
  created_at: string;
  updated_at: string;
}
export interface TraceGraph {
  project_id: string;
  baseline_context: unknown;
  nodes: TraceNode[];
  edges: TraceEdge[];
  graph_version: string;
  fingerprint: string;
  status: string;
  generated_at: string;
  reused_node_ids: string[];
}
export interface TracePath {
  start_node: string;
  end_node: string;
  node_sequence: string[];
  edge_sequence: string[];
  path_length: number;
  provenance: string[];
  status: string;
}
export interface TraceTraversal {
  paths: TracePath[];
  truncated: boolean;
  examined: number;
  next_offset: number | null;
  direction: string;
  included_noncurrent: boolean;
}
export interface TraceRow {
  requirement_id: string;
  requirement_version: string;
  requirement_title: string;
  priority: string;
  architecture_ids: string[];
  functional_block_ids: string[];
  component_selection_ids: string[];
  evidence_ids: string[];
  verification_plan_ids: string[];
  verification_ids: string[];
  completeness_finding_ids: string[];
  engineering_decision_ids: string[];
  verification_outcomes: [string, string][];
  traceability_status: string;
  missing_relationships: string[];
  implementation_applicability: string;
}
export interface TraceIssue {
  id: string;
  issue_type: string;
  severity: string;
  description: string;
  affected_artifact_ids: string[];
  related_requirement_ids: string[];
  source_record_ids: string[];
  status: string;
  origin: string;
  recommended_action: string;
}
export interface TraceCoverage {
  approved_requirements: number;
  with_functional_allocation: number;
  with_implementation: number;
  with_evidence: number;
  with_verification: number;
  with_current_verification: number;
  traceable: number;
  partial: number;
  untraceable: number;
  review_required: number;
  stale: number;
  orphan_components: number;
  broken_links: number;
  stale_links: number;
  open_issues: number;
  allocation_percent: number | null;
  implementation_percent: number | null;
  evidence_percent: number | null;
  verification_percent: number | null;
  current_traceability_percent: number | null;
}
export interface TraceJustification {
  selection_id: string;
  node_id: string;
  component_identity_ids: string[];
  requirement_ids: string[];
  functional_block_ids: string[];
  dependency_ids: string[];
  evidence_ids: string[];
  decision_ids: string[];
  status: string;
  rationale: string;
}
export interface TraceAssessment {
  graph: TraceGraph;
  matrix: TraceRow[];
  justifications: TraceJustification[];
  issues: TraceIssue[];
  coverage: TraceCoverage;
}
export interface TraceLinkInput {
  source_node_id: string;
  target_node_id: string;
  source_version: string;
  target_version: string;
  relationship_type: string;
  evidence_ids: string[];
  rationale: string;
}
export interface TraceLinkRecord {
  id: string;
  project_id: string;
  input: TraceLinkInput;
  origin: string;
  revision: number;
  fingerprint: string;
  actor: string;
  created_at: string;
}
export interface TraceImpact {
  id: string;
  project_id: string;
  fingerprint: string;
  input: {
    source_node_id: string;
    source_version: string;
    proposed_change_type: string;
    proposed_change_description: string;
    analysis_depth: number;
  };
  affected_artifacts: {
    node_id: string;
    impact_type: string;
    severity: string;
    confidence: string;
    reason: string;
    recommended_recheck: string;
    affected_baseline: string | null;
    path: TracePath;
    additional_paths?: TracePath[];
  }[];
  affected_requirements: string[];
  affected_components: string[];
  affected_interfaces: string[];
  affected_power_elements: string[];
  affected_verification_results: string[];
  affected_completeness_findings: string[];
  truncated: boolean;
  status: string;
  generated_at: string;
  actor: string;
  rule_version: string;
}
export interface TraceBaseline {
  id: string;
  project_id: string;
  version: number;
  fingerprint: string;
  review_stamp: string;
  assessment: TraceAssessment;
  approval_status: string;
  actor: string;
  rationale: string;
  approved_at: string;
}
export interface TraceWorkspace {
  project_id: string;
  project_name: string;
  fingerprint: string;
  review_stamp: string;
  prerequisite_met: boolean;
  prerequisite_message: string;
  assessment: TraceAssessment;
  relationships: TraceLinkRecord[];
  edge_reviews: {
    id: string;
    edge_id: string;
    edge_revision: number;
    input: { status: string; rationale: string };
    actor: string;
    created_at: string;
  }[];
  issue_reviews: {
    id: string;
    input: {
      issue_id: string;
      status: string;
      rationale: string;
      known_risk: string | null;
      corrective_action: string | null;
    };
    fingerprint: string;
    actor: string;
    created_at: string;
  }[];
  impacts: TraceImpact[];
  impact_reviews: {
    id: string;
    impact_id: string;
    rationale: string;
    actor: string;
    created_at: string;
  }[];
  baselines: TraceBaseline[];
  exports: {
    id: string;
    format: string;
    report: string;
    fingerprint: string;
    baseline_version: number | null;
    generated_at: string;
    content_hash: string;
  }[];
  relationship_types: string[];
}
export interface TraceExport {
  record: TraceWorkspace['exports'][number];
  filename: string;
  mime: string;
  content: string;
}
