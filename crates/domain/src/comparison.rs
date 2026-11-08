//! Preliminary architecture reasoning. Evidence support and human choice never imply verification.
use crate::{
    DomainError,
    requirements::{EngineeringRequirement, Priority, ReviewStatus},
    research::{
        ArchitectureStatus, EvidenceReview, ResearchWorkspace, SourceStatus, SupportLevel,
        authoritative,
    },
};
use serde::{Deserialize, Serialize};
macro_rules! vocab {($n:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $n{$($v),+}};}
vocab!(SystemType {
    ManufacturerReference,
    CompositeReference,
    CustomProposed,
    EngineerDefined
});
vocab!(SystemOrigin {
    Manufacturer,
    AiProposed,
    EngineerCreated
});
vocab!(SystemStatus {
    Draft,
    ReadyForComparison,
    UnderReview,
    SelectedByEngineer,
    Rejected,
    Superseded
});
vocab!(CapabilityKind {
    Processing,
    Cellular,
    Gnss,
    Ble,
    Wifi,
    Power,
    Charging,
    Battery,
    Usb,
    Sensors,
    Storage,
    Security,
    Rf,
    Debug,
    UserInterface,
    Other
});
vocab!(Coverage {
    Supported,
    PartiallySupported,
    NotSupported,
    Unknown,
    Conflicting
});
vocab!(Eligibility {
    Eligible,
    ConditionallyEligible,
    Ineligible,
    InsufficientEvidence
});
vocab!(Feasibility {
    FeasibleWithAvailableEvidence,
    ConditionallyFeasible,
    NotFeasible,
    InsufficientEvidence
});
vocab!(CriterionCategory {
    RequirementCoverage,
    Power,
    Mechanical,
    Cost,
    Processing,
    Interfaces,
    Rf,
    SupplyChain,
    EngineeringRisk
});
vocab!(Direction {
    HigherIsBetter,
    LowerIsBetter,
    TargetMatch,
    Qualitative
});
vocab!(EvaluationMethod {
    Deterministic,
    EvidenceBased,
    EngineerRated,
    AiAssisted
});
vocab!(Normalization {
    ThresholdBased,
    TargetBased,
    MinMax,
    EngineerRated
});
vocab!(RiskCategory {
    Electrical,
    Power,
    Rf,
    Firmware,
    Mechanical,
    Thermal,
    Regulatory,
    SupplyChain,
    Manufacturing,
    Integration,
    Reliability,
    Other
});
vocab!(RiskOrigin {
    AiIdentified,
    RuleDetected,
    EngineerAdded
});
vocab!(RiskStatus {
    PendingReview,
    Approved,
    Dismissed,
    Mitigated
});
vocab!(Severity {
    Unknown,
    Low,
    Medium,
    High,
    Critical
});
vocab!(AssumptionStatus {
    Open,
    AcceptedForPlanning,
    Rejected,
    Investigate
});
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityInput {
    pub kind: CapabilityKind,
    pub name: String,
    pub description: String,
    pub requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub id: String,
    #[serde(flatten)]
    pub input: CapabilityInput,
    pub coverage_status: Coverage,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureInput {
    pub name: String,
    pub description: String,
    pub architecture_type: SystemType,
    pub reference_ids: Vec<String>,
    pub capabilities: Vec<CapabilityInput>,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemArchitecture {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub description: String,
    pub architecture_type: SystemType,
    pub origin: SystemOrigin,
    pub status: SystemStatus,
    pub revision: i64,
    pub reference_ids: Vec<String>,
    pub capabilities: Vec<Capability>,
    pub assumptions: Vec<Assumption>,
    pub limitations: Vec<String>,
    pub integration_compatibility: String,
    pub verification_status: String,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assumption {
    pub id: String,
    pub text: String,
    pub status: AssumptionStatus,
    pub verification_status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageCell {
    pub requirement_id: String,
    pub architecture_id: String,
    pub status: Coverage,
    pub evidence_ids: Vec<String>,
    pub explanation: String,
    pub missing_information: Vec<String>,
    pub assessment_method: String,
    pub mandatory: bool,
    pub missing_capability: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub name: String,
    pub category: CriterionCategory,
    pub description: String,
    pub weight: f64,
    pub direction: Direction,
    pub evaluation_method: EvaluationMethod,
    pub enabled: bool,
    pub normalization: Normalization,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub target: Option<f64>,
    pub unit: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RatingInput {
    pub architecture_id: String,
    pub criterion_id: String,
    pub value: Option<f64>,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rating {
    #[serde(flatten)]
    pub input: RatingInput,
    pub actor: String,
    pub timestamp: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskInput {
    pub category: RiskCategory,
    pub description: String,
    pub likelihood: Option<u8>,
    pub impact: Option<u8>,
    pub mitigation: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureRisk {
    pub id: String,
    pub architecture_id: String,
    #[serde(flatten)]
    pub input: RiskInput,
    pub origin: RiskOrigin,
    pub status: RiskStatus,
    pub score: Option<u8>,
    pub severity: Severity,
    pub revision: i64,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeverityBands {
    pub medium: u8,
    pub high: u8,
    pub critical: u8,
}
impl Default for SeverityBands {
    fn default() -> Self {
        Self {
            medium: 5,
            high: 10,
            critical: 17,
        }
    }
}
impl SeverityBands {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.medium < 2
            || self.medium >= self.high
            || self.high >= self.critical
            || self.critical > 25
        {
            Err(DomainError("Severity thresholds must increase within 2–25"))
        } else {
            Ok(())
        }
    }
    pub fn severity(&self, n: Option<u8>) -> Severity {
        match n {
            None => Severity::Unknown,
            Some(n) if n >= self.critical => Severity::Critical,
            Some(n) if n >= self.high => Severity::High,
            Some(n) if n >= self.medium => Severity::Medium,
            _ => Severity::Low,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriterionScore {
    pub criterion_id: String,
    pub normalized: Option<f64>,
    pub raw_value: Option<f64>,
    pub contribution: Option<f64>,
    pub method: String,
    pub rationale: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureEvaluation {
    pub architecture_id: String,
    pub architecture_revision: i64,
    pub coverage: Vec<CoverageCell>,
    pub eligibility: Eligibility,
    pub feasibility: Feasibility,
    pub scores: Vec<CriterionScore>,
    pub score_completeness: f64,
    pub weighted_score: Option<f64>,
    pub known_contribution: f64,
    pub risk_ids: Vec<String>,
    pub unresolved: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonSession {
    pub id: String,
    pub name: String,
    pub architecture_ids: Vec<String>,
    pub criteria: Vec<Criterion>,
    pub ratings: Vec<Rating>,
    pub revision: i64,
    pub status: String,
    pub created_at: String,
    pub evaluations: Vec<EvaluationRun>,
    pub recommendations: Vec<Recommendation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationInputs {
    pub requirements: Vec<EngineeringRequirement>,
    pub architectures: Vec<SystemArchitecture>,
    pub criteria: Vec<Criterion>,
    pub ratings: Vec<Rating>,
    pub evidence: Vec<crate::research::EngineeringEvidence>,
    pub sources: Vec<crate::research::EngineeringSource>,
    pub references: Vec<crate::research::ReferenceArchitecture>,
    pub risks: Vec<ArchitectureRisk>,
    pub severity_bands: SeverityBands,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationRun {
    pub inputs: EvaluationInputs,
    pub id: String,
    pub fingerprint: String,
    pub status: String,
    pub evaluated_at: String,
    pub results: Vec<ArchitectureEvaluation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendationInput {
    pub outcome: String,
    pub recommended_architecture_ids: Vec<String>,
    pub rationale: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub risks: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub confidence: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub comparison_id: String,
    pub evaluation_id: String,
    pub provider: String,
    pub model: String,
    pub created_at: String,
    pub review_status: String,
    #[serde(flatten)]
    pub input: RecommendationInput,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
    pub id: String,
    pub architecture_id: String,
    pub architecture_revision: i64,
    pub comparison_id: String,
    pub evaluation_id: String,
    pub fingerprint: String,
    pub rationale: String,
    pub actor: String,
    pub acknowledged: bool,
    pub known_risks: Vec<String>,
    pub unverified_requirements: Vec<String>,
    pub selected_at: String,
    pub status: String,
    pub requirement_revisions: Vec<(String, i64)>,
    pub evidence_revisions: Vec<(String, i64)>,
    pub baseline: SystemArchitecture,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonWorkspace {
    pub architectures: Vec<SystemArchitecture>,
    pub risks: Vec<ArchitectureRisk>,
    pub comparisons: Vec<ComparisonSession>,
    pub selections: Vec<Selection>,
    pub severity_bands: SeverityBands,
    pub fingerprint: String,
}
pub fn check_text(s: &str, max: usize) -> Result<(), DomainError> {
    if s.trim().is_empty()
        || s.chars().count() > max
        || s.chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
    {
        Err(DomainError("Text is empty, invalid or exceeds its limit"))
    } else {
        Ok(())
    }
}
impl ArchitectureInput {
    pub fn validate(&self) -> Result<(), DomainError> {
        check_text(&self.name, 160)?;
        check_text(&self.description, 4000)?;
        if self.reference_ids.len() > 8
            || self.capabilities.len() > 32
            || self.assumptions.len() > 24
            || self.limitations.len() > 24
        {
            return Err(DomainError(
                "Architecture exceeds bounded relationship limits",
            ));
        }
        match self.architecture_type {
            SystemType::ManufacturerReference if self.reference_ids.len() != 1 => {
                return Err(DomainError(
                    "Manufacturer-derived candidate requires exactly one reference",
                ));
            }
            SystemType::CompositeReference if self.reference_ids.len() < 2 => {
                return Err(DomainError("Composite requires at least two references"));
            }
            _ => {}
        }
        for c in &self.capabilities {
            check_text(&c.name, 160)?;
            check_text(&c.description, 1500)?;
            if c.requirement_ids.len() > 100
                || c.evidence_ids.len() > 32
                || c.assumptions.len() > 16
                || c.limitations.len() > 16
            {
                return Err(DomainError("Capability exceeds relationship limits"));
            }
            for s in c.assumptions.iter().chain(&c.limitations) {
                check_text(s, 1000)?;
            }
        }
        for s in self.assumptions.iter().chain(&self.limitations) {
            check_text(s, 1000)?;
        }
        Ok(())
    }
}
impl RiskInput {
    pub fn validate(&self) -> Result<(), DomainError> {
        check_text(&self.description, 2000)?;
        if self.mitigation.len() > 2000
            || self.evidence_ids.len() > 32
            || self.likelihood.is_some_and(|n| !(1..=5).contains(&n))
            || self.impact.is_some_and(|n| !(1..=5).contains(&n))
        {
            return Err(DomainError("Invalid risk score or relationship limits"));
        }
        Ok(())
    }
    pub fn score(&self) -> Option<u8> {
        self.likelihood.zip(self.impact).map(|(l, i)| l * i)
    }
}
pub fn validate_criteria(criteria: &[Criterion]) -> Result<(), DomainError> {
    if criteria.is_empty() || criteria.len() > 20 {
        return Err(DomainError("Use 1–20 criteria"));
    }
    let mut ids = std::collections::HashSet::new();
    let mut sum = 0.;
    for c in criteria {
        check_text(&c.id, 80)?;
        check_text(&c.name, 160)?;
        if !ids.insert(&c.id)
            || !c.weight.is_finite()
            || c.weight < 0.
            || c.weight > 100.
            || c.description.len() > 2000
            || c.unit.as_ref().is_some_and(|u| u.len() > 40)
        {
            return Err(DomainError(
                "Invalid or duplicate criterion; weights must be finite and nonnegative",
            ));
        }
        if [c.minimum, c.maximum, c.target]
            .iter()
            .flatten()
            .any(|v| !v.is_finite())
            || (c.direction == Direction::TargetMatch
                && c.normalization != Normalization::TargetBased)
            || (c.direction == Direction::Qualitative
                && c.normalization != Normalization::EngineerRated)
        {
            return Err(DomainError("Invalid normalization parameters or direction"));
        }
        if c.enabled {
            sum += c.weight;
        }
        if c.normalization != Normalization::EngineerRated {
            let (min, max) = c.minimum.zip(c.maximum).ok_or(DomainError(
                "Normalization requires explicit minimum and maximum",
            ))?;
            if !min.is_finite() || !max.is_finite() || min >= max {
                return Err(DomainError("Invalid normalization bounds"));
            }
            if matches!(c.normalization, Normalization::TargetBased)
                || c.direction == Direction::TargetMatch
            {
                let target = c
                    .target
                    .ok_or(DomainError("Target normalization requires a target"))?;
                if !target.is_finite() || target < min || target > max {
                    return Err(DomainError("Invalid normalization target"));
                }
            }
        }
        if c.evaluation_method == EvaluationMethod::Deterministic
            && c.category != CriterionCategory::RequirementCoverage
        {
            return Err(DomainError(
                "Only requirement coverage has an automatic numerical evaluator",
            ));
        }
    }
    if (sum - 100.).abs() > 0.000_001 {
        return Err(DomainError("Enabled criterion weights must total 100%"));
    }
    Ok(())
}
pub fn normalize(c: &Criterion, value: f64) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let score = match c.normalization {
        Normalization::EngineerRated => {
            if !(0.0..=5.0).contains(&value) {
                return None;
            }
            if c.direction == Direction::LowerIsBetter {
                100. - value * 20.
            } else {
                value * 20.
            }
        }
        Normalization::MinMax => {
            let (min, max) = c.minimum.zip(c.maximum)?;
            if max <= min {
                return None;
            }
            let n = (value - min) / (max - min) * 100.;
            if c.direction == Direction::LowerIsBetter {
                100. - n
            } else {
                n
            }
        }
        Normalization::ThresholdBased => {
            let (min, max) = c.minimum.zip(c.maximum)?;
            if c.direction == Direction::LowerIsBetter {
                if value <= min {
                    100.
                } else if value >= max {
                    0.
                } else {
                    50.
                }
            } else if value >= max {
                100.
            } else if value <= min {
                0.
            } else {
                50.
            }
        }
        Normalization::TargetBased => {
            let (min, max) = c.minimum.zip(c.maximum)?;
            let t = c.target?;
            100. * (1. - (value - t).abs() / (t - min).max(max - t))
        }
    };
    Some(score.clamp(0., 100.))
}
pub fn valid_evidence<'a>(
    id: &str,
    requirements: &[EngineeringRequirement],
    research: &'a ResearchWorkspace,
) -> Option<&'a crate::research::EngineeringEvidence> {
    let e = research
        .evidence
        .iter()
        .find(|e| e.id == id && e.review_status == EvidenceReview::Approved)?;
    let s = research.sources.iter().find(|s| {
        s.id == e.source_id
            && s.status == SourceStatus::Approved
            && s.content_hash.as_deref() == Some(e.source_hash.as_str())
            && s.retrieved_at.is_some()
    })?;
    if !authoritative(s.trust_tier, e.claim_type)
        || !e.requirement_links.iter().all(|l| {
            requirements.iter().any(|r| {
                r.id == l.requirement_id
                    && r.content_revision == l.content_revision
                    && r.review_status == ReviewStatus::Approved
            })
        })
    {
        return None;
    }
    Some(e)
}
pub fn reference_valid(id: &str, research: &ResearchWorkspace) -> bool {
    research
        .architectures
        .iter()
        .any(|a| a.id == id && a.status == ArchitectureStatus::EngineerApproved)
}
pub fn evaluate_coverage(
    a: &SystemArchitecture,
    requirements: &[EngineeringRequirement],
    research: &ResearchWorkspace,
) -> Vec<CoverageCell> {
    requirements.iter().filter(|r|r.review_status==ReviewStatus::Approved).map(|r|{let capabilities=a.capabilities.iter().filter(|c|c.input.requirement_ids.contains(&r.id)).collect::<Vec<_>>();let mut evidence=capabilities.iter().flat_map(|c|c.input.evidence_ids.iter()).filter_map(|id|valid_evidence(id,requirements,research)).filter(|e|e.requirement_links.iter().any(|l|l.requirement_id==r.id)).collect::<Vec<_>>();evidence.sort_by_key(|e|&e.id);evidence.dedup_by_key(|e|&e.id);let supports=evidence.iter().any(|e|e.support_level==SupportLevel::Supports);let contradicts=evidence.iter().any(|e|e.support_level==SupportLevel::Contradicts);let partial=evidence.iter().any(|e|e.support_level==SupportLevel::PartiallySupports);let status=if supports&&contradicts{Coverage::Conflicting}else if contradicts{Coverage::NotSupported}else if supports{Coverage::Supported}else if partial{Coverage::PartiallySupported}else{Coverage::Unknown};CoverageCell{requirement_id:r.id.clone(),architecture_id:a.id.clone(),status,evidence_ids:evidence.iter().map(|e|e.id.clone()).collect(),explanation:match status{Coverage::Supported=>"Available approved evidence supports this requirement; system integration remains unverified",Coverage::NotSupported=>"Linked approved evidence contradicts this requirement",Coverage::Conflicting=>"Both supporting and contradicting approved evidence are linked",Coverage::PartiallySupported=>"Available evidence supports only part of this requirement",Coverage::Unknown=>"No current approved supporting evidence linked to this capability"}.into(),missing_information:if status==Coverage::Supported{vec![]}else{vec!["Engineering investigation and architecture-specific evidence required".into()]},assessment_method:"EVIDENCE_BASED".into(),mandatory:r.content.priority==Priority::Mandatory,missing_capability:capabilities.is_empty()}}).collect()
}
pub fn eligibility(cells: &[CoverageCell]) -> Eligibility {
    let mandatory = cells.iter().filter(|c| c.mandatory).collect::<Vec<_>>();
    if mandatory.iter().any(|c| c.status == Coverage::NotSupported) {
        Eligibility::Ineligible
    } else if mandatory.is_empty() || mandatory.iter().any(|c| c.status == Coverage::Unknown) {
        Eligibility::InsufficientEvidence
    } else if mandatory.iter().any(|c| {
        matches!(
            c.status,
            Coverage::PartiallySupported | Coverage::Conflicting
        )
    }) {
        Eligibility::ConditionallyEligible
    } else {
        Eligibility::Eligible
    }
}
pub fn assess_feasibility(
    eligible: Eligibility,
    risks: &[&ArchitectureRisk],
    unresolved: bool,
) -> Feasibility {
    if eligible == Eligibility::Ineligible {
        Feasibility::NotFeasible
    } else if eligible == Eligibility::InsufficientEvidence {
        Feasibility::InsufficientEvidence
    } else if eligible == Eligibility::ConditionallyEligible
        || unresolved
        || risks
            .iter()
            .any(|r| !matches!(r.status, RiskStatus::Dismissed | RiskStatus::Mitigated))
    {
        Feasibility::ConditionallyFeasible
    } else {
        Feasibility::FeasibleWithAvailableEvidence
    }
}
pub struct ScoringService;
impl ScoringService {
    pub fn aggregate(
        values: &[(Option<f64>, f64)],
        eligible: Eligibility,
    ) -> (f64, f64, Option<f64>) {
        let mut total = 0.;
        let mut completeness = 0.;
        for (value, weight) in values {
            if let Some(value) = value.filter(|v| v.is_finite() && (0.0..=100.0).contains(v))
                && weight.is_finite()
                && *weight >= 0.
            {
                total += value * weight / 100.;
                completeness += weight;
            }
        }
        let comparable =
            if (completeness - 100.).abs() < 0.000001 && eligible != Eligibility::Ineligible {
                Some(total)
            } else {
                None
            };
        (total, completeness, comparable)
    }
}
pub fn evaluate(
    a: &SystemArchitecture,
    requirements: &[EngineeringRequirement],
    research: &ResearchWorkspace,
    criteria: &[Criterion],
    ratings: &[Rating],
    risks: &[ArchitectureRisk],
) -> ArchitectureEvaluation {
    let coverage = evaluate_coverage(a, requirements, research);
    let eligible = eligibility(&coverage);
    let active = risks
        .iter()
        .filter(|r| {
            r.architecture_id == a.id
                && !matches!(r.status, RiskStatus::Dismissed | RiskStatus::Mitigated)
        })
        .collect::<Vec<_>>();
    let mut unresolved = coverage
        .iter()
        .filter(|c| c.status != Coverage::Supported)
        .map(|c| if c.mandatory && c.missing_capability { format!("{}: MISSING MANDATORY CAPABILITY; implementation and evidence require investigation", c.requirement_id) } else { format!("{}: {:?}", c.requirement_id, c.status) })
        .collect::<Vec<_>>();
    unresolved.extend(
        a.assumptions
            .iter()
            .filter(|s| s.status != AssumptionStatus::Rejected)
            .map(|s| format!("Assumption {}: NOT_VERIFIED", s.id)),
    );
    unresolved.extend(a.limitations.clone());
    if a.reference_ids.len() > 1 {
        unresolved.push("Composite integration compatibility NOT_VERIFIED".into());
    }
    let mut scores = vec![];

    for c in criteria.iter().filter(|c| c.enabled) {
        let rating = ratings
            .iter()
            .find(|r| r.input.architecture_id == a.id && r.input.criterion_id == c.id);
        let raw = if c.evaluation_method == EvaluationMethod::Deterministic
            && c.category == CriterionCategory::RequirementCoverage
        {
            if coverage.is_empty()
                || coverage
                    .iter()
                    .any(|c| matches!(c.status, Coverage::Unknown | Coverage::Conflicting))
            {
                None
            } else {
                Some(
                    coverage
                        .iter()
                        .map(|c| {
                            if c.status == Coverage::Supported {
                                1.
                            } else if c.status == Coverage::PartiallySupported {
                                0.5
                            } else {
                                0.
                            }
                        })
                        .sum::<f64>()
                        / coverage.len() as f64
                        * 100.,
                )
            }
        } else if c.evaluation_method == EvaluationMethod::AiAssisted {
            None
        } else {
            rating.and_then(|r| r.input.value)
        };
        let normalized = raw.and_then(|v| normalize(c, v));
        let contribution = normalized.map(|s| s * c.weight / 100.);
        scores.push(CriterionScore {
            criterion_id: c.id.clone(),
            normalized,
            raw_value: raw,
            contribution,
            method: format!("{:?}", c.evaluation_method),
            rationale: rating
                .map(|r| r.input.rationale.clone())
                .unwrap_or_else(|| "No independent criterion assessment supplied".into()),
            evidence_ids: rating
                .map(|r| r.input.evidence_ids.clone())
                .unwrap_or_default(),
        });
    }
    let values = scores
        .iter()
        .zip(criteria.iter().filter(|c| c.enabled))
        .map(|(s, c)| (s.normalized, c.weight))
        .collect::<Vec<_>>();
    let (total, completeness, weighted_score) = ScoringService::aggregate(&values, eligible);
    let feasible = assess_feasibility(eligible, &active, !unresolved.is_empty());
    ArchitectureEvaluation {
        architecture_id: a.id.clone(),
        architecture_revision: a.revision,
        coverage,
        eligibility: eligible,
        feasibility: feasible,
        scores,
        score_completeness: completeness,
        weighted_score,
        known_contribution: total,
        risk_ids: active.iter().map(|r| r.id.clone()).collect(),
        unresolved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn criterion() -> Criterion {
        Criterion {
            id: "TEST".into(),
            name: "Measured power".into(),
            category: CriterionCategory::Power,
            description: "Independent measurement".into(),
            weight: 100.,
            direction: Direction::LowerIsBetter,
            evaluation_method: EvaluationMethod::EvidenceBased,
            enabled: true,
            normalization: Normalization::MinMax,
            minimum: Some(10.),
            maximum: Some(110.),
            target: None,
            unit: Some("mW".into()),
        }
    }
    fn cell(status: Coverage, mandatory: bool) -> CoverageCell {
        CoverageCell {
            architecture_id: "SYSARCH-001".into(),
            requirement_id: "REQ-001".into(),
            status,
            evidence_ids: vec![],
            explanation: "fixture".into(),
            missing_information: vec![],
            assessment_method: "EVIDENCE_BASED".into(),
            mandatory,
            missing_capability: false,
        }
    }
    #[test]
    fn validates_weights_duplicate_ids_disabled_weights_and_nonfinite_parameters() {
        let c = criterion();
        assert!(validate_criteria(std::slice::from_ref(&c)).is_ok());
        let mut disabled = c.clone();
        disabled.id = "DISABLED".into();
        disabled.enabled = false;
        assert!(validate_criteria(&[c.clone(), disabled]).is_ok());
        assert!(validate_criteria(&[c.clone(), c.clone()]).is_err());
        for weight in [-1., 99., 101., f64::NAN, f64::INFINITY] {
            let mut invalid = c.clone();
            invalid.weight = weight;
            assert!(validate_criteria(&[invalid]).is_err());
        }
        let mut invalid = c;
        invalid.minimum = Some(f64::NAN);
        assert!(validate_criteria(&[invalid]).is_err());
    }
    #[test]
    fn explicit_normalization_methods_and_directions_are_reproducible() {
        let mut c = criterion();
        assert_eq!(normalize(&c, 10.), Some(100.));
        assert_eq!(normalize(&c, 60.), Some(50.));
        assert_eq!(normalize(&c, 110.), Some(0.));
        c.direction = Direction::HigherIsBetter;
        assert_eq!(normalize(&c, 60.), Some(50.));
        c.normalization = Normalization::ThresholdBased;
        assert_eq!(normalize(&c, 10.), Some(0.));
        assert_eq!(normalize(&c, 60.), Some(50.));
        assert_eq!(normalize(&c, 110.), Some(100.));
        c.normalization = Normalization::TargetBased;
        c.direction = Direction::TargetMatch;
        c.target = Some(60.);
        assert_eq!(normalize(&c, 60.), Some(100.));
        assert_eq!(normalize(&c, 10.), Some(0.));
        c.normalization = Normalization::EngineerRated;
        c.direction = Direction::HigherIsBetter;
        assert_eq!(normalize(&c, 4.), Some(80.));
        c.direction = Direction::LowerIsBetter;
        assert_eq!(normalize(&c, 4.), Some(20.));
        assert_eq!(normalize(&c, 6.), None);
        assert_eq!(normalize(&c, f64::NAN), None);
    }
    #[test]
    fn published_weighted_example_calculates_80_75_without_invented_scores() {
        let scores = [90., 75., 80., 70., 85., 75.];
        let weights = [30., 20., 20., 15., 10., 5.];
        let values = scores
            .into_iter()
            .zip(weights)
            .map(|(s, w)| (Some(s), w))
            .collect::<Vec<_>>();
        assert_eq!(
            ScoringService::aggregate(&values, Eligibility::Eligible),
            (80.75, 100., Some(80.75))
        );
        assert_eq!(
            ScoringService::aggregate(&values, Eligibility::Ineligible).2,
            None
        );
        assert_eq!(
            ScoringService::aggregate(&[(Some(80.), 50.), (None, 50.)], Eligibility::Eligible),
            (40., 50., None)
        );
    }
    #[test]
    fn mandatory_eligibility_keeps_unknown_partial_conflict_and_failure_distinct() {
        assert_eq!(
            eligibility(&[cell(Coverage::Supported, true)]),
            Eligibility::Eligible
        );
        assert_eq!(
            eligibility(&[cell(Coverage::PartiallySupported, true)]),
            Eligibility::ConditionallyEligible
        );
        assert_eq!(
            eligibility(&[cell(Coverage::Conflicting, true)]),
            Eligibility::ConditionallyEligible
        );
        assert_eq!(
            eligibility(&[cell(Coverage::Unknown, true)]),
            Eligibility::InsufficientEvidence
        );
        assert_eq!(
            eligibility(&[
                cell(Coverage::NotSupported, true),
                cell(Coverage::Supported, false)
            ]),
            Eligibility::Ineligible
        );
        assert_eq!(eligibility(&[]), Eligibility::InsufficientEvidence);
    }
    #[test]
    fn preliminary_feasibility_never_turns_unknown_into_pass() {
        assert_eq!(
            assess_feasibility(Eligibility::Eligible, &[], false),
            Feasibility::FeasibleWithAvailableEvidence
        );
        assert_eq!(
            assess_feasibility(Eligibility::Eligible, &[], true),
            Feasibility::ConditionallyFeasible
        );
        assert_eq!(
            assess_feasibility(Eligibility::Ineligible, &[], false),
            Feasibility::NotFeasible
        );
        assert_eq!(
            assess_feasibility(Eligibility::InsufficientEvidence, &[], false),
            Feasibility::InsufficientEvidence
        );
    }
    #[test]
    fn risks_have_bounded_ordinal_scores_and_configurable_severity() {
        let mut r = RiskInput {
            category: RiskCategory::Integration,
            description: "Unverified power-domain compatibility".into(),
            likelihood: Some(5),
            impact: Some(5),
            mitigation: "Investigate interface voltage levels".into(),
            evidence_ids: vec![],
        };
        assert!(r.validate().is_ok());
        assert_eq!(r.score(), Some(25));
        assert_eq!(
            SeverityBands::default().severity(r.score()),
            Severity::Critical
        );
        r.likelihood = None;
        assert_eq!(r.score(), None);
        assert_eq!(
            SeverityBands::default().severity(r.score()),
            Severity::Unknown
        );
        r.likelihood = Some(0);
        assert!(r.validate().is_err());
        r.likelihood = Some(6);
        assert!(r.validate().is_err());
        assert!(
            SeverityBands {
                medium: 10,
                high: 5,
                critical: 17
            }
            .validate()
            .is_err()
        );
    }
    #[test]
    fn manufacturer_and_composite_types_require_real_reference_links() {
        let mut input = ArchitectureInput {
            name: "System".into(),
            description: "Proposed integration".into(),
            architecture_type: SystemType::ManufacturerReference,
            reference_ids: vec![],
            capabilities: vec![],
            assumptions: vec![],
            limitations: vec![],
        };
        assert!(input.validate().is_err());
        input.reference_ids = vec!["ARCH-001".into()];
        assert!(input.validate().is_ok());
        input.architecture_type = SystemType::CompositeReference;
        assert!(input.validate().is_err());
        input.reference_ids.push("ARCH-002".into());
        assert!(input.validate().is_ok());
    }
}
