//! Engineer-controlled component architecture. Selection never establishes verification.
use crate::{DomainError, components};
use serde::{Deserialize, Serialize};
pub mod engine;
macro_rules! vocabulary {($name:ident {$($value:ident),+ $(,)?}) => {
 #[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
 #[serde(rename_all="SCREAMING_SNAKE_CASE")] pub enum $name {$($value),+}
};}
vocabulary!(SelectionStatus {
    Proposed,
    UnderReview,
    Selected,
    Rejected,
    Superseded,
    RequiresRevalidation
});
vocabulary!(Role {
    Primary,
    Supporting,
    Alternative,
    Optional,
    IntegratedFunction
});
vocabulary!(Origin {
    EngineerSelected,
    EngineerImported,
    AiRecommendationAccepted
});
vocabulary!(AllocationType {
    Primary,
    Supporting,
    IntegratedFunction
});
vocabulary!(AllocationStatus {
    Implemented,
    PartiallyImplemented,
    NotVerified,
    NotApplicable
});
vocabulary!(DecisionType {
    SelectComponent,
    RejectComponent,
    ChangeComponent,
    ApproveAlternative,
    RejectAlternative,
    AcceptRisk,
    RequestRevalidation,
    SupersedeSelection
});
vocabulary!(AlternativeStatus {
    Proposed,
    UnderReview,
    ApprovedAlternative,
    Rejected,
    Stale
});
vocabulary!(Substitution {
    DropInCandidate,
    FunctionalAlternative,
    RedesignRequired,
    NotCompatible,
    NotVerified
});
vocabulary!(DependencyType {
    PowerSupply,
    Clock,
    Reset,
    Programming,
    Debug,
    RfInterface,
    Antenna,
    SimInterface,
    LevelShifting,
    Termination,
    Protection,
    ExternalMemory,
    ReferenceVoltage,
    HostCommunication,
    Other
});
vocabulary!(IntegrationStatus {
    Satisfied,
    PartiallySatisfied,
    Missing,
    NotVerified,
    NotApplicable
});
vocabulary!(IssueStatus {
    Open,
    UnderReview,
    Resolved,
    AcceptedRisk,
    NotApplicable
});
vocabulary!(Severity {
    Critical,
    High,
    Medium,
    Low,
    Info
});
vocabulary!(PowerStatus {
    NoChange,
    ReviewRequired,
    Conflict,
    NotVerified
});
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionInput {
    pub component_id: String,
    pub status: SelectionStatus,
    pub role: Role,
    pub origin: Origin,
    pub quantity: u32,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
    pub acknowledged_unknowns: bool,
    pub reference_designators: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllocationInput {
    pub selection_id: String,
    pub block_id: String,
    pub allocation_type: AllocationType,
    pub status: AllocationStatus,
    pub capability_description: String,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionInput {
    pub selection_id: String,
    pub decision_type: DecisionType,
    pub rationale: String,
    pub alternatives_considered: Vec<String>,
    pub tradeoffs: Vec<String>,
    pub known_risks: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlternativeInput {
    pub selection_id: String,
    pub component_id: String,
    pub status: AlternativeStatus,
    pub classification: Substitution,
    pub substitution_constraints: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyInput {
    pub requirement_key: Option<String>,
    pub selection_id: String,
    pub dependency_type: DependencyType,
    pub description: String,
    pub related_block_id: Option<String>,
    pub related_selection_id: Option<String>,
    pub allocation_id: Option<String>,
    pub integrated: bool,
    pub status: IntegrationStatus,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExceptionInput {
    pub issue_key: String,
    pub exception_type: String,
    pub requirement_ids: Vec<String>,
    pub selection_id: Option<String>,
    pub technical_justification: String,
    pub known_risk: String,
    pub corrective_action: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueReviewInput {
    pub issue_key: String,
    pub status: IssueStatus,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record<T> {
    pub id: String,
    pub project_id: String,
    pub input: T,
    pub revision: i64,
    pub upstream_stamp: String,
    pub actor: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted: bool,
}
pub type Selection = Record<SelectionInput>;
pub type Allocation = Record<AllocationInput>;
pub type Decision = Record<DecisionInput>;
pub type Alternative = Record<AlternativeInput>;
pub type Dependency = Record<DependencyInput>;
pub type Exception = Record<ExceptionInput>;
pub type IssueReview = Record<IssueReviewInput>;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentInstance {
    pub id: String,
    pub selection_id: String,
    pub component_id: String,
    pub ordinal: u32,
    pub reference_designator: Option<String>,
}
pub fn instances(s: &Selection) -> Vec<ComponentInstance> {
    (1..=s.input.quantity)
        .map(|ordinal| ComponentInstance {
            id: format!("{}:INSTANCE-{ordinal:04}", s.id),
            selection_id: s.id.clone(),
            component_id: s.input.component_id.clone(),
            ordinal,
            reference_designator: s
                .input
                .reference_designators
                .get((ordinal - 1) as usize)
                .cloned(),
        })
        .collect()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub key: String,
    pub issue_type: String,
    pub severity: Severity,
    pub description: String,
    pub selection_id: Option<String>,
    pub block_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub component_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub origin: String,
    pub status: IssueStatus,
    pub blocking: bool,
    pub waivable: bool,
    pub exception_id: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Completeness {
    pub block_id: String,
    pub status: String,
    pub selection_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationCheck {
    pub key: String,
    pub selection_id: String,
    pub dependency_type: String,
    pub description: String,
    pub related_block_id: Option<String>,
    pub status: IntegrationStatus,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerImpact {
    pub selection_id: String,
    pub power_baseline_id: Option<String>,
    pub rail_ids: Vec<String>,
    pub load_ids: Vec<String>,
    pub status: PowerStatus,
    pub observed_differences: Vec<String>,
    pub proposed_updates: Vec<String>,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    pub functional_blocks: usize,
    pub implemented: usize,
    pub partial: usize,
    pub not_implemented: usize,
    pub not_verified: usize,
    pub component_types: usize,
    pub physical_components: u64,
    pub power_review_required: usize,
    pub critical_issues: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validation {
    pub id: String,
    pub fingerprint: String,
    pub status: String,
    pub can_approve: bool,
    pub summary: Summary,
    pub completeness: Vec<Completeness>,
    pub issues: Vec<Issue>,
    pub integration: Vec<IntegrationCheck>,
    pub power_impacts: Vec<PowerImpact>,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub project_id: String,
    pub version: i64,
    pub fingerprint: String,
    pub architecture_id: String,
    pub functional_baseline_id: String,
    pub power_baseline_id: String,
    pub candidate_baseline_id: String,
    pub approval_status: String,
    pub approved_by: String,
    pub approved_at: String,
    pub rationale: String,
    pub validation: Validation,
    pub selections: Vec<Selection>,
    pub allocations: Vec<Allocation>,
    pub alternatives: Vec<Alternative>,
    pub dependencies: Vec<Dependency>,
    pub decisions: Vec<Decision>,
    pub exceptions: Vec<Exception>,
    pub components: Vec<components::Component>,
    pub parameters: Vec<components::Parameter>,
    pub evaluations: Vec<components::Evaluation>,
    pub sources: Vec<crate::research::EngineeringSource>,
    pub identity_evidence: Vec<crate::research::EngineeringEvidence>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiReviewInput {
    pub selection_id: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub integration_risks: Vec<String>,
    pub power_impacts: Vec<String>,
    pub missing_information: Vec<String>,
    pub alternative_considerations: Vec<String>,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiReview {
    pub id: String,
    pub fingerprint: String,
    pub status: String,
    pub input: AiReviewInput,
    pub created_at: String,
}
pub fn text(v: &str, max: usize) -> Result<(), DomainError> {
    crate::comparison::check_text(v, max)
}
pub fn selection_input(v: &SelectionInput) -> Result<(), DomainError> {
    text(&v.rationale, 4000)?;
    if v.quantity == 0
        || v.quantity > 100000
        || v.evidence_ids.len() > 64
        || v.reference_designators.len() > v.quantity as usize
        || matches!(
            v.status,
            SelectionStatus::Superseded | SelectionStatus::RequiresRevalidation
        )
    {
        return Err(DomainError(
            "Invalid selection quantity, status or references",
        ));
    }
    let mut refs = std::collections::HashSet::new();
    for r in &v.reference_designators {
        text(r, 32)?;
        if !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || !refs.insert(r) {
            return Err(DomainError(
                "Invalid or duplicate physical reference designator",
            ));
        }
    }
    Ok(())
}
