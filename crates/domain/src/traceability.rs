//! Traceability proves an association, never engineering correctness.
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub mod engine;
pub const VERSION: &str = "engineering-traceability-v1";
macro_rules! vocab{($n:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $n{$($v),+}};}
vocab!(ArtifactType {
    Requirement,
    SystemArchitecture,
    ReferenceArchitecture,
    FunctionalBlock,
    FunctionalDependency,
    InterBlockInterface,
    PowerSource,
    PowerRail,
    PowerConversionStage,
    PowerLoad,
    ComponentIdentity,
    ComponentSelection,
    ComponentAllocation,
    EngineeringDecision,
    ManufacturerSource,
    EngineeringEvidence,
    VerificationPlan,
    VerificationCheck,
    VerificationResult,
    VerificationCalculation,
    VerificationIssue,
    CompletenessFinding,
    CompletenessResolutionPlan,
    Other
});
vocab!(Relationship {
    DerivedFrom,
    AllocatedTo,
    ImplementedBy,
    DependsOn,
    InterfacesWith,
    PoweredBy,
    SupportedByEvidence,
    ReferencesSource,
    VerifiedBy,
    EvaluatedBy,
    ResultedIn,
    HasFinding,
    Affects,
    ResolvedBy,
    ApprovedByDecision,
    Supersedes,
    RelatedTo
});
vocab!(Origin {
    ExistingDomainRelationship,
    RuleDerived,
    EngineerCreated,
    AiSuggested,
    Imported
});
vocab!(ReviewStatus {
    SystemDerived,
    PendingReview,
    Approved,
    Rejected,
    NeedsClarification,
    Stale
});
vocab!(Direction {
    Forward,
    Backward,
    Both
});
vocab!(TraceStatus {
    Traceable,
    PartiallyTraceable,
    NotTraceable,
    ReviewRequired,
    Stale
});
vocab!(IssueStatus {
    Open,
    UnderReview,
    Resolved,
    AcceptedRisk,
    NotApplicable
});
vocab!(ChangeType {
    RequirementChange,
    ArchitectureChange,
    FunctionalBlockChange,
    PowerArchitectureChange,
    ComponentChange,
    InterfaceChange,
    EvidenceChange,
    VerificationChange,
    CompletenessChange
});
pub fn token<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .expect("enum")
        .as_str()
        .expect("enum string")
        .to_owned()
}
pub fn node_id(kind: ArtifactType, id: &str) -> String {
    format!("{}:{id}", token(&kind))
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Node {
    pub id: String,
    pub project_id: String,
    pub artifact_type: ArtifactType,
    pub artifact_id: String,
    pub artifact_version: String,
    pub title: String,
    pub summary: String,
    pub lifecycle_status: String,
    pub source_baseline_id: Option<String>,
    pub data: Value,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Edge {
    pub id: String,
    pub project_id: String,
    pub source_node_id: String,
    pub target_node_id: String,
    pub source_version: String,
    pub target_version: String,
    pub relationship_type: Relationship,
    pub origin: Origin,
    pub review_status: ReviewStatus,
    pub source_record_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Graph {
    pub project_id: String,
    pub baseline_context: Value,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub graph_version: String,
    pub fingerprint: String,
    pub status: String,
    pub generated_at: String,
    pub reused_node_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkInput {
    pub source_node_id: String,
    pub target_node_id: String,
    pub source_version: String,
    pub target_version: String,
    pub relationship_type: Relationship,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkRecord {
    pub id: String,
    pub project_id: String,
    pub input: LinkInput,
    pub origin: Origin,
    pub revision: i64,
    pub fingerprint: String,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub status: ReviewStatus,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeReview {
    pub id: String,
    pub edge_id: String,
    pub edge_revision: i64,
    pub input: ReviewInput,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub issue_type: String,
    pub severity: String,
    pub description: String,
    pub affected_artifact_ids: Vec<String>,
    pub related_requirement_ids: Vec<String>,
    pub source_record_ids: Vec<String>,
    pub status: IssueStatus,
    pub origin: Origin,
    pub recommended_action: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueReviewInput {
    pub issue_id: String,
    pub status: IssueStatus,
    pub rationale: String,
    pub known_risk: Option<String>,
    pub corrective_action: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueReview {
    pub id: String,
    pub input: IssueReviewInput,
    pub fingerprint: String,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Path {
    pub start_node: String,
    pub end_node: String,
    pub node_sequence: Vec<String>,
    pub edge_sequence: Vec<String>,
    pub path_length: usize,
    pub provenance: Vec<String>,
    pub status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Traversal {
    pub paths: Vec<Path>,
    pub truncated: bool,
    pub examined: usize,
    pub next_offset: Option<usize>,
    pub direction: Direction,
    pub included_noncurrent: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixRow {
    pub requirement_id: String,
    pub requirement_version: String,
    pub requirement_title: String,
    pub priority: String,
    pub architecture_ids: Vec<String>,
    pub functional_block_ids: Vec<String>,
    pub component_selection_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub verification_plan_ids: Vec<String>,
    pub verification_ids: Vec<String>,
    pub completeness_finding_ids: Vec<String>,
    pub engineering_decision_ids: Vec<String>,
    pub verification_outcomes: Vec<(String, String)>,
    pub traceability_status: TraceStatus,
    pub missing_relationships: Vec<String>,
    pub implementation_applicability: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coverage {
    pub approved_requirements: usize,
    pub with_functional_allocation: usize,
    pub with_implementation: usize,
    pub with_evidence: usize,
    pub with_verification: usize,
    pub with_current_verification: usize,
    pub traceable: usize,
    pub partial: usize,
    pub untraceable: usize,
    pub review_required: usize,
    pub stale: usize,
    pub orphan_components: usize,
    pub broken_links: usize,
    pub stale_links: usize,
    pub open_issues: usize,
    pub allocation_percent: Option<f64>,
    pub implementation_percent: Option<f64>,
    pub evidence_percent: Option<f64>,
    pub verification_percent: Option<f64>,
    pub current_traceability_percent: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Justification {
    pub selection_id: String,
    pub node_id: String,
    pub component_identity_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub functional_block_ids: Vec<String>,
    pub dependency_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub decision_ids: Vec<String>,
    pub status: String,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactInput {
    pub source_node_id: String,
    pub source_version: String,
    pub proposed_change_type: ChangeType,
    pub proposed_change_description: String,
    pub analysis_depth: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactArtifact {
    pub node_id: String,
    pub impact_type: String,
    pub severity: String,
    pub confidence: String,
    pub reason: String,
    pub recommended_recheck: String,
    pub affected_baseline: Option<String>,
    pub path: Path,
    #[serde(default)]
    pub additional_paths: Vec<Path>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Impact {
    pub id: String,
    pub project_id: String,
    pub fingerprint: String,
    pub input: ImpactInput,
    pub affected_artifacts: Vec<ImpactArtifact>,
    pub affected_requirements: Vec<String>,
    pub affected_components: Vec<String>,
    pub affected_interfaces: Vec<String>,
    pub affected_power_elements: Vec<String>,
    pub affected_verification_results: Vec<String>,
    pub affected_completeness_findings: Vec<String>,
    pub truncated: bool,
    pub status: String,
    pub generated_at: String,
    pub actor: String,
    pub rule_version: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactReview {
    pub id: String,
    pub impact_id: String,
    pub rationale: String,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assessment {
    pub graph: Graph,
    pub matrix: Vec<MatrixRow>,
    pub justifications: Vec<Justification>,
    pub issues: Vec<Issue>,
    pub coverage: Coverage,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub project_id: String,
    pub version: i64,
    pub fingerprint: String,
    pub review_stamp: String,
    pub assessment: Assessment,
    pub edge_reviews: Vec<EdgeReview>,
    pub issue_reviews: Vec<IssueReview>,
    pub approval_status: String,
    pub actor: String,
    pub rationale: String,
    pub approved_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiSuggestion {
    pub source_node_id: String,
    pub target_node_id: String,
    pub relationship_type: Relationship,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
    pub confidence: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRecord {
    pub id: String,
    pub project_id: String,
    pub format: String,
    pub report: String,
    pub fingerprint: String,
    pub baseline_version: Option<i64>,
    pub generated_at: String,
    pub content_hash: String,
}
