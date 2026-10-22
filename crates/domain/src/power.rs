//! SI-normalized preliminary estimates, never measurements or hardware verification.
use crate::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
macro_rules! vocab {($n:ident{$($v:ident),+})=>{#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="SCREAMING_SNAKE_CASE")]pub enum $n{$($v),+}};}
vocab!(ValueOrigin {
    ManufacturerEvidence,
    EngineerEntered,
    AiSuggested,
    Calculated,
    Assumed
});
vocab!(Review {
    Draft,
    PendingReview,
    Approved,
    Rejected,
    Superseded
});
vocab!(SourceType {
    Battery,
    Usb,
    DcInput,
    Poe,
    AcDcSupply,
    Solar,
    Supercapacitor,
    Other
});
vocab!(ConversionType {
    Buck,
    Boost,
    BuckBoost,
    Ldo,
    ChargePump,
    IsolatedDcDc,
    Direct,
    Other
});
vocab!(EfficiencyModel {
    ConstantEfficiency,
    LoadDependentEfficiency,
    Unknown
});
vocab!(ModeType {
    Off,
    Shutdown,
    Sleep,
    Idle,
    Active,
    Transmit,
    Receive,
    Startup,
    Charging,
    Custom
});
vocab!(PeakPolicy {
    Unknown,
    Simultaneous,
    ExplicitGroups
});
vocab!(Chemistry {
    LiPo,
    LiIon,
    LiFePo4,
    PrimaryLithium,
    Nimh,
    LeadAcid,
    Other
});
vocab!(Check {
    Pass,
    PassWithAssumptions,
    Warning,
    Fail,
    NotVerified
});
vocab!(IssueStatus {
    Open,
    UnderReview,
    Resolved,
    AcceptedRisk,
    NotApplicable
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
    #[serde(rename = "uW")]
    Uw,
    #[serde(rename = "Wh")]
    Wh,
    #[serde(rename = "mWh")]
    Mwh,
    #[serde(rename = "Ah")]
    Ah,
    #[serde(rename = "mAh")]
    Mah,
    #[serde(rename = "h")]
    H,
    #[serde(rename = "min")]
    Min,
    #[serde(rename = "s")]
    S,
    #[serde(rename = "%")]
    Percent,
    #[serde(rename = "ratio")]
    Ratio,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Voltage,
    Current,
    Power,
    Energy,
    Capacity,
    Time,
    Fraction,
}
impl Unit {
    pub fn dimension(self) -> Dimension {
        match self {
            Self::V | Self::Mv => Dimension::Voltage,
            Self::A | Self::Ma | Self::Ua => Dimension::Current,
            Self::W | Self::Mw | Self::Uw => Dimension::Power,
            Self::Wh | Self::Mwh => Dimension::Energy,
            Self::Ah | Self::Mah => Dimension::Capacity,
            Self::H | Self::Min | Self::S => Dimension::Time,
            Self::Percent | Self::Ratio => Dimension::Fraction,
        }
    }
    pub fn factor(self) -> f64 {
        match self {
            Self::Mv | Self::Ma | Self::Mw | Self::Mwh | Self::Mah => 0.001,
            Self::Ua | Self::Uw => 0.000001,
            Self::Min => 1. / 60.,
            Self::S => 1. / 3600.,
            Self::Percent => 0.01,
            _ => 1.,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quantity {
    pub value: Option<f64>,
    pub unit: Unit,
    pub origin: ValueOrigin,
    pub evidence_ids: Vec<String>,
    pub rationale: String,
}
impl Quantity {
    pub fn unknown(unit: Unit) -> Self {
        Self {
            value: None,
            unit,
            origin: ValueOrigin::EngineerEntered,
            evidence_ids: vec![],
            rationale: "UNKNOWN; evidence or explicit engineer input required".into(),
        }
    }
    pub fn si(&self, d: Dimension) -> Option<f64> {
        (self.unit.dimension() == d)
            .then(|| self.value.map(|v| v * self.unit.factor()))
            .flatten()
            .filter(|v| v.is_finite())
    }
    pub fn validate(&self, d: Dimension) -> Result<(), DomainError> {
        if self.unit.dimension() != d
            || self.value.is_some_and(|v| !v.is_finite() || v < 0.)
            || self.evidence_ids.len() > 32
            || self.origin == ValueOrigin::Calculated
        {
            return Err(DomainError(
                "Invalid unit, nonfinite/negative value or calculated input origin",
            ));
        }
        if self.value.is_some() {
            crate::comparison::check_text(&self.rationale, 2000)?;
            if self.origin == ValueOrigin::ManufacturerEvidence && self.evidence_ids.is_empty() {
                return Err(DomainError("Manufacturer values need stored evidence"));
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voltage {
    pub minimum: Quantity,
    pub nominal: Quantity,
    pub maximum: Quantity,
}
impl Voltage {
    pub fn validate(&self) -> Result<(), DomainError> {
        for v in [&self.minimum, &self.nominal, &self.maximum] {
            v.validate(Dimension::Voltage)?;
            if v.si(Dimension::Voltage) == Some(0.) {
                return Err(DomainError("Voltage must be positive when known"));
            }
        }
        let a = self.minimum.si(Dimension::Voltage);
        let n = self.nominal.si(Dimension::Voltage);
        let b = self.maximum.si(Dimension::Voltage);
        if a.zip(b).is_some_and(|(a, b)| a > b)
            || a.zip(n).is_some_and(|(a, n)| a > n)
            || n.zip(b).is_some_and(|(n, b)| n > b)
        {
            return Err(DomainError("Invalid voltage range"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub name: String,
    pub source_type: SourceType,
    pub voltage: Voltage,
    pub current_limit: Quantity,
    pub peak_limit: Quantity,
    pub pulse_duration: Quantity,
    pub power_limit: Quantity,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rail {
    pub name: String,
    pub voltage: Voltage,
    pub current_limit: Quantity,
    pub peak_limit: Quantity,
    pub tolerance: Quantity,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EfficiencyPoint {
    pub current: Quantity,
    pub efficiency: Quantity,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub name: String,
    pub input_node_id: String,
    pub output_rail_id: String,
    pub conversion_type: ConversionType,
    pub efficiency_model: EfficiencyModel,
    pub efficiency: Quantity,
    pub efficiency_points: Vec<EfficiencyPoint>,
    pub input_voltage: Voltage,
    pub output_current_limit: Quantity,
    pub output_power_limit: Quantity,
    pub peak_limit: Quantity,
    pub pulse_duration: Quantity,
    pub quiescent_current: Quantity,
    pub shutdown_current: Quantity,
    pub dropout: Quantity,
    pub transient_characterized: bool,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Load {
    pub name: String,
    pub functional_block_id: String,
    pub rail_id: String,
    pub voltage: Voltage,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mode {
    pub name: String,
    pub mode_type: ModeType,
    pub description: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub load_id: String,
    pub mode_id: String,
    pub typical: Quantity,
    pub maximum: Quantity,
    pub peak: Quantity,
    pub peak_duration: Quantity,
    pub inrush: Quantity,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub load_id: String,
    pub mode_id: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageCurrent {
    pub stage_id: String,
    pub current: Quantity,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub assignments: Vec<Assignment>,
    pub active_stage_ids: Vec<String>,
    pub active_path_ids: Vec<String>,
    #[serde(default)]
    pub stage_quiescent_overrides: Vec<StageCurrent>,
    pub duty_percent: f64,
    pub peak_policy: PeakPolicy,
    pub peak_groups: Vec<Vec<String>>,
    pub concurrency_reason: String,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePath {
    pub name: String,
    pub source_id: String,
    pub selection_group: String,
    pub priority: u32,
    pub condition: String,
    pub power_path_block_id: Option<String>,
    pub transition_requirement: String,
    pub expected_behavior: String,
    pub hold_up_time: Quantity,
    pub transition_time: Quantity,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    pub name: String,
    pub predecessor_rail_id: String,
    pub successor_rail_id: String,
    pub condition: String,
    pub delay: Quantity,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Battery {
    pub name: String,
    pub source_id: String,
    pub chemistry: Chemistry,
    pub configuration: String,
    pub voltage: Voltage,
    pub rated_capacity: Quantity,
    pub usable_fraction: Quantity,
    pub energy: Quantity,
    pub continuous_limit: Quantity,
    pub peak_limit: Quantity,
    pub pulse_duration: Quantity,
    pub temperature_constraints: String,
    pub runtime_requirement_id: Option<String>,
    pub target_runtime: Quantity,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Charging {
    pub name: String,
    pub input_source_id: String,
    pub battery_id: String,
    pub functional_block_id: String,
    pub charge_voltage: Quantity,
    pub charge_current: Quantity,
    pub termination_requirement: String,
    pub temperature_monitoring: String,
    pub charge_time_target: Quantity,
    pub power_path_requirement: String,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "input",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum Entity {
    Source(Source),
    Rail(Rail),
    Stage(Stage),
    Load(Load),
    Mode(Mode),
    Profile(Profile),
    Scenario(Scenario),
    Path(SourcePath),
    Sequence(Sequence),
    Battery(Battery),
    Charging(Charging),
}
impl Entity {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Source(_) => "SOURCE",
            Self::Rail(_) => "RAIL",
            Self::Stage(_) => "STAGE",
            Self::Load(_) => "LOAD",
            Self::Mode(_) => "MODE",
            Self::Profile(_) => "PROFILE",
            Self::Scenario(_) => "SCENARIO",
            Self::Path(_) => "PATH",
            Self::Sequence(_) => "SEQUENCE",
            Self::Battery(_) => "BATTERY",
            Self::Charging(_) => "CHARGING",
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Self::Source(v) => &v.name,
            Self::Rail(v) => &v.name,
            Self::Stage(v) => &v.name,
            Self::Load(v) => &v.name,
            Self::Mode(v) => &v.name,
            Self::Profile(v) => &v.name,
            Self::Scenario(v) => &v.name,
            Self::Path(v) => &v.name,
            Self::Sequence(v) => &v.name,
            Self::Battery(v) => &v.name,
            Self::Charging(v) => &v.name,
        }
    }
    pub fn references(&self) -> Vec<(&'static str, &str)> {
        match self {
            Self::Stage(v) => vec![("input", &v.input_node_id), ("rail", &v.output_rail_id)],
            Self::Load(v) => vec![("rail", &v.rail_id)],
            Self::Profile(v) => vec![("load", &v.load_id), ("mode", &v.mode_id)],
            Self::Scenario(v) => v
                .assignments
                .iter()
                .flat_map(|a| vec![("load", a.load_id.as_str()), ("mode", a.mode_id.as_str())])
                .chain(v.active_stage_ids.iter().map(|id| ("stage", id.as_str())))
                .chain(
                    v.stage_quiescent_overrides
                        .iter()
                        .map(|q| ("stage", q.stage_id.as_str())),
                )
                .chain(v.active_path_ids.iter().map(|id| ("path", id.as_str())))
                .collect(),
            Self::Path(v) => vec![("source", &v.source_id)],
            Self::Sequence(v) => vec![
                ("rail", &v.predecessor_rail_id),
                ("rail", &v.successor_rail_id),
            ],
            Self::Battery(v) => vec![("source", &v.source_id)],
            Self::Charging(v) => vec![("source", &v.input_source_id), ("battery", &v.battery_id)],
            _ => vec![],
        }
    }
    pub fn validate(&self) -> Result<(), DomainError> {
        crate::comparison::check_text(self.name(), 160)?;
        match self {
            Self::Source(v) => {
                v.voltage.validate()?;
                for q in [&v.current_limit, &v.peak_limit] {
                    q.validate(Dimension::Current)?;
                }
                v.pulse_duration.validate(Dimension::Time)?;
                v.power_limit.validate(Dimension::Power)?;
            }
            Self::Rail(v) => {
                v.voltage.validate()?;
                v.current_limit.validate(Dimension::Current)?;
                v.peak_limit.validate(Dimension::Current)?;
                v.tolerance.validate(Dimension::Fraction)?;
            }
            Self::Stage(v) => {
                v.input_voltage.validate()?;
                for q in [
                    &v.output_current_limit,
                    &v.peak_limit,
                    &v.quiescent_current,
                    &v.shutdown_current,
                ] {
                    q.validate(Dimension::Current)?;
                }
                v.output_power_limit.validate(Dimension::Power)?;
                v.dropout.validate(Dimension::Voltage)?;
                v.pulse_duration.validate(Dimension::Time)?;
                efficiency_valid(&v.efficiency)?;
                if v.efficiency_points.len() > 64 {
                    return Err(DomainError("Efficiency table exceeds 64 points"));
                }
                let mut last = None;
                for p in &v.efficiency_points {
                    p.current.validate(Dimension::Current)?;
                    efficiency_valid(&p.efficiency)?;
                    let current = p
                        .current
                        .si(Dimension::Current)
                        .ok_or(DomainError("Efficiency point current must be known"))?;
                    if last.is_some_and(|l| current <= l)
                        || p.efficiency.si(Dimension::Fraction).is_none()
                    {
                        return Err(DomainError(
                            "Efficiency points must be known and strictly increasing",
                        ));
                    }
                    last = Some(current);
                }
            }
            Self::Load(v) => v.voltage.validate()?,
            Self::Profile(v) => {
                for q in [&v.typical, &v.maximum, &v.peak, &v.inrush] {
                    q.validate(Dimension::Current)?;
                }
                v.peak_duration.validate(Dimension::Time)?;
                if v.typical
                    .si(Dimension::Current)
                    .zip(v.maximum.si(Dimension::Current))
                    .is_some_and(|(a, b)| a > b)
                    || v.maximum
                        .si(Dimension::Current)
                        .zip(v.peak.si(Dimension::Current))
                        .is_some_and(|(a, b)| a > b)
                {
                    return Err(DomainError(
                        "Typical, maximum and peak currents are out of order",
                    ));
                }
            }
            Self::Scenario(v) => {
                if !v.duty_percent.is_finite()
                    || !(0.0..=100.).contains(&v.duty_percent)
                    || v.assignments.len() > 128
                    || v.active_stage_ids.len() > 128
                    || v.active_path_ids.len() > 32
                    || v.peak_groups.len() > 128
                    || v.stage_quiescent_overrides.len() > 128
                    || v.stage_quiescent_overrides
                        .iter()
                        .map(|q| &q.stage_id)
                        .collect::<HashSet<_>>()
                        .len()
                        != v.stage_quiescent_overrides.len()
                {
                    return Err(DomainError("Invalid scenario duty or relationship limits"));
                }
                crate::comparison::check_text(&v.concurrency_reason, 2000)?;
                for q in &v.stage_quiescent_overrides {
                    q.current.validate(Dimension::Current)?;
                }
            }
            Self::Path(v) => {
                crate::comparison::check_text(&v.condition, 2000)?;
                v.hold_up_time.validate(Dimension::Time)?;
                v.transition_time.validate(Dimension::Time)?;
            }
            Self::Sequence(v) => {
                v.delay.validate(Dimension::Time)?;
                crate::comparison::check_text(&v.condition, 2000)?;
            }
            Self::Battery(v) => {
                v.voltage.validate()?;
                let d = v.rated_capacity.unit.dimension();
                if !matches!(d, Dimension::Capacity | Dimension::Energy) {
                    return Err(DomainError("Battery capacity must be Ah, mAh, Wh or mWh"));
                }
                v.rated_capacity.validate(d)?;
                if v.rated_capacity.value == Some(0.) {
                    return Err(DomainError("Battery capacity must be positive"));
                }
                v.usable_fraction.validate(Dimension::Fraction)?;
                if v.usable_fraction
                    .si(Dimension::Fraction)
                    .is_some_and(|x| x <= 0. || x > 1.)
                {
                    return Err(DomainError("Usable capacity fraction must be in (0,1]"));
                }
                v.energy.validate(Dimension::Energy)?;
                if v.energy.value == Some(0.) {
                    return Err(DomainError("Battery energy must be positive when known"));
                }
                for q in [&v.continuous_limit, &v.peak_limit] {
                    q.validate(Dimension::Current)?;
                }
                v.pulse_duration.validate(Dimension::Time)?;
                v.target_runtime.validate(Dimension::Time)?;
            }
            Self::Charging(v) => {
                v.charge_voltage.validate(Dimension::Voltage)?;
                v.charge_current.validate(Dimension::Current)?;
                v.charge_time_target.validate(Dimension::Time)?;
            }
            Self::Mode(_) => {}
        }
        Ok(())
    }
}
fn efficiency_valid(q: &Quantity) -> Result<(), DomainError> {
    q.validate(Dimension::Fraction)?;
    if q.si(Dimension::Fraction).is_some_and(|v| v <= 0. || v > 1.) {
        return Err(DomainError("Efficiency must be in (0,1] or (0,100]%"));
    }
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub architecture_id: String,
    pub entity: Entity,
    pub origin: ValueOrigin,
    pub status: Review,
    pub revision: i64,
    pub original: Entity,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Architecture {
    pub id: String,
    pub project_id: String,
    pub selected_architecture_id: String,
    pub functional_baseline_id: String,
    pub name: String,
    pub description: String,
    pub status: String,
    pub revision: i64,
    pub warning_margin_percent: f64,
    pub created_at: String,
    pub updated_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub category: String,
    pub severity: String,
    pub description: String,
    pub related_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub origin: String,
    pub status: IssueStatus,
    pub rationale: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub id: String,
    pub scenario_id: Option<String>,
    pub entity_id: String,
    pub calculation_type: String,
    pub formula: String,
    pub inputs: BTreeMap<String, Option<f64>>,
    pub result: Option<f64>,
    pub unit: String,
    pub status: Check,
    pub assumptions: Vec<String>,
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Demand {
    pub typical: Option<f64>,
    pub maximum: Option<f64>,
    pub peak: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeBudget {
    pub id: String,
    pub power: Demand,
    pub current: Demand,
    pub loss: Demand,
    pub margin_w: Option<f64>,
    pub power_margin_percent: Option<f64>,
    pub power_margin_status: Check,
    pub margin_a: Option<f64>,
    pub margin_percent: Option<f64>,
    pub margin_status: Check,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioBudget {
    pub id: String,
    pub name: String,
    pub duty_percent: f64,
    pub sources: Vec<NodeBudget>,
    pub rails: Vec<NodeBudget>,
    pub stages: Vec<NodeBudget>,
    pub total_source_power: Demand,
    pub total_conversion_loss: Demand,
    pub completeness_percent: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runtime {
    pub battery_id: String,
    pub energy_wh: Option<f64>,
    pub usable_energy_wh: Option<f64>,
    pub average_source_power_w: Option<f64>,
    pub runtime_h: Option<f64>,
    pub target_h: Option<f64>,
    pub margin_h: Option<f64>,
    pub required_energy_wh: Option<f64>,
    pub required_capacity_ah: Option<f64>,
    pub status: Check,
    pub peak_discharge_a: Option<f64>,
    pub discharge_status: Check,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Calculation {
    pub id: String,
    pub architecture_id: String,
    pub fingerprint: String,
    pub status: String,
    pub calculated_at: String,
    pub scenarios: Vec<ScenarioBudget>,
    pub average_power_w: Option<f64>,
    pub peak_power_w: Option<f64>,
    pub runtimes: Vec<Runtime>,
    pub traces: Vec<Trace>,
    pub issues: Vec<Issue>,
    pub feasibility: String,
    pub inputs: Vec<Record>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub architecture_id: String,
    pub selected_architecture_id: String,
    pub functional_baseline_id: String,
    pub fingerprint: String,
    pub status: String,
    pub rationale: String,
    pub acknowledged: bool,
    pub actor: String,
    pub approved_at: String,
    pub records: Vec<Record>,
    pub calculation: Calculation,
}
pub fn power(voltage: f64, current: f64) -> Option<f64> {
    (voltage.is_finite() && current.is_finite() && voltage > 0. && current >= 0.)
        .then_some(voltage * current)
        .filter(|v| v.is_finite())
}
pub fn current(power: f64, voltage: f64) -> Option<f64> {
    (power.is_finite() && voltage.is_finite() && power >= 0. && voltage > 0.)
        .then_some(power / voltage)
        .filter(|v| v.is_finite())
}
pub fn margin(
    available: Option<f64>,
    required: Option<f64>,
    warning: f64,
) -> (Option<f64>, Option<f64>, Check) {
    match available.zip(required) {
        Some((0., r)) if r.is_finite() && r > 0. => (Some(-r), None, Check::Fail),
        Some((a, r)) if a.is_finite() && r.is_finite() && a > 0. && r >= 0. => {
            let m = a - r;
            let pct = m / a * 100.;
            (
                Some(m),
                pct.is_finite().then_some(pct),
                if m < 0. {
                    Check::Fail
                } else if pct < warning {
                    Check::Warning
                } else {
                    Check::PassWithAssumptions
                },
            )
        }
        _ => (None, None, Check::NotVerified),
    }
}
pub fn voltage_check(rail: &Voltage, load: &Voltage) -> Check {
    match (
        rail.minimum.si(Dimension::Voltage),
        rail.maximum.si(Dimension::Voltage),
        load.minimum.si(Dimension::Voltage),
        load.maximum.si(Dimension::Voltage),
    ) {
        (Some(a), Some(b), Some(c), Some(d)) => {
            if a >= c && b <= d {
                Check::PassWithAssumptions
            } else {
                Check::Fail
            }
        }
        _ => Check::NotVerified,
    }
}
pub fn efficiency(stage: &Stage, current: f64) -> Option<f64> {
    match stage.efficiency_model {
        EfficiencyModel::Unknown => None,
        EfficiencyModel::ConstantEfficiency => stage.efficiency.si(Dimension::Fraction),
        EfficiencyModel::LoadDependentEfficiency => {
            let points = stage
                .efficiency_points
                .iter()
                .map(|p| {
                    Some((
                        p.current.si(Dimension::Current)?,
                        p.efficiency.si(Dimension::Fraction)?,
                    ))
                })
                .collect::<Option<Vec<_>>>()?;
            for &(x, y) in &points {
                if (x - current).abs() < 1e-12 {
                    return Some(y);
                }
            }
            points.windows(2).find_map(|p| {
                let ((x0, y0), (x1, y1)) = (p[0], p[1]);
                (current > x0 && current < x1)
                    .then_some(y0 + (y1 - y0) * (current - x0) / (x1 - x0))
            })
        }
    }
}
pub fn stage_input(
    stage: &Stage,
    pout: Option<f64>,
    vin: Option<f64>,
    vout: Option<f64>,
) -> Option<f64> {
    let p = pout?;
    let vi = vin.filter(|v| v.is_finite() && *v > 0.)?;
    let vo = vout?;
    let io = current(p, vo)?;
    let iq = stage.quiescent_current.si(Dimension::Current)?;
    if (stage.conversion_type == ConversionType::Buck && vi < vo)
        || (stage.conversion_type == ConversionType::Boost && vi > vo)
    {
        return None;
    }
    let value = match stage.conversion_type {
        ConversionType::Ldo => {
            let drop = stage.dropout.si(Dimension::Voltage)?;
            if vi < vo + drop {
                return None;
            }
            vi * (io + iq)
        }
        ConversionType::Direct => {
            if (vi - vo).abs() > 1e-6 {
                return None;
            }
            p + vi * iq
        }
        _ => {
            let eta = efficiency(stage, io)?;
            if eta <= 0. || eta > 1. {
                return None;
            }
            p / eta + vi * iq
        }
    };
    (value.is_finite() && value >= p).then_some(value)
}
pub fn duty_valid(scenarios: &[&Scenario]) -> bool {
    !scenarios.is_empty()
        && scenarios
            .iter()
            .all(|s| s.duty_percent.is_finite() && (0.0..=100.).contains(&s.duty_percent))
        && (scenarios.iter().map(|s| s.duty_percent).sum::<f64>() - 100.).abs() <= 1e-6
}
pub fn sum(values: impl IntoIterator<Item = Option<f64>>) -> Option<f64> {
    values.into_iter().try_fold(0., |a, b| {
        let n = a + b?;
        n.is_finite().then_some(n)
    })
}
pub fn acyclic(edges: &[(String, String)]) -> bool {
    fn visit<'a>(
        node: &'a str,
        edges: &'a [(String, String)],
        path: &mut HashSet<&'a str>,
        done: &mut HashSet<&'a str>,
    ) -> bool {
        if done.contains(node) {
            return true;
        }
        if !path.insert(node) {
            return false;
        }
        for (_, next) in edges.iter().filter(|(from, _)| from == node) {
            if !visit(next, edges, path, done) {
                return false;
            }
        }
        path.remove(node);
        done.insert(node);
        true
    }
    let mut done = HashSet::new();
    edges
        .iter()
        .all(|(id, _)| visit(id, edges, &mut HashSet::new(), &mut done))
}
pub mod engine;
