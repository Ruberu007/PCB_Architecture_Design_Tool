//! Scoped engineering verification. Report approval never rewrites engineering outcomes.
use crate::{
    DomainError, components as c,
    requirements::EngineeringRequirement,
    research::{EngineeringEvidence, EngineeringSource},
};
use serde::{Deserialize, Serialize};
pub mod engine;
pub mod planning;
macro_rules! vocab{($n:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $n{$($v),+}};}
vocab!(Outcome {
    Pass,
    Fail,
    Warning,
    NotVerified
});
vocab!(Scope {
    ComponentLevel,
    InterfaceLevel,
    FunctionalBlockLevel,
    PowerArchitectureLevel,
    SystemArchitectureLevel,
    PhysicalHardwareLevel,
    RegulatoryLevel
});
vocab!(Method {
    Analysis,
    Inspection,
    Test,
    Demonstration,
    Certification,
    Other
});
vocab!(Classification {
    NumericConstraint,
    RangeConstraint,
    BooleanCapability,
    InterfaceRequirement,
    PerformanceRequirement,
    PowerRequirement,
    MechanicalRequirement,
    EnvironmentalRequirement,
    RegulatoryRequirement,
    ManufacturingRequirement,
    FunctionalBehavior,
    Other
});
vocab!(CheckType {
    NumericMinimum,
    NumericMaximum,
    NumericRange,
    BooleanCapability,
    VoltageCompatibility,
    CurrentCapability,
    PowerBudget,
    BatteryRuntime,
    InterfaceProtocol,
    InterfaceSpeed,
    LogicLevel,
    ChannelCount,
    SamplingRate,
    MemoryCapacity,
    OperatingTemperature,
    PackageDimension,
    RfFrequency,
    PhysicalEvidence,
    AdcThroughput,
    Other
});
vocab!(QuantityMode {
    EachComponent,
    SumCapacity,
    PhysicalQuantity
});
vocab!(PlanStatus {
    Draft,
    Reviewed,
    NeedsMapping
});
vocab!(ReviewStatus {
    PendingReview,
    Reviewed,
    Rejected,
    NeedsReverification
});
vocab!(ReviewAction {
    Reviewed,
    Comment,
    RequestReverification,
    AcknowledgeWarning,
    AcceptRisk,
    Exception,
    UnderReview
});
vocab!(ImplementationType {
    Architecture,
    FunctionalBlock,
    ComponentSelection,
    PowerRail,
    PowerSource,
    Interface,
    Calculation,
    TestRecord,
    Other
});
vocab!(EvidenceType {
    BenchMeasurement,
    OscilloscopeCapture,
    TestReport,
    InspectionRecord,
    CertificationRecord
});
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckSpec {
    pub key: String,
    pub requirement_ids: Vec<String>,
    pub check_type: CheckType,
    pub parameter: String,
    pub operation: c::Operation,
    pub expected: c::Value,
    pub unit: c::Unit,
    pub conditions: c::Conditions,
    pub peer_conditions: c::Conditions,
    pub selection_ids: Vec<String>,
    pub peer_selection_id: Option<String>,
    pub implementation_id: Option<String>,
    pub quantity_mode: QuantityMode,
    pub mandatory: bool,
    pub critical: bool,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRequirement {
    pub evidence_type: String,
    pub required_scope: Scope,
    pub required_conditions: c::Conditions,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanInput {
    pub requirement_id: String,
    pub method: Method,
    pub scope: Scope,
    pub classification: Classification,
    pub acceptance_criteria: String,
    pub required_inputs: Vec<String>,
    pub required_evidence: Vec<EvidenceRequirement>,
    pub planned_checks: Vec<CheckSpec>,
    pub status: PlanStatus,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub project_id: String,
    pub input: PlanInput,
    pub requirement_revision: i64,
    pub revision: i64,
    pub actor: String,
    pub created_at: String,
    pub updated_at: String,
    pub origin: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkInput {
    pub requirement_id: String,
    pub implementation_type: ImplementationType,
    pub implementation_id: String,
    pub relationship: String,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub input: LinkInput,
    pub revision: i64,
    pub actor: String,
    pub origin: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualEvidenceInput {
    pub requirement_ids: Vec<String>,
    pub parameter: String,
    pub evidence_type: EvidenceType,
    pub method: Method,
    pub scope: Scope,
    pub description: String,
    pub value: c::Value,
    pub unit: c::Unit,
    pub conditions: c::Conditions,
    pub date: String,
    pub engineer: String,
    pub subject_baseline: String,
    pub report_reference: String,
    pub attachment_reference: Option<String>,
    pub performed: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualEvidence {
    pub id: String,
    pub input: ManualEvidenceInput,
    pub source: EngineeringSource,
    pub evidence: EngineeringEvidence,
    pub revision: i64,
    pub review_status: ReviewStatus,
    pub actor: String,
    pub reviewed_at: Option<String>,
    pub review_rationale: Option<String>,
    pub created_at: String,
    pub attachment_status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssumptionInput {
    pub requirement_ids: Vec<String>,
    pub description: String,
    pub source: String,
    pub impact: String,
    pub accepted: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assumption {
    pub id: String,
    pub input: AssumptionInput,
    pub revision: i64,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub verification_id: Option<String>,
    pub issue_id: Option<String>,
    pub requirement_ids: Vec<String>,
    pub action: ReviewAction,
    pub rationale: String,
    pub known_risk: Option<String>,
    pub corrective_action: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub input: ReviewInput,
    pub fingerprint: String,
    pub revision: i64,
    pub actor: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputValue {
    pub reference: String,
    pub label: String,
    pub value: c::Value,
    pub unit: c::Unit,
    pub conditions: c::Conditions,
    pub source_hash: Option<String>,
    pub document_revision: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Calculation {
    pub id: String,
    pub check_id: String,
    pub formula: String,
    pub inputs: Vec<InputValue>,
    pub result: c::Value,
    pub unit: c::Unit,
    pub calculation_version: String,
    pub assumptions: Vec<String>,
    pub calculated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub id: String,
    pub plan_id: String,
    pub spec: CheckSpec,
    pub status: Outcome,
    pub actual_value: c::Value,
    #[serde(default)]
    pub actual_unit: Option<c::Unit>,
    pub explanation: String,
    pub evidence_ids: Vec<String>,
    pub input_references: Vec<String>,
    pub calculation_ids: Vec<String>,
    pub missing_information: Vec<String>,
    pub limitations: Vec<String>,
    pub calculated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Result {
    pub id: String,
    pub requirement_id: String,
    pub plan_id: String,
    pub method: Method,
    pub scope: Scope,
    pub outcome: Outcome,
    pub execution_state: String,
    pub summary: String,
    pub checks: Vec<Check>,
    pub evidence_ids: Vec<String>,
    pub calculation_ids: Vec<String>,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
    pub dependency_fingerprint: String,
    pub reviewed_status: ReviewStatus,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub requirement_id: String,
    pub verification_id: String,
    pub issue_type: String,
    #[serde(default)]
    pub related_selection_ids: Vec<String>,
    pub severity: String,
    pub description: String,
    pub evidence_ids: Vec<String>,
    pub status: String,
    pub origin: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coverage {
    pub total_requirements: usize,
    pub with_plans: usize,
    pub with_evidence: usize,
    pub evaluated: usize,
    pub pass: usize,
    pub fail: usize,
    pub warning: usize,
    pub not_verified: usize,
    pub stale: usize,
    pub planning_percent: f64,
    pub evaluation_percent: f64,
    pub pass_percent: f64,
    pub success_rate_percent: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub project_id: String,
    pub fingerprint: String,
    pub requirements_baseline: String,
    pub architecture_id: String,
    pub functional_baseline_id: String,
    pub power_baseline_id: String,
    pub component_baseline_id: String,
    pub component_baseline_version: i64,
    pub status: String,
    pub requested_requirement_ids: Vec<String>,
    pub results: Vec<Result>,
    pub calculations: Vec<Calculation>,
    pub issues: Vec<Issue>,
    pub coverage: Coverage,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub error_summary: Option<String>,
    pub engine_version: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub project_id: String,
    pub version: i64,
    pub run_id: String,
    pub fingerprint: String,
    pub approval_status: String,
    pub actor: String,
    pub rationale: String,
    pub approved_at: String,
    pub run: Run,
    pub plans: Vec<Plan>,
    pub links: Vec<Link>,
    pub reviews: Vec<Review>,
    pub assumptions: Vec<Assumption>,
    pub manual_evidence: Vec<ManualEvidence>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiSuggestionInput {
    pub requirement_id: String,
    pub suggested_methods: Vec<Method>,
    pub suggested_checks: Vec<String>,
    pub missing_information: Vec<String>,
    pub evidence_requirements: Vec<String>,
    pub engineering_risks: Vec<String>,
    pub explanation: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSuggestion {
    pub id: String,
    pub fingerprint: String,
    pub input: AiSuggestionInput,
    pub status: String,
    pub created_at: String,
}
pub fn text(v: &str, max: usize) -> std::result::Result<(), DomainError> {
    crate::comparison::check_text(v, max)
}
pub fn target(req: &EngineeringRequirement) -> c::Value {
    use crate::requirements::EngineeringValue as V;
    if let (Some(a), Some(b)) = (req.content.minimum, req.content.maximum) {
        return c::Value::Range {
            minimum: a,
            maximum: b,
        };
    }
    match req.content.target.as_ref() {
        Some(V::Number(v)) => c::Value::Numeric {
            minimum: Some(*v),
            typical: None,
            maximum: Some(*v),
        },
        Some(V::Range { minimum, maximum }) => c::Value::Range {
            minimum: *minimum,
            maximum: *maximum,
        },
        Some(V::Boolean(v)) => c::Value::Boolean { value: *v },
        Some(V::Text(v)) => c::Value::Enum { value: v.clone() },
        Some(V::List(v)) => c::Value::List { values: v.clone() },
        Some(V::Dimensions(v)) => c::Value::Dimension { values: v.clone() },
        None => c::Value::Unknown,
    }
}
pub fn unit(raw: Option<&str>) -> Option<c::Unit> {
    let s = match raw?.trim() {
        "bits" => "bit",
        "channels" | "channel" | "pcs" => "count",
        "°C" => "C",
        "kSPS" => "kS/s",
        "SPS" => "S/s",
        "MSPS" => "MS/s",
        "Mbps" | "Mb/s" => "Mbit/s",
        "B/s" => "byte/s",
        "hours" | "hr" => "h",
        "seconds" => "s",
        s => s,
    };
    c::Unit::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(s)).ok()
}
