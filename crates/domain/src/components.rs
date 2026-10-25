//! Evidence-backed candidates. Existence, suitability, recommendation and selection are distinct.
use crate::{
    DomainError,
    research::{DocumentChunk, EngineeringEvidence, EngineeringSource, TrustTier, normalize},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
macro_rules! vocabulary {($name:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $name{$($v),+}};}
vocabulary!(Identity {
    Discovered,
    IdentityConfirmed,
    IdentityUnconfirmed,
    ConflictingIdentity,
    Obsolete,
    Rejected
});
vocabulary!(Review {
    PendingReview,
    Reviewed,
    Rejected,
    NeedsInvestigation
});
vocabulary!(Status {
    Pass,
    Fail,
    Warning,
    NotVerified
});
vocabulary!(Suitability {
    Eligible,
    ConditionallyEligible,
    Ineligible,
    InsufficientEvidence
});
vocabulary!(Basis {
    RecommendedOperating,
    AbsoluteMaximum,
    TypicalCharacteristic,
    GuaranteedLimit,
    Other
});
vocabulary!(Sampling {
    PerChannel,
    Aggregate,
    Simultaneous,
    Multiplexed,
    Unspecified
});
vocabulary!(Operation {
    ContainsRange,
    AtLeast,
    AtMost,
    Includes,
    Equals,
    DimensionsFit,
    Unresolved
});
vocabulary!(Lifecycle {
    Active,
    NotRecommendedForNewDesigns,
    LastTimeBuy,
    Obsolete,
    Unknown
});
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    #[serde(rename = "V")]
    V,
    #[serde(rename = "mV")]
    Mv,
    #[serde(rename = "A")]
    A,
    #[serde(rename = "mA")]
    Ma,
    #[serde(rename = "uA")]
    Ua,
    #[serde(rename = "W")]
    W,
    #[serde(rename = "mW")]
    Mw,
    #[serde(rename = "Hz")]
    Hz,
    #[serde(rename = "kHz")]
    Khz,
    #[serde(rename = "MHz")]
    Mhz,
    #[serde(rename = "GHz")]
    Ghz,
    #[serde(rename = "S/s")]
    Sps,
    #[serde(rename = "kS/s")]
    Ksps,
    #[serde(rename = "MS/s")]
    Msps,
    #[serde(rename = "GS/s")]
    Gsps,
    #[serde(rename = "bit/s")]
    Bps,
    #[serde(rename = "Mbit/s")]
    Mbps,
    #[serde(rename = "Gbit/s")]
    Gbps,
    #[serde(rename = "mm")]
    Mm,
    #[serde(rename = "cm")]
    Cm,
    #[serde(rename = "m")]
    M,
    #[serde(rename = "C")]
    C,
    #[serde(rename = "bit")]
    Bit,
    #[serde(rename = "byte")]
    Byte,
    #[serde(rename = "KiB")]
    Kib,
    #[serde(rename = "MiB")]
    Mib,
    #[serde(rename = "s")]
    S,
    #[serde(rename = "ms")]
    Ms,
    #[serde(rename = "us")]
    Us,
    #[serde(rename = "Ohm")]
    Ohm,
    #[serde(rename = "dBm")]
    Dbm,
    #[serde(rename = "dB")]
    Db,
    #[serde(rename = "ratio")]
    Ratio,
    #[serde(rename = "%")]
    Percent,
    #[serde(rename = "count")]
    Count,
    #[serde(rename = "min")]
    Minute,
    #[serde(rename = "h")]
    Hour,
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "ns")]
    Ns,
    #[serde(rename = "J")]
    J,
    #[serde(rename = "Wh")]
    Wh,
    #[serde(rename = "mWh")]
    Mwh,
    #[serde(rename = "Ah")]
    Ah,
    #[serde(rename = "mAh")]
    Mah,
    #[serde(rename = "byte/s")]
    BytesPerSecond,
    #[serde(rename = "MB/s")]
    MegabytesPerSecond,
    #[serde(rename = "MiB/s")]
    MebibytesPerSecond,
    #[serde(rename = "K")]
    Kelvin,
    #[serde(rename = "F")]
    Fahrenheit,
    #[serde(rename = "none")]
    None,
}
impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::V => "V",
            Self::Mv => "mV",
            Self::A => "A",
            Self::Ma => "mA",
            Self::Ua => "uA",
            Self::W => "W",
            Self::Mw => "mW",
            Self::Hz => "Hz",
            Self::Khz => "kHz",
            Self::Mhz => "MHz",
            Self::Ghz => "GHz",
            Self::Sps => "S/s",
            Self::Ksps => "kS/s",
            Self::Msps => "MS/s",
            Self::Gsps => "GS/s",
            Self::Bps => "bit/s",
            Self::Mbps => "Mbit/s",
            Self::Gbps => "Gbit/s",
            Self::Mm => "mm",
            Self::Cm => "cm",
            Self::M => "m",
            Self::C => "C",
            Self::Bit => "bit",
            Self::Byte => "byte",
            Self::Kib => "KiB",
            Self::Mib => "MiB",
            Self::S => "s",
            Self::Ms => "ms",
            Self::Us => "us",
            Self::Ohm => "Ohm",
            Self::Dbm => "dBm",
            Self::Db => "dB",
            Self::Ratio => "ratio",
            Self::Percent => "%",
            Self::Count => "count",
            Self::Minute => "min",
            Self::Hour => "h",
            Self::Day => "day",
            Self::Ns => "ns",
            Self::J => "J",
            Self::Wh => "Wh",
            Self::Mwh => "mWh",
            Self::Ah => "Ah",
            Self::Mah => "mAh",
            Self::BytesPerSecond => "byte/s",
            Self::MegabytesPerSecond => "MB/s",
            Self::MebibytesPerSecond => "MiB/s",
            Self::Kelvin => "K",
            Self::Fahrenheit => "F",
            Self::None => "none",
        }
    }
    pub fn dimension(self) -> &'static str {
        match self {
            Self::V | Self::Mv => "voltage",
            Self::A | Self::Ma | Self::Ua => "current",
            Self::W | Self::Mw => "power",
            Self::Hz | Self::Khz | Self::Mhz | Self::Ghz => "frequency",
            Self::Sps | Self::Ksps | Self::Msps | Self::Gsps => "sampling",
            Self::Bps
            | Self::Mbps
            | Self::Gbps
            | Self::BytesPerSecond
            | Self::MegabytesPerSecond
            | Self::MebibytesPerSecond => "data_rate",
            Self::Mm | Self::Cm | Self::M => "length",
            Self::C | Self::Kelvin | Self::Fahrenheit => "temperature",
            Self::Bit => "resolution",
            Self::Byte | Self::Kib | Self::Mib => "memory",
            Self::S | Self::Ms | Self::Us | Self::Minute | Self::Hour | Self::Day | Self::Ns => {
                "time"
            }
            Self::Ohm => "impedance",
            Self::Dbm => "rf_power",
            Self::Db => "gain",
            Self::Ratio | Self::Percent => "fraction",
            Self::Count => "count",
            Self::J | Self::Wh | Self::Mwh => "energy",
            Self::Ah | Self::Mah => "capacity",
            Self::None => "none",
        }
    }
    pub fn factor(self) -> f64 {
        match self {
            Self::Mv | Self::Ma | Self::Mw | Self::Ms | Self::Mm => 1e-3,
            Self::Ua | Self::Us => 1e-6,
            Self::Khz | Self::Ksps => 1e3,
            Self::Mhz | Self::Msps | Self::Mbps => 1e6,
            Self::Ghz | Self::Gsps | Self::Gbps => 1e9,
            Self::Cm | Self::Percent => 0.01,
            Self::Minute => 60.,
            Self::Hour => 3600.,
            Self::Day => 86400.,
            Self::Ns => 1e-9,
            Self::Wh => 3600.,
            Self::Mwh => 3.6,
            Self::Ah => 3600.,
            Self::Mah => 3.6,
            Self::BytesPerSecond => 8.,
            Self::MegabytesPerSecond => 8e6,
            Self::MebibytesPerSecond => 8388608.,
            Self::Fahrenheit => 5. / 9.,
            Self::Kib => 1024.,
            Self::Mib => 1048576.,
            _ => 1.,
        }
    }
    pub fn normalize(self, v: f64) -> Option<f64> {
        let x = match self {
            Self::Kelvin => v - 273.15,
            Self::Fahrenheit => (v - 32.) * 5. / 9.,
            _ => v * self.factor(),
        };
        (v.is_finite() && x.is_finite()).then_some(x)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum Value {
    Numeric {
        minimum: Option<f64>,
        typical: Option<f64>,
        maximum: Option<f64>,
    },
    Range {
        minimum: f64,
        maximum: f64,
    },
    Boolean {
        value: bool,
    },
    Enum {
        value: String,
    },
    Text {
        value: String,
    },
    List {
        values: Vec<String>,
    },
    Dimension {
        values: Vec<f64>,
    },
    Curve {
        points: Vec<[f64; 2]>,
    },
    Table {
        columns: Vec<String>,
        rows: Vec<Vec<f64>>,
    },
    Unknown,
}
impl Value {
    pub fn numbers(&self) -> Vec<f64> {
        match self {
            Self::Numeric {
                minimum,
                typical,
                maximum,
            } => [*minimum, *typical, *maximum]
                .into_iter()
                .flatten()
                .collect(),
            Self::Range { minimum, maximum } => vec![*minimum, *maximum],
            Self::Dimension { values } => values.clone(),
            Self::Curve { points } => points.iter().flatten().copied().collect(),
            Self::Table { rows, .. } => rows.iter().flatten().copied().collect(),
            _ => vec![],
        }
    }
    pub fn validate(&self, unit: Unit) -> Result<(), DomainError> {
        if self.numbers().len() > 256
            || self.numbers().iter().any(|v| {
                unit.normalize(*v).is_none()
                    || (*v < 0.
                        && !matches!(unit, Unit::C | Unit::Fahrenheit | Unit::Dbm | Unit::Db))
            })
        {
            return Err(DomainError(
                "Nonfinite, negative or oversized parameter data",
            ));
        }
        match self {
            Self::Numeric {
                minimum,
                typical,
                maximum,
            } => {
                if minimum.zip(*maximum).is_some_and(|(a, b)| a > b)
                    || minimum.zip(*typical).is_some_and(|(a, b)| a > b)
                    || typical.zip(*maximum).is_some_and(|(a, b)| a > b)
                {
                    return Err(DomainError("Invalid min/typ/max ordering"));
                }
            }
            Self::Range { minimum, maximum } if minimum > maximum => {
                return Err(DomainError("Invalid range"));
            }
            Self::Enum { value } | Self::Text { value } => {
                crate::comparison::check_text(value, 2000)?
            }
            Self::List { values } => {
                if values.len() > 64 {
                    return Err(DomainError("Parameter list too large"));
                }
                for v in values {
                    crate::comparison::check_text(v, 160)?;
                }
            }
            Self::Dimension { values } if values.is_empty() || values.len() > 3 => {
                return Err(DomainError("Dimensions require one to three axes"));
            }
            Self::Curve { points }
                if points.len() < 2 || points.windows(2).any(|p| p[0][0] >= p[1][0]) =>
            {
                return Err(DomainError("Curve x values must increase"));
            }
            Self::Table { columns, rows }
                if columns.is_empty()
                    || columns.len() > 8
                    || rows.is_empty()
                    || rows.iter().any(|r| r.len() != columns.len()) =>
            {
                return Err(DomainError("Invalid parameter table"));
            }
            _ => {}
        }
        if matches!(
            self,
            Self::Boolean { .. } | Self::Enum { .. } | Self::Text { .. } | Self::List { .. }
        ) && unit != Unit::None
        {
            return Err(DomainError("Text/boolean parameters require none unit"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conditions {
    pub basis: Basis,
    pub operating_mode: Option<String>,
    pub supply_domain: Option<String>,
    pub temperature: Option<[f64; 2]>,
    pub supply_voltage: Option<[f64; 2]>,
    pub sampling: Sampling,
    pub notes: String,
}
impl Default for Conditions {
    fn default() -> Self {
        Self {
            basis: Basis::Other,
            operating_mode: None,
            supply_domain: None,
            temperature: None,
            supply_voltage: None,
            sampling: Sampling::Unspecified,
            notes: String::new(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterInput {
    pub parameter: String,
    pub value: Value,
    pub unit: Unit,
    pub conditions: Conditions,
    pub source_id: String,
    pub chunk_index: usize,
    pub excerpt: String,
    pub locator: crate::research::EvidenceLocator,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub id: String,
    pub component_id: String,
    #[serde(flatten)]
    pub input: ParameterInput,
    pub evidence: EngineeringEvidence,
    pub source_authority: TrustTier,
    pub review_status: Review,
    pub revision: i64,
    pub original: ParameterInput,
    pub extraction_method: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentInput {
    pub manufacturer: String,
    pub manufacturer_part_number: String,
    pub description: String,
    pub category: String,
    pub package: Option<String>,
    pub mounting_type: Option<String>,
    pub product_url: Option<String>,
    pub datasheet_url: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub id: String,
    pub project_id: String,
    #[serde(flatten)]
    pub input: ComponentInput,
    pub normalized_manufacturer: String,
    pub normalized_mpn: String,
    pub identity_status: Identity,
    pub lifecycle: Lifecycle,
    pub source_ids: Vec<String>,
    pub identity_evidence_ids: Vec<String>,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub id: String,
    pub component_id: String,
    pub functional_block_id: String,
    pub status: Review,
    pub rationale: String,
    pub revision: i64,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    pub id: String,
    pub parameter: String,
    pub operation: Operation,
    pub required: Value,
    pub unit: Unit,
    pub conditions: Conditions,
    pub mandatory: bool,
    pub requirement_ids: Vec<String>,
    pub origin: String,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchPlan {
    pub id: String,
    pub functional_block_id: String,
    pub functional_baseline_id: String,
    pub power_baseline_id: String,
    pub fingerprint: String,
    pub constraints: Vec<Constraint>,
    pub queries: Vec<String>,
    pub unknown_constraints: Vec<String>,
    pub preferred_manufacturers: Vec<String>,
    pub excluded_manufacturers: Vec<String>,
    pub maximum_candidates: usize,
    pub revision: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Compatibility {
    pub id: String,
    pub component_id: String,
    pub functional_block_id: String,
    pub constraint_id: String,
    pub requirement_ids: Vec<String>,
    pub parameter: String,
    pub required: Value,
    pub component_value: Option<Value>,
    pub unit: Unit,
    pub status: Status,
    pub mandatory: bool,
    pub explanation: String,
    pub evidence_ids: Vec<String>,
    pub missing_information: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evaluation {
    pub id: String,
    pub component_id: String,
    pub functional_block_id: String,
    pub fingerprint: String,
    pub status: String,
    pub suitability: Suitability,
    pub results: Vec<Compatibility>,
    pub warnings: Vec<String>,
    pub evaluated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weight {
    pub parameter: String,
    pub weight: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ranked {
    pub component_id: String,
    pub suitability: Suitability,
    pub score: Option<f64>,
    pub completeness_percent: f64,
    pub rank: Option<usize>,
    pub evaluation_id: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendationInput {
    pub functional_block_id: String,
    pub recommended_component_ids: Vec<String>,
    pub rationale: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub risks: Vec<String>,
    pub missing_information: Vec<String>,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub origin: String,
    pub fingerprint: String,
    pub status: String,
    #[serde(flatten)]
    pub input: RecommendationInput,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchSession {
    pub id: String,
    pub functional_block_id: String,
    pub plan_id: String,
    pub status: String,
    pub search_provider: String,
    pub search_queries: Vec<String>,
    pub sources_discovered: usize,
    pub candidates_found: usize,
    pub candidates_verified: usize,
    pub ai_calls: usize,
    pub errors: Vec<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateBaseline {
    pub id: String,
    pub fingerprint: String,
    pub status: String,
    pub functional_baseline_id: String,
    pub power_baseline_id: String,
    pub candidates: Vec<Candidate>,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(default)]
    pub sources: Vec<EngineeringSource>,
    #[serde(default)]
    pub identity_evidence: Vec<EngineeringEvidence>,
    pub evaluations: Vec<Evaluation>,
    pub rankings: Vec<Ranked>,
    pub unresolved_issues: Vec<String>,
    pub rationale: String,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributorOffer {
    pub component_id: String,
    pub distributor: String,
    pub distributor_part_number: String,
    pub stock_quantity: Option<u64>,
    pub price: Option<f64>,
    pub currency: Option<String>,
    pub minimum_order_quantity: Option<u64>,
    pub price_break_quantity: Option<u64>,
    pub observed_at: String,
    pub source_url: String,
    pub status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerUpdateProposal {
    pub id: String,
    pub component_id: String,
    pub functional_block_id: String,
    pub parameter_id: String,
    pub power_baseline_id: String,
    pub evidence_id: String,
    pub status: String,
    pub rationale: String,
}

pub fn normalized_manufacturer(s: &str) -> String {
    let value = normalize(s).to_lowercase();
    let mut words = value.split_whitespace().collect::<Vec<_>>();
    while words.last().is_some_and(|w| {
        [
            "inc",
            "inc.",
            "ltd",
            "ltd.",
            "llc",
            "corp",
            "corp.",
            "corporation",
            "limited",
            "asa",
            "ag",
        ]
        .contains(w)
    }) {
        words.pop();
    }
    words.join(" ")
}
pub fn normalized_mpn(s: &str) -> Result<String, DomainError> {
    let s = s.trim();
    if s.len() < 2
        || s.len() > 100
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.+/#".contains(&b))
    {
        return Err(DomainError("Invalid exact manufacturer part number"));
    }
    Ok(s.to_ascii_uppercase())
}
impl ComponentInput {
    pub fn validate(&self) -> Result<(), DomainError> {
        crate::comparison::check_text(&self.manufacturer, 160)?;
        normalized_mpn(&self.manufacturer_part_number)?;
        crate::comparison::check_text(&self.category, 80)?;
        if self.description.len() > 8000 {
            return Err(DomainError("Description exceeds bounds"));
        }
        for v in [&self.package, &self.mounting_type].into_iter().flatten() {
            crate::comparison::check_text(v, 160)?;
        }
        Ok(())
    }
}
/// Exact-token matching preserves suffixes: a base family does not prove an orderable variant.
pub fn contains_mpn(text: &str, mpn: &str) -> bool {
    if mpn.trim().len() < 2 {
        return false;
    }
    let hay = text.to_ascii_uppercase();
    let needle = mpn.trim().to_ascii_uppercase();
    hay.match_indices(&needle).any(|(i, _)| {
        let part = |b: u8| b.is_ascii_alphanumeric() || b"-_./+#".contains(&b);
        (i == 0 || !part(hay.as_bytes()[i - 1]))
            && (i + needle.len() == hay.len() || !part(hay.as_bytes()[i + needle.len()]))
    })
}
pub fn identity(
    component: &ComponentInput,
    source: &EngineeringSource,
    chunks: &[DocumentChunk],
) -> Identity {
    if source.content_hash.is_none() || chunks.is_empty() {
        return Identity::IdentityUnconfirmed;
    }
    let exact = chunks
        .iter()
        .any(|c| contains_mpn(&c.text, &component.manufacturer_part_number));
    if !exact {
        return Identity::IdentityUnconfirmed;
    }
    if source.trust_tier == TrustTier::Tier1Manufacturer {
        if source.manufacturer.as_deref().is_some_and(|m| {
            normalized_manufacturer(m) == normalized_manufacturer(&component.manufacturer)
        }) {
            Identity::IdentityConfirmed
        } else {
            Identity::ConflictingIdentity
        }
    } else if source.trust_tier == TrustTier::Tier2AuthorizedDistributor
        && chunks.iter().any(|c| {
            contains_mpn(&c.text, &component.manufacturer_part_number)
                && normalize(&c.text)
                    .to_lowercase()
                    .contains(&normalized_manufacturer(&component.manufacturer))
        })
    {
        Identity::IdentityConfirmed
    } else {
        Identity::IdentityUnconfirmed
    }
}
/// All numeric and textual claims must occur in the selected excerpt, not merely elsewhere in a PDF.
pub fn grounded(input: &ParameterInput, chunks: &[DocumentChunk]) -> Result<(), DomainError> {
    crate::comparison::check_text(&input.parameter, 120)?;
    crate::comparison::check_text(&input.excerpt, 4000)?;
    crate::comparison::check_text(&input.rationale, 2000)?;
    input.value.validate(input.unit)?;
    if input.conditions.notes.len() > 2000
        || input
            .conditions
            .operating_mode
            .as_ref()
            .is_some_and(|s| s.len() > 160)
        || input
            .conditions
            .supply_domain
            .as_ref()
            .is_some_and(|s| s.len() > 160)
    {
        return Err(DomainError("Parameter condition exceeds bounds"));
    }
    for v in [
        &input.conditions.temperature,
        &input.conditions.supply_voltage,
    ]
    .into_iter()
    .flatten()
    {
        if v.iter().any(|v| !v.is_finite()) || v[0] > v[1] {
            return Err(DomainError("Invalid condition range"));
        }
    }
    let chunk = chunks
        .iter()
        .find(|c| c.index == input.chunk_index)
        .ok_or(DomainError("Unknown document chunk"))?;
    if chunk.locator != input.locator
        || !normalize(&chunk.text).contains(&normalize(&input.excerpt))
    {
        return Err(DomainError(
            "Excerpt or locator does not match the parsed document",
        ));
    }
    let text = normalize(&input.excerpt).to_lowercase();
    for n in input.value.numbers() {
        if !number_in(&text, n) {
            return Err(DomainError(
                "Numeric value is absent from its quoted context",
            ));
        }
    }
    let quote = normalize(&input.excerpt);
    let unit_matches = crate::research::unit_occurs(&quote, input.unit.symbol())
        || (input.unit == Unit::C && crate::research::unit_occurs(&quote, "°C"))
        || (input.unit == Unit::Bit
            && ["bit", "bits", "Bit", "Bits", "BIT"]
                .iter()
                .any(|u| crate::research::unit_occurs(&quote, u)))
        || (input.unit == Unit::Count
            && match input.parameter.as_str() {
                "ADC_CHANNELS" => ["channel", "channels"]
                    .iter()
                    .any(|u| term_occurs(&quote.to_lowercase(), u)),
                "PIN_COUNT" => ["pin", "pins"]
                    .iter()
                    .any(|u| term_occurs(&quote.to_lowercase(), u)),
                _ => false,
            });
    if !input.value.numbers().is_empty() && input.unit != Unit::None && !unit_matches {
        return Err(DomainError("Declared unit is absent from its quotation"));
    }
    let words = match &input.value {
        Value::Enum { value } | Value::Text { value } => vec![value],
        Value::List { values } => values.iter().collect(),
        _ => vec![],
    };
    for w in words {
        if !term_occurs(&text, &normalize(w).to_lowercase()) {
            return Err(DomainError(
                "Parameter text is absent from its quotation or only matches a substring",
            ));
        }
    }
    if let Value::Boolean { value } = &input.value {
        let matched = if *value {
            term_occurs(&text, "true")
                || term_occurs(&text, "yes")
                || (term_occurs(&text, "supported") && !text.contains("not supported"))
        } else {
            term_occurs(&text, "false")
                || term_occurs(&text, "no")
                || text.contains("not supported")
        };
        if !matched {
            return Err(DomainError(
                "Boolean claim is not explicit in the selected quotation",
            ));
        }
    }
    for c in [
        &input.conditions.operating_mode,
        &input.conditions.supply_domain,
    ]
    .into_iter()
    .flatten()
    {
        if !text.contains(&normalize(c).to_lowercase()) {
            return Err(DomainError("Operating condition is absent from quotation"));
        }
    }
    for range in [
        input.conditions.temperature,
        input.conditions.supply_voltage,
    ]
    .into_iter()
    .flatten()
    {
        for n in range {
            if !number_in(&text, n) {
                return Err(DomainError(
                    "Numeric operating condition is absent from quotation",
                ));
            }
        }
    }
    if input.conditions.basis == Basis::RecommendedOperating
        && (!text.contains("operating") || text.contains("absolute maximum"))
    {
        return Err(DomainError(
            "Recommended operating classification is not grounded",
        ));
    }
    if input.conditions.basis == Basis::AbsoluteMaximum && !text.contains("absolute maximum") {
        return Err(DomainError(
            "Absolute maximum classification is not grounded",
        ));
    }
    Ok(())
}
fn term_occurs(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(i, _)| {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        !text[..i].chars().next_back().is_some_and(word)
            && !text[i + term.len()..].chars().next().is_some_and(word)
    })
}
fn number_in(text: &str, n: f64) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i].is_ascii_digit()
            || ((bytes[i] == b'-' || bytes[i] == b'+')
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            if bytes.get(i).is_some_and(|c| *c == b'e' || *c == b'E') {
                let mut j = i + 1;
                if bytes.get(j).is_some_and(|c| *c == b'-' || *c == b'+') {
                    j += 1;
                }
                let exp = j;
                while bytes.get(j).is_some_and(u8::is_ascii_digit) {
                    j += 1;
                }
                if j > exp {
                    i = j;
                }
            }
            if (start == 0 || !bytes[start - 1].is_ascii_alphanumeric())
                && text[start..i]
                    .parse::<f64>()
                    .is_ok_and(|v| (v - n).abs() <= 1e-10 * n.abs().max(1.))
            {
                return true;
            }
        } else {
            i += 1;
        }
    }
    false
}
pub mod engine;
