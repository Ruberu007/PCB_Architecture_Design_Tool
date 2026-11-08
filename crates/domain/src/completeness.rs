//! Architecture completeness is an evidence assessment, never schematic or production approval.
use serde::{Deserialize, Serialize};
pub mod engine;
pub const VERSION: &str = "hardware-completeness-v1";
macro_rules! vocabulary {($n:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $n{$($v),+}};}
vocabulary!(Determination {
    ConfirmedMissing,
    LikelyMissing,
    NotVerified,
    NotApplicable
});
vocabulary!(Applicability {
    Applicable,
    NotApplicable,
    Unknown
});
vocabulary!(Classification {
    MandatoryExternal,
    ConditionallyMandatory,
    Recommended,
    Optional,
    ReferenceDesignOnly,
    Unknown
});
vocabulary!(ImplementationStatus {
    Implemented,
    PartiallyImplemented,
    NotImplemented,
    NotVerified,
    NotApplicable
});
vocabulary!(ImplementationType {
    DedicatedComponent,
    MultipleComponents,
    IntegratedFunction,
    ArchitecturalFunction,
    ExternalSystem,
    NotImplemented,
    Unknown
});
vocabulary!(ReviewStatus {
    PendingReview,
    UnderReview,
    ConfirmedByEngineer,
    RejectedByEngineer,
    NeedsMoreEvidence,
    Deferred
});
vocabulary!(ResolutionStatus {
    Open,
    ResolutionProposed,
    ImplementationRequired,
    ImplementedPendingVerification,
    Resolved,
    AcceptedRisk,
    NotApplicable
});
vocabulary!(Action {
    AddComponent,
    UseIntegratedFunction,
    ModifyExistingAllocation,
    UpdatePowerArchitecture,
    UpdateInterfaceArchitecture,
    AddEngineeringEvidence,
    PerformPhysicalTest,
    ReviewRequirement,
    AcceptRisk,
    NoActionRequired
});
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyInput {
    pub name: String,
    pub target_function_id: Option<String>,
    pub category: String,
    pub selection_id: String,
    pub classification: Classification,
    pub applicability: Applicability,
    pub condition: String,
    pub implementation_status: ImplementationStatus,
    pub implementation_type: ImplementationType,
    pub implementation_selection_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub block_ids: Vec<String>,
    pub interface_ids: Vec<String>,
    pub power_rail_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub id: String,
    pub input: DependencyInput,
    pub revision: i64,
    pub fingerprint: String,
    pub actor: String,
    pub created_at: String,
    /// Recomputed by the server against exact current manufacturer evidence.
    pub evidence_valid: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequiredFunction {
    pub id: String,
    pub name: String,
    pub category: String,
    pub obligation_type: String,
    pub origin: String,
    pub requirement_ids: Vec<String>,
    pub block_ids: Vec<String>,
    pub dependency_ids: Vec<String>,
    pub selection_ids: Vec<String>,
    pub interface_ids: Vec<String>,
    pub power_rail_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub applicability: Applicability,
    pub implementation_status: ImplementationStatus,
    pub implementation_type: ImplementationType,
    #[serde(default)]
    pub protection_functions: Vec<String>,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub key: String,
    pub function_id: String,
    pub finding_type: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub severity: String,
    pub confidence: String,
    pub determination: Determination,
    pub origin: String,
    pub rule_id: String,
    pub applicability: Applicability,
    pub requirement_ids: Vec<String>,
    pub block_ids: Vec<String>,
    pub selection_ids: Vec<String>,
    pub interface_ids: Vec<String>,
    pub power_rail_ids: Vec<String>,
    pub verification_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub input_records: Vec<String>,
    pub investigation: String,
    pub review_status: ReviewStatus,
    pub resolution_status: ResolutionStatus,
    pub state: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Metrics {
    pub required_functions: usize,
    #[serde(default)]
    pub required_functional_blocks: usize,
    #[serde(default)]
    pub implemented_required_blocks: usize,
    #[serde(default)]
    pub unallocated_required_blocks: usize,
    #[serde(default)]
    pub unverified_implementation: usize,
    #[serde(default)]
    pub missing_evidence: usize,
    pub implemented: usize,
    pub partially_implemented: usize,
    pub missing: usize,
    pub not_verified: usize,
    pub confirmed_missing: usize,
    pub likely_missing: usize,
    pub unverified_dependencies: usize,
    pub open_critical: usize,
    pub resolved: usize,
    pub functional_coverage_percent: Option<f64>,
    pub dependency_review_percent: Option<f64>,
    pub resolution_rate_percent: Option<f64>,
    pub status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub root_finding_id: String,
    pub related_finding_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub selection_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub functions: Vec<RequiredFunction>,
    pub findings: Vec<Finding>,
    pub groups: Vec<Group>,
    pub metrics: Metrics,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub project_id: String,
    pub fingerprint: String,
    pub baseline_refs: serde_json::Value,
    pub verification_baseline_id: String,
    pub verification_baseline_version: i64,
    pub rule_set_version: String,
    pub status: String,
    pub started_at: String,
    pub completed_at: String,
    pub input_snapshot: serde_json::Value,
    pub affected_only: bool,
    pub reused_function_ids: Vec<String>,
    pub analysis: Analysis,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub decision: ReviewStatus,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
    pub accept_risk: bool,
    #[serde(default)]
    pub comment_only: bool,
    pub known_risk: Option<String>,
    pub corrective_action: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub finding_id: String,
    pub run_id: String,
    pub fingerprint: String,
    pub input: ReviewInput,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionInput {
    pub action: Action,
    pub required_function: String,
    pub proposed_action: String,
    pub implementation_options: Vec<String>,
    pub verification_requirements: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionPlan {
    pub id: String,
    pub finding_id: String,
    pub run_id: String,
    pub fingerprint: String,
    pub input: ResolutionInput,
    pub actor: String,
    pub created_at: String,
    pub status: ResolutionStatus,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub version: i64,
    pub run: Run,
    pub reviews: Vec<Review>,
    pub resolutions: Vec<ResolutionPlan>,
    pub approval_status: String,
    pub actor: String,
    pub rationale: String,
    pub approved_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiSuggestionInput {
    pub category: String,
    pub related_selection_ids: Vec<String>,
    pub related_block_ids: Vec<String>,
    pub related_requirement_ids: Vec<String>,
    pub suggested_function: String,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
    pub confidence: String,
    pub recommended_investigation: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSuggestion {
    pub id: String,
    pub fingerprint: String,
    pub input: AiSuggestionInput,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareCompletenessRule {
    pub id: String,
    pub version: String,
    pub category: String,
    pub description: String,
    pub applicability: String,
    pub required_inputs: Vec<String>,
    pub evidence_requirements: Vec<String>,
    pub output_type: String,
    pub severity_guidance: String,
}
pub fn rules() -> Vec<HardwareCompletenessRule> {
    [("M5_APPROVED_BLOCK","FUNCTIONAL","Approved block implementation coverage"),("M2_APPROVED_REQUIREMENT","REQUIREMENT","Unmapped requirement applicability investigation"),("M8_INTEGRATION_DEPENDENCY","DEPENDENCY","Approved supporting dependency implementation"),("M5_FUNCTIONAL_DEPENDENCY","DEPENDENCY","Approved functional relationship implementation"),("M5_INTERFACE_INVESTIGATION","INTERFACE","Protocol and physical topology investigation"),("M6_POWER_IMPLEMENTATION","POWER","Supply mapping and headroom evidence investigation"),("MANUFACTURER_EVIDENCE","MANUFACTURER","Classified exact-part supporting circuitry"),("M9_VERIFICATION","VERIFICATION","Verification cause investigation; never equate failure with absent hardware")].into_iter().map(|(id,cat,desc)|HardwareCompletenessRule{id:format!("HC:{id}:v1"),version:VERSION.into(),category:cat.into(),description:desc.into(),applicability:"Approved linked baseline record; conditional applicability is UNKNOWN until reviewed".into(),required_inputs:vec!["Frozen baseline revisions".into(),"Selected implementations and allocations".into()],evidence_requirements:vec!["Exact current reviewed evidence for a confirmed absence".into(),"Preserve unknowns and conflicting evidence".into()],output_type:"Evidence-backed function assessment or investigation".into(),severity_guidance:"HIGH for supported mandatory absence, MEDIUM for unresolved applicability, INFO for optional improvements".into()}).collect()
}
