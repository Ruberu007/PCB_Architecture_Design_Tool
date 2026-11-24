//! Milestone 2: human review is independent from engineering verification.
use crate::{DomainError, VerificationState};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! vocabulary {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name { $($variant),+ }
    };
}
vocabulary!(RequirementCategory {
    System,
    Functional,
    Processing,
    Power,
    Battery,
    Charging,
    Cellular,
    Gnss,
    Ble,
    Wifi,
    Rf,
    Interface,
    Sensor,
    Storage,
    Security,
    Mechanical,
    Environmental,
    Thermal,
    Regulatory,
    Manufacturing,
    Cost,
    Firmware,
    UserInterface,
    Reliability,
    Test,
    Other
});
vocabulary!(RequirementType {
    Boolean,
    Numeric,
    Range,
    Enum,
    Text,
    Interface,
    Dimension,
    Duration,
    Quantity
});
vocabulary!(Priority {
    Mandatory,
    High,
    Medium,
    Low,
    Optional,
    Unresolved
});
vocabulary!(RequirementOrigin {
    UserStated,
    AiInferred,
    EngineerAdded
});
vocabulary!(Confidence { High, Medium, Low });
vocabulary!(ReviewStatus {
    PendingReview,
    Approved,
    Rejected,
    NeedsClarification,
    ModifiedByEngineer
});
vocabulary!(IssueStatus {
    Open,
    Answered,
    Dismissed,
    NotApplicable,
    Accepted,
    Rejected
});
vocabulary!(IssueKind {
    MissingInformation,
    Ambiguity,
    Assumption,
    Conflict
});
vocabulary!(ConflictMethod {
    AiSuggested,
    RuleDetected
});

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum EngineeringValue {
    Number(f64),
    Boolean(bool),
    Text(String),
    Range { minimum: f64, maximum: f64 },
    List(Vec<String>),
    Dimensions(Vec<f64>),
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementContent {
    pub category: RequirementCategory,
    pub title: String,
    pub description: String,
    pub requirement_type: RequirementType,
    pub target: Option<EngineeringValue>,
    pub unit: Option<String>,
    pub tolerance: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub priority: Priority,
}
impl RequirementContent {
    pub fn validate(&self) -> Result<(), DomainError> {
        bounded(&self.title, 160, true)?;
        bounded(&self.description, 4000, true)?;
        if let Some(unit) = &self.unit {
            bounded(unit, 40, true)?;
        }
        for v in [self.minimum, self.maximum, self.tolerance]
            .into_iter()
            .flatten()
        {
            if !v.is_finite() {
                return Err(DomainError("Engineering numbers must be finite"));
            }
        }
        if self.tolerance.is_some_and(|v| v < 0.0)
            || matches!((self.minimum,self.maximum),(Some(a),Some(b)) if a > b)
        {
            return Err(DomainError("Invalid engineering bounds or tolerance"));
        }
        if let Some(target) = &self.target {
            match target {
                EngineeringValue::Number(v) if !v.is_finite() => {
                    return Err(DomainError("Engineering numbers must be finite"));
                }
                EngineeringValue::Range { minimum, maximum }
                    if !minimum.is_finite() || !maximum.is_finite() || minimum > maximum =>
                {
                    return Err(DomainError("Invalid target range"));
                }
                EngineeringValue::Dimensions(v)
                    if !(2..=3).contains(&v.len())
                        || v.iter().any(|n| !n.is_finite() || *n <= 0.0) =>
                {
                    return Err(DomainError(
                        "Dimensions need two or three positive finite axes",
                    ));
                }
                EngineeringValue::Text(v) => bounded(v, 2000, true)?,
                EngineeringValue::List(v) => {
                    if v.is_empty() || v.len() > 32 {
                        return Err(DomainError("Invalid engineering value list"));
                    }
                    for s in v {
                        bounded(s, 160, true)?;
                    }
                }
                _ => {}
            }
            let compatible = matches!(
                (self.requirement_type, target),
                (RequirementType::Boolean, EngineeringValue::Boolean(_))
                    | (
                        RequirementType::Numeric
                            | RequirementType::Duration
                            | RequirementType::Quantity,
                        EngineeringValue::Number(_)
                    )
                    | (RequirementType::Range, EngineeringValue::Range { .. })
                    | (RequirementType::Dimension, EngineeringValue::Dimensions(_))
                    | (
                        RequirementType::Text | RequirementType::Interface,
                        EngineeringValue::Text(_)
                    )
                    | (
                        RequirementType::Enum,
                        EngineeringValue::Text(_) | EngineeringValue::List(_)
                    )
            );
            if !compatible {
                return Err(DomainError("Target kind does not match requirement type"));
            }
        }
        if (self.minimum.is_some() || self.maximum.is_some() || self.tolerance.is_some())
            && !matches!(
                self.requirement_type,
                RequirementType::Numeric | RequirementType::Duration | RequirementType::Quantity
            )
        {
            return Err(DomainError(
                "Scalar bounds require a numeric requirement type",
            ));
        }
        Ok(())
    }
}
pub fn bounded(value: &str, maximum: usize, required: bool) -> Result<(), DomainError> {
    if (required && value.trim().is_empty())
        || value.chars().count() > maximum
        || value.contains('\0')
    {
        return Err(DomainError(
            "Text is empty, oversized, or contains a null character",
        ));
    }
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftRequirement {
    pub content: RequirementContent,
    pub origin: RequirementOrigin,
    pub confidence: Confidence,
    pub rationale: String,
    pub source_text: String,
    pub assumptions: Vec<String>,
    /// Zero-based extraction indices; translated to stable IDs by the backend.
    pub dependencies: Vec<usize>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftIssue {
    pub category: RequirementCategory,
    pub source_text: String,
    pub question: String,
    pub reason: String,
    pub importance: Priority,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftConflict {
    pub requirement_indices: Vec<usize>,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementExtractionResult {
    pub requirements: Vec<DraftRequirement>,
    pub missing_information: Vec<DraftIssue>,
    pub ambiguities: Vec<DraftIssue>,
    pub assumptions: Vec<DraftIssue>,
    pub conflicts: Vec<DraftConflict>,
    pub summary: String,
}
impl DraftRequirement {
    /// Validate one AI extraction record in its original dependency-index context.
    pub fn validate_extracted(
        &self,
        source: &str,
        index: usize,
        count: usize,
    ) -> Result<(), DomainError> {
        self.content.validate()?;
        if self.origin == RequirementOrigin::EngineerAdded {
            return Err(DomainError("AI cannot declare engineer-added requirements"));
        }
        bounded(&self.rationale, 2000, true)?;
        bounded(
            &self.source_text,
            4000,
            self.origin == RequirementOrigin::UserStated,
        )?;
        if !self.source_text.is_empty() && !source.contains(&self.source_text) {
            return Err(DomainError(
                "Source text must be an exact excerpt of submitted input",
            ));
        }
        crate::requirement_quantities::validate(self)?;
        // A numeric inference must be submitted as a clarification/assumption,
        // not silently promoted to a concrete product constraint.
        if self.origin == RequirementOrigin::AiInferred
            && (self.content.target.as_ref().is_some_and(|v| {
                matches!(
                    v,
                    EngineeringValue::Number(_)
                        | EngineeringValue::Range { .. }
                        | EngineeringValue::Dimensions(_)
                )
            }) || self.content.minimum.is_some()
                || self.content.maximum.is_some()
                || self.content.tolerance.is_some())
        {
            return Err(DomainError(
                "AI-inferred numeric constraints require explicit engineer input; report an assumption or missing information instead",
            ));
        }
        if self.assumptions.len() > 20 || self.dependencies.len() > count {
            return Err(DomainError("Too many assumptions or dependencies"));
        }
        for a in &self.assumptions {
            bounded(a, 1000, true)?;
        }
        if self.dependencies.iter().any(|i| *i >= count || *i == index) {
            return Err(DomainError("Invalid dependency index"));
        }
        Ok(())
    }
}
impl RequirementExtractionResult {
    pub fn validate(&self, source: &str) -> Result<(), DomainError> {
        bounded(source, 30_000, true)?;
        bounded(&self.summary, 4000, true)?;
        if self.requirements.is_empty() || self.requirements.len() > 100 {
            return Err(DomainError("Extraction must contain 1–100 requirements"));
        }
        let count = self.requirements.len();
        for (index, r) in self.requirements.iter().enumerate() {
            r.validate_extracted(source, index, count)?;
        }
        for group in [
            &self.missing_information,
            &self.ambiguities,
            &self.assumptions,
        ] {
            if group.len() > 50 {
                return Err(DomainError("Too many analysis issues"));
            }
            for issue in group {
                bounded(&issue.question, 1000, true)?;
                bounded(&issue.reason, 2000, true)?;
                bounded(&issue.source_text, 4000, false)?;
                if !issue.source_text.is_empty() && !source.contains(&issue.source_text) {
                    return Err(DomainError("Issue source text must be an exact excerpt"));
                }
            }
        }
        if self.conflicts.len() > 100 {
            return Err(DomainError("Too many conflicts"));
        }
        for conflict in &self.conflicts {
            bounded(&conflict.reason, 2000, true)?;
            if conflict
                .requirement_indices
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                < 2
                || conflict.requirement_indices.len() < 2
                || conflict.requirement_indices.len() > count
                || conflict.requirement_indices.iter().any(|i| *i >= count)
            {
                return Err(DomainError("Invalid conflict references"));
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineeringRequirement {
    pub id: String,
    pub project_id: Uuid,
    pub analysis_id: Option<Uuid>,
    pub content: RequirementContent,
    pub origin: RequirementOrigin,
    pub confidence: Option<Confidence>,
    pub verification_status: VerificationState,
    pub review_status: ReviewStatus,
    pub rationale: String,
    pub source_text: String,
    pub assumptions: Vec<String>,
    pub dependencies: Vec<String>,
    pub revision: i64,
    pub content_revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
impl EngineeringRequirement {
    pub fn review(&mut self, next: ReviewStatus) -> Result<(), DomainError> {
        if next == ReviewStatus::ModifiedByEngineer {
            return Err(DomainError("Modification status requires an edit"));
        }
        self.review_status = next;
        // Human approval never promotes engineering verification.
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisIssue {
    pub id: String,
    pub analysis_id: Uuid,
    pub kind: IssueKind,
    pub category: RequirementCategory,
    pub source_text: String,
    pub question: String,
    pub reason: String,
    pub importance: Priority,
    pub status: IssueStatus,
    pub answer: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementConflict {
    pub id: String,
    pub requirement_ids: Vec<String>,
    pub reason: String,
    pub method: ConflictMethod,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetadata {
    pub id: Uuid,
    pub project_id: Uuid,
    pub source_text: String,
    pub provider: String,
    pub model: String,
    pub prompt_version: String,
    pub summary: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementWorkspace {
    pub requirements: Vec<EngineeringRequirement>,
    pub analyses: Vec<AnalysisMetadata>,
    pub missing_information: Vec<AnalysisIssue>,
    pub ambiguities: Vec<AnalysisIssue>,
    pub assumptions: Vec<AnalysisIssue>,
    pub conflicts: Vec<RequirementConflict>,
}
pub fn requirement_id(sequence: i64) -> String {
    format!("REQ-{sequence:03}")
}
/// Conservative scalar contradiction detection: identical category/title/unit only.
/// No unit conversion, electrical feasibility, or inferred equivalence is performed.
pub fn detect_conflicts(requirements: &[EngineeringRequirement]) -> Vec<RequirementConflict> {
    fn interval(c: &RequirementContent) -> Option<(f64, f64)> {
        match &c.target {
            Some(EngineeringValue::Number(v)) if c.minimum.is_none() && c.maximum.is_none() => {
                Some((
                    *v - c.tolerance.unwrap_or(0.0),
                    *v + c.tolerance.unwrap_or(0.0),
                ))
            }
            Some(EngineeringValue::Range { minimum, maximum }) => Some((*minimum, *maximum)),
            _ if c.minimum.is_some() || c.maximum.is_some() => Some((
                c.minimum.unwrap_or(f64::NEG_INFINITY),
                c.maximum.unwrap_or(f64::INFINITY),
            )),
            _ => None,
        }
    }
    let mut result = Vec::new();
    for (i, a) in requirements.iter().enumerate() {
        if a.review_status == ReviewStatus::Rejected {
            continue;
        }
        for b in requirements.iter().skip(i + 1) {
            if a.project_id != b.project_id
                || b.review_status == ReviewStatus::Rejected
                || a.content.category != b.content.category
                || a.content.title.trim().to_lowercase() != b.content.title.trim().to_lowercase()
                || a.content.unit != b.content.unit
            {
                continue;
            }
            if let (Some((amin, amax)), Some((bmin, bmax))) =
                (interval(&a.content), interval(&b.content))
                && (amin > bmax || bmin > amax)
            {
                result.push(RequirementConflict { id:format!("CONFLICT-{}-{}",a.id,b.id), requirement_ids:vec![a.id.clone(),b.id.clone()], reason:"Non-overlapping scalar constraints with the same category, title, and unit. Engineer resolution is required.".into(),method:ConflictMethod::RuleDetected });
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn content() -> RequirementContent {
        RequirementContent {
            category: RequirementCategory::Mechanical,
            title: "PCB width".into(),
            description: "Scalar PCB width constraint".into(),
            requirement_type: RequirementType::Numeric,
            target: None,
            unit: Some("mm".into()),
            tolerance: None,
            minimum: None,
            maximum: Some(30.0),
            priority: Priority::Unresolved,
        }
    }
    fn requirement(id: &str, c: RequirementContent) -> EngineeringRequirement {
        EngineeringRequirement {
            id: id.into(),
            project_id: Uuid::nil(),
            analysis_id: None,
            content: c,
            origin: RequirementOrigin::UserStated,
            confidence: Some(Confidence::High),
            verification_status: VerificationState::Unverified,
            review_status: ReviewStatus::PendingReview,
            rationale: String::new(),
            source_text: String::new(),
            assumptions: vec![],
            dependencies: vec![],
            revision: 1,
            content_revision: 1,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }
    #[test]
    fn stable_identifier_format_does_not_depend_on_row_count() {
        assert_eq!(requirement_id(1), "REQ-001");
        assert_eq!(requirement_id(1000), "REQ-1000");
        assert_eq!(requirement_id(3), "REQ-003");
    }
    #[test]
    fn vocabulary_and_values_round_trip() {
        assert_eq!(
            serde_json::to_string(&RequirementCategory::Gnss).unwrap(),
            "\"GNSS\""
        );
        assert_eq!(
            serde_json::to_string(&RequirementOrigin::AiInferred).unwrap(),
            "\"AI_INFERRED\""
        );
        assert_eq!(
            serde_json::to_string(&Priority::Unresolved).unwrap(),
            "\"UNRESOLVED\""
        );
        for value in [
            EngineeringValue::Number(72.0),
            EngineeringValue::Boolean(true),
            EngineeringValue::Text("Li-Po".into()),
            EngineeringValue::Range {
                minimum: -20.0,
                maximum: 60.0,
            },
            EngineeringValue::Dimensions(vec![45.0, 35.0]),
            EngineeringValue::List(vec!["USA".into()]),
        ] {
            let decoded: EngineeringValue =
                serde_json::from_str(&serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(value, decoded);
        }
    }
    #[test]
    fn validates_typed_targets_and_bounds() {
        let mut c = content();
        assert!(c.validate().is_ok());
        c.minimum = Some(40.0);
        assert!(c.validate().is_err());
        c.minimum = None;
        c.target = Some(EngineeringValue::Boolean(true));
        assert!(c.validate().is_err());
        c.target = Some(EngineeringValue::Number(f64::INFINITY));
        assert!(c.validate().is_err());
        c.requirement_type = RequirementType::Dimension;
        c.maximum = None;
        c.target = Some(EngineeringValue::Dimensions(vec![0.0, 35.0]));
        assert!(c.validate().is_err());
    }
    #[test]
    fn human_review_never_promotes_verification() {
        let mut r = requirement("REQ-001", content());
        for status in [
            ReviewStatus::Approved,
            ReviewStatus::Rejected,
            ReviewStatus::NeedsClarification,
            ReviewStatus::PendingReview,
        ] {
            r.review(status).unwrap();
            assert_eq!(r.verification_status, VerificationState::Unverified);
        }
        assert!(r.review(ReviewStatus::ModifiedByEngineer).is_err());
    }
    #[test]
    fn detects_only_clear_comparable_scalar_conflicts() {
        let a = requirement("REQ-001", content());
        let mut c = content();
        c.minimum = Some(40.0);
        c.maximum = None;
        let mut b = requirement("REQ-002", c);
        assert_eq!(detect_conflicts(&[a.clone(), b.clone()]).len(), 1);
        b.content.unit = Some("cm".into());
        assert!(detect_conflicts(&[a.clone(), b.clone()]).is_empty());
        b.content.unit = Some("mm".into());
        b.review_status = ReviewStatus::Rejected;
        assert!(detect_conflicts(&[a, b]).is_empty());
    }
    #[test]
    fn rejects_forged_source_and_engineer_origin() {
        let mut x: RequirementExtractionResult = serde_json::from_str(include_str!(
            "../../server/tests/fixtures/extraction-v1.json"
        ))
        .unwrap();
        let source = include_str!("../../server/tests/fixtures/input.txt");
        assert!(x.validate(source).is_ok());
        x.requirements[0].source_text = "Invented excerpt".into();
        assert!(x.validate(source).is_err());
        x.requirements[0].source_text = String::new();
        x.requirements[0].origin = RequirementOrigin::EngineerAdded;
        assert!(x.validate(source).is_err());
    }
}
