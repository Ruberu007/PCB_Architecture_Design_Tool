//! Research coverage is not engineering verification. Human research approval is not design selection.
use crate::{
    DomainError,
    requirements::{Confidence, EngineeringValue, bounded},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
macro_rules! vocab {($n:ident {$($v:ident),+ $(,)?})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)] #[serde(rename_all="SCREAMING_SNAKE_CASE")] pub enum $n{$($v),+}};}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustTier {
    #[serde(rename = "TIER_1_MANUFACTURER")]
    Tier1Manufacturer,
    #[serde(rename = "TIER_2_AUTHORIZED_DISTRIBUTOR")]
    Tier2AuthorizedDistributor,
    #[serde(rename = "TIER_3_AUTHORITATIVE_ENGINEERING_SOURCE")]
    Tier3AuthoritativeEngineeringSource,
    #[serde(rename = "TIER_4_COMMUNITY")]
    Tier4Community,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}

vocab!(SourceType {
    Datasheet,
    ReferenceDesign,
    ApplicationNote,
    HardwareDesignGuide,
    UserGuide,
    EvaluationBoard,
    Schematic,
    ProductPage,
    TechnicalNote,
    Standard,
    RegulatoryDocument,
    AcademicPaper,
    DistributorPage,
    CommunitySource,
    Other
});
vocab!(SourceStatus {
    Discovered,
    Fetched,
    Parsed,
    ReviewRequired,
    Approved,
    Rejected,
    Unavailable,
    Stale,
    Error
});
vocab!(EvidenceReview {
    PendingReview,
    Approved,
    Rejected,
    NeedsClarification
});
vocab!(ExtractionMethod {
    AiExtracted,
    RuleExtracted,
    EngineerAdded,
    ManualImport
});
vocab!(SupportLevel {
    Supports,
    PartiallySupports,
    Contradicts,
    Related,
    Insufficient
});
vocab!(ClaimType {
    Capability,
    ElectricalLimit,
    RfLimit,
    Safety,
    Regulatory,
    ComponentSpecification,
    Context,
    Architecture
});
vocab!(CoverageStatus {
    NoEvidence,
    PartialEvidence,
    EvidenceFound,
    ReviewedEvidence
});
vocab!(ResearchStatus {
    Queued,
    Planning,
    Searching,
    Processing,
    ReviewRequired,
    Completed,
    Partial,
    Failed,
    Cancelled
});
vocab!(QueryStatus {
    Queued,
    Searching,
    Completed,
    Failed,
    Skipped
});
vocab!(ArchitectureType {
    ManufacturerReferenceDesign,
    EvaluationBoardArchitecture,
    ApplicationArchitecture,
    DevelopmentKitArchitecture
});
vocab!(ArchitectureStatus {
    Discovered,
    AiIdentified,
    EngineerApproved,
    EngineerRejected,
    ReviewRequired
});
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceLocator {
    pub page: Option<u32>,
    pub section: Option<String>,
    pub heading: Option<String>,
    pub table: Option<String>,
    pub figure: Option<String>,
    pub anchor: Option<String>,
    pub paragraph: Option<u32>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub index: usize,
    pub text: String,
    pub locator: EvidenceLocator,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineeringSource {
    pub id: String,
    pub project_id: Uuid,
    pub title: String,
    pub publisher: Option<String>,
    pub manufacturer: Option<String>,
    pub url: String,
    pub canonical_url: String,
    pub domain: String,
    pub source_type: SourceType,
    pub trust_tier: TrustTier,
    pub document_number: Option<String>,
    pub document_revision: Option<String>,
    pub publication_date: Option<String>,
    pub retrieved_at: Option<String>,
    pub content_hash: Option<String>,
    pub status: SourceStatus,
    pub error_summary: Option<String>,
    pub requirement_ids: Vec<String>,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRequirementLink {
    pub requirement_id: String,
    pub content_revision: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineeringEvidence {
    pub id: String,
    pub project_id: Uuid,
    pub source_id: String,
    pub requirement_links: Vec<EvidenceRequirementLink>,
    pub claim: String,
    pub claim_type: ClaimType,
    pub support_level: SupportLevel,
    pub extracted_value: Option<EngineeringValue>,
    pub unit: Option<String>,
    pub evidence_text: String,
    pub locator: EvidenceLocator,
    pub extraction_method: ExtractionMethod,
    pub confidence: Confidence,
    pub review_status: EvidenceReview,
    pub source_hash: String,
    pub source_chunk_index: usize,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchQuery {
    pub id: String,
    pub session_id: String,
    pub requirement_ids: Vec<String>,
    pub topic: String,
    pub query: String,
    pub preferred_domains: Vec<String>,
    pub source_types: Vec<SourceType>,
    pub status: QueryStatus,
    pub result_count: usize,
    pub error_summary: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchSession {
    pub id: String,
    pub project_id: Uuid,
    pub requirement_ids: Vec<String>,
    pub status: ResearchStatus,
    pub search_provider: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub query_count: usize,
    pub sources_discovered: usize,
    pub sources_accepted: usize,
    pub extraction_calls: usize,
    pub error_summary: Option<String>,
    pub queries: Vec<ResearchQuery>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceArchitecture {
    pub id: String,
    pub project_id: Uuid,
    pub name: String,
    pub manufacturer: Option<String>,
    pub description: String,
    pub source_ids: Vec<String>,
    pub related_requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub functional_blocks: Vec<String>,
    pub architecture_type: ArchitectureType,
    pub status: ArchitectureStatus,
    pub confidence: Confidence,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementCoverage {
    pub requirement_id: String,
    pub status: CoverageStatus,
    pub tier_1_evidence: usize,
    pub lower_tier_evidence: usize,
    pub approved_evidence: usize,
    pub conflicting_evidence: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchExtractionReport {
    pub status: String,
    pub source_id: String,
    pub provider: String,
    pub model: String,
    pub prompt_version: String,
    pub unsupported: Vec<String>,
    pub conflicts: Vec<String>,
    pub notes: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchWorkspace {
    pub extraction_reports: Vec<ResearchExtractionReport>,
    pub sessions: Vec<ResearchSession>,
    pub sources: Vec<EngineeringSource>,
    pub evidence: Vec<EngineeringEvidence>,
    pub architectures: Vec<ReferenceArchitecture>,
    pub coverage: Vec<RequirementCoverage>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCandidate {
    pub requirement_ids: Vec<String>,
    pub chunk_index: usize,
    pub claim: String,
    pub claim_type: ClaimType,
    pub support_level: SupportLevel,
    pub extracted_value: Option<EngineeringValue>,
    pub unit: Option<String>,
    pub evidence_text: String,
    pub locator: EvidenceLocator,
    pub confidence: Confidence,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureCandidate {
    pub name: String,
    pub description: String,
    pub architecture_type: ArchitectureType,
    pub evidence_indices: Vec<usize>,
    pub functional_blocks: Vec<String>,
    pub confidence: Confidence,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceExtraction {
    pub evidence_candidates: Vec<EvidenceCandidate>,
    pub architectures: Vec<ArchitectureCandidate>,
    pub unsupported: Vec<String>,
    pub conflicts: Vec<String>,
    pub notes: String,
}
pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn authoritative(tier: TrustTier, kind: ClaimType) -> bool {
    match kind {
        ClaimType::ElectricalLimit | ClaimType::RfLimit | ClaimType::ComponentSpecification => {
            tier == TrustTier::Tier1Manufacturer
        }
        ClaimType::Safety | ClaimType::Regulatory => matches!(
            tier,
            TrustTier::Tier1Manufacturer | TrustTier::Tier3AuthoritativeEngineeringSource
        ),
        _ => matches!(
            tier,
            TrustTier::Tier1Manufacturer
                | TrustTier::Tier2AuthorizedDistributor
                | TrustTier::Tier3AuthoritativeEngineeringSource
        ),
    }
}
impl EvidenceExtraction {
    pub fn validate(
        &self,
        requirements: &[String],
        chunks: &[DocumentChunk],
    ) -> Result<(), DomainError> {
        if self.evidence_candidates.len() > 24
            || self.architectures.len() > 4
            || self.unsupported.len() > 100
            || self.conflicts.len() > 24
        {
            return Err(DomainError("Too many research candidates"));
        }
        bounded(&self.notes, 2000, false)?;
        for text in self.unsupported.iter().chain(self.conflicts.iter()) {
            bounded(text, 1000, true)?;
        }
        for e in &self.evidence_candidates {
            bounded(&e.claim, 1000, true)?;
            bounded(&e.evidence_text, 600, true)?;
            if e.requirement_ids.is_empty()
                || e.requirement_ids.len() > requirements.len()
                || e.requirement_ids
                    .iter()
                    .any(|id| !requirements.contains(id))
            {
                return Err(DomainError("Unknown requirement reference"));
            }
            let chunk = chunks
                .iter()
                .find(|c| c.index == e.chunk_index)
                .ok_or(DomainError("Unknown document chunk"))?;
            if !normalize(&chunk.text).contains(&normalize(&e.evidence_text))
                || e.locator != chunk.locator
            {
                return Err(DomainError("Evidence quotation or locator is not grounded"));
            }
            if let Some(unit) = &e.unit {
                bounded(unit, 40, true)?;
            }
            if let Some(value) = &e.extracted_value {
                let values: Vec<String> = match value {
                    EngineeringValue::Number(v) => {
                        if !v.is_finite() {
                            return Err(DomainError("Invalid value"));
                        }
                        vec![v.to_string()]
                    }
                    EngineeringValue::Boolean(v) => vec![v.to_string()],
                    EngineeringValue::Text(v) => {
                        bounded(v, 160, true)?;
                        vec![v.clone()]
                    }
                    EngineeringValue::Range { minimum, maximum } => {
                        if !minimum.is_finite() || !maximum.is_finite() || minimum > maximum {
                            return Err(DomainError("Invalid range"));
                        }
                        vec![minimum.to_string(), maximum.to_string()]
                    }
                    EngineeringValue::List(v) => {
                        if v.len() > 16 {
                            return Err(DomainError("Invalid value list"));
                        }
                        v.clone()
                    }
                    EngineeringValue::Dimensions(v) => {
                        if !(2..=3).contains(&v.len())
                            || v.iter().any(|n| !n.is_finite() || *n <= 0.0)
                        {
                            return Err(DomainError("Invalid dimensions"));
                        }
                        v.iter().map(ToString::to_string).collect()
                    }
                };
                if values
                    .iter()
                    .any(|v| v.is_empty() || !literal_occurs(&e.evidence_text, v))
                {
                    return Err(DomainError(
                        "Extracted value must occur in supporting excerpt; no conversion is permitted",
                    ));
                }
            }
            if e.unit
                .as_ref()
                .is_some_and(|unit| !unit_occurs(&e.evidence_text, unit))
            {
                return Err(DomainError("Unit is not supported by the excerpt"));
            }
        }
        for a in &self.architectures {
            bounded(&a.name, 160, true)?;
            bounded(&a.description, 2000, true)?;
            if a.evidence_indices.is_empty()
                || a.evidence_indices
                    .iter()
                    .any(|i| *i >= self.evidence_candidates.len())
                || a.functional_blocks.len() > 20
            {
                return Err(DomainError("Architecture must reference grounded evidence"));
            }
            for b in &a.functional_blocks {
                bounded(b, 160, true)?;
                if !a.evidence_indices.iter().any(|i| {
                    normalize(&self.evidence_candidates[*i].evidence_text)
                        .to_lowercase()
                        .contains(&normalize(b).to_lowercase())
                }) {
                    return Err(DomainError("Functional block has no supporting excerpt"));
                }
            }
        }
        Ok(())
    }
}

// Unit spelling and case are significant (mW and MW are different units).
pub(crate) fn unit_occurs(text: &str, unit: &str) -> bool {
    let letter = |c: char| c.is_alphabetic() || c == '°';
    text.match_indices(unit).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(letter)
            && !text[i + unit.len()..]
                .chars()
                .next()
                .is_some_and(|c| letter(c) || c.is_ascii_digit())
    })
}
// Do not accept a number embedded in another number, such as 3 in 30 or -3.
fn literal_occurs(text: &str, value: &str) -> bool {
    let text = normalize(text).to_lowercase();
    let value = normalize(value).to_lowercase();
    if value.parse::<f64>().is_err() {
        return text.contains(&value);
    }
    text.match_indices(&value).any(|(i, _)| {
        let numeric = |c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-');
        !text[..i].chars().next_back().is_some_and(numeric)
            && !text[i + value.len()..].chars().next().is_some_and(numeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (EvidenceExtraction, Vec<DocumentChunk>) {
        let locator = EvidenceLocator {
            page: Some(7),
            ..Default::default()
        };
        let chunks = vec![DocumentChunk {
            index: 3,
            text: "Supply voltage is 3.3 V; cold start is 30 s. GNSS receiver uses an antenna."
                .into(),
            locator: locator.clone(),
        }];
        let e = EvidenceCandidate {
            requirement_ids: vec!["REQ-001".into()],
            chunk_index: 3,
            claim: "Supply voltage specification".into(),
            claim_type: ClaimType::ElectricalLimit,
            support_level: SupportLevel::PartiallySupports,
            extracted_value: Some(EngineeringValue::Number(3.3)),
            unit: Some("V".into()),
            evidence_text: "Supply voltage is 3.3 V".into(),
            locator,
            confidence: Confidence::Medium,
        };
        (
            EvidenceExtraction {
                evidence_candidates: vec![e],
                architectures: vec![],
                unsupported: vec![],
                conflicts: vec![],
                notes: String::new(),
            },
            chunks,
        )
    }
    #[test]
    fn grounding_rejects_fabricated_quotes_pages_values_units_and_ids() {
        let (e, chunks) = fixture();
        let ids = vec!["REQ-001".into()];
        assert!(e.validate(&ids, &chunks).is_ok());
        for mutation in 0..6 {
            let mut e = e.clone();
            let c = &mut e.evidence_candidates[0];
            match mutation {
                0 => c.evidence_text = "Invented 3.3 V specification".into(),
                1 => c.locator.page = Some(8),
                2 => c.extracted_value = Some(EngineeringValue::Number(3.0)),
                3 => c.unit = Some("mA".into()),
                4 => c.requirement_ids = vec!["REQ-002".into()],
                _ => c.chunk_index = 0,
            };
            assert!(e.validate(&ids, &chunks).is_err(), "mutation {mutation}");
        }
    }
    #[test]
    fn numeric_values_must_not_match_substrings_or_unstated_conversion() {
        assert!(!literal_occurs("30 s", "3"));
        assert!(!literal_occurs("-3 V", "3"));
        assert!(!literal_occurs("0.3 V", "3"));
        assert!(!literal_occurs("3.3 V", "3300"));
        assert!(literal_occurs("3.3 V", "3.3"));
        assert!(literal_occurs("-3 V", "-3"));
        assert!(!unit_occurs("1 MW", "mW"));
        assert!(!unit_occurs("Voltage 3.3 input", "V"));
        assert!(unit_occurs("3.3V supply", "V"));
        assert!(!unit_occurs("30mm board", "m"));
    }
    #[test]
    fn architectures_require_actual_block_quotes_and_evidence_links() {
        let (mut e, chunks) = fixture();
        e.architectures.push(ArchitectureCandidate {
            name: "Reference design".into(),
            description: "Documented architecture".into(),
            architecture_type: ArchitectureType::ManufacturerReferenceDesign,
            evidence_indices: vec![0],
            functional_blocks: vec!["battery charger".into()],
            confidence: Confidence::Low,
        });
        assert!(e.validate(&["REQ-001".into()], &chunks).is_err());
        e.architectures[0].functional_blocks.clear();
        e.architectures[0].evidence_indices = vec![9];
        assert!(e.validate(&["REQ-001".into()], &chunks).is_err());
    }
}
