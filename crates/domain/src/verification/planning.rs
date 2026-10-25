use super::*;
use crate::requirements::{RequirementCategory as Cat, RequirementType as Type};
pub fn spec(
    req: &EngineeringRequirement,
    key: &str,
    kind: CheckType,
    parameter: &str,
) -> CheckSpec {
    CheckSpec {
        key: key.into(),
        requirement_ids: vec![req.id.clone()],
        check_type: kind,
        parameter: parameter.into(),
        operation: c::Operation::Unresolved,
        expected: c::Value::Unknown,
        unit: c::Unit::None,
        conditions: c::Conditions::default(),
        peer_conditions: c::Conditions::default(),
        selection_ids: vec![],
        peer_selection_id: None,
        implementation_id: None,
        quantity_mode: QuantityMode::EachComponent,
        mandatory: true,
        critical: true,
        rationale: "Approved requirement; unknown mapping/acceptance remains explicit".into(),
    }
}
pub fn generate(req: &EngineeringRequirement) -> PlanInput {
    let title = format!("{} {}", req.content.title, req.content.description).to_lowercase();
    let physical = title.contains("ip67")
        || title.contains("ingress")
        || title.contains("vibration")
        || title.contains("shock")
        || req.content.category == Cat::Functional;
    let regulatory = req.content.category == Cat::Regulatory
        || title.contains("certif")
        || title.contains("carrier acceptance")
        || title.contains("compliance");
    let runtime = title.contains("runtime") || title.contains("battery life");
    let interface = req.content.category == Cat::Interface;
    let power = matches!(req.content.category, Cat::Power | Cat::Battery) && !physical;
    let board = matches!(req.content.category, Cat::Mechanical)
        && (title.contains("pcb") || title.contains("board") || title.contains("enclosure"));
    let scope = if regulatory {
        Scope::RegulatoryLevel
    } else if physical {
        Scope::PhysicalHardwareLevel
    } else if power || runtime {
        Scope::PowerArchitectureLevel
    } else if interface {
        Scope::InterfaceLevel
    } else if board {
        Scope::SystemArchitectureLevel
    } else if title.contains("channel") || title.contains("sampling") {
        Scope::FunctionalBlockLevel
    } else {
        Scope::ComponentLevel
    };
    let method = if regulatory {
        Method::Certification
    } else if physical {
        Method::Test
    } else if board {
        Method::Inspection
    } else {
        Method::Analysis
    };
    let (kind, key) = if physical || regulatory || board {
        (CheckType::PhysicalEvidence, "RECORDED_OBSERVATION")
    } else if runtime {
        (CheckType::BatteryRuntime, "BATTERY_RUNTIME")
    } else if title.contains("peak power") || (power && title.contains("power")) {
        (
            CheckType::PowerBudget,
            if title.contains("peak") {
                "PEAK_POWER"
            } else {
                "AVERAGE_POWER"
            },
        )
    } else if title.contains("resolution") {
        (CheckType::NumericMinimum, "ADC_RESOLUTION")
    } else if unit(req.content.unit.as_deref()).is_some_and(|u| u.dimension() == "sampling") {
        (CheckType::SamplingRate, "ADC_SAMPLE_RATE")
    } else if title.contains("channel") {
        (CheckType::ChannelCount, "ADC_CHANNELS")
    } else if title.contains("sampl") {
        (CheckType::SamplingRate, "ADC_SAMPLE_RATE")
    } else if title.contains("temperature") && !title.contains("storage") {
        (CheckType::OperatingTemperature, "OPERATING_TEMPERATURE")
    } else if title.contains("storage temperature") {
        (CheckType::NumericRange, "STORAGE_TEMPERATURE")
    } else if title.contains("supply") || title.contains("voltage") {
        (CheckType::VoltageCompatibility, "SUPPLY_VOLTAGE")
    } else if title.contains("current") {
        (
            CheckType::CurrentCapability,
            if title.contains("peak") {
                "CURRENT_PEAK"
            } else {
                "CURRENT_MAXIMUM"
            },
        )
    } else if interface {
        (CheckType::InterfaceProtocol, "INTERFACES")
    } else if title.contains("flash") {
        (CheckType::MemoryCapacity, "FLASH")
    } else if title.contains("ram") {
        (CheckType::MemoryCapacity, "RAM")
    } else if title.contains("memory") || title.contains("capacity") {
        (CheckType::MemoryCapacity, "MEMORY_CAPACITY")
    } else if title.contains("sustained") && title.contains("write") {
        (CheckType::NumericMinimum, "STORAGE_SUSTAINED_WRITE_RATE")
    } else if title.contains("write") && title.contains("throughput") {
        (CheckType::NumericMinimum, "STORAGE_WRITE_RATE")
    } else if title.contains("read") && title.contains("throughput") {
        (CheckType::NumericMinimum, "STORAGE_READ_RATE")
    } else if title.contains("update rate") {
        (CheckType::NumericMinimum, "GNSS_UPDATE_RATE")
    } else if title.contains("ttff") {
        (CheckType::NumericMaximum, "GNSS_TTFF")
    } else if title.contains("tracking sensitivity") {
        (CheckType::NumericMaximum, "GNSS_TRACKING_SENSITIVITY")
    } else if title.contains("acquisition sensitivity") {
        (CheckType::NumericMaximum, "GNSS_ACQUISITION_SENSITIVITY")
    } else if req.content.category == Cat::Cellular && title.contains("category") {
        (CheckType::BooleanCapability, "CELLULAR_CATEGORY")
    } else if title.contains("constellation") {
        (CheckType::BooleanCapability, "GNSS_CONSTELLATIONS")
    } else if title.contains("frequency") || title.contains("band") {
        (CheckType::RfFrequency, "RF_BANDS")
    } else if title.contains("dimension") || req.content.requirement_type == Type::Dimension {
        (CheckType::PackageDimension, "PACKAGE_DIMENSIONS")
    } else if req.content.requirement_type == Type::Boolean {
        (CheckType::BooleanCapability, "CAPABILITY_MAPPING_REQUIRED")
    } else {
        (CheckType::Other, "EXPLICIT_MAPPING_REQUIRED")
    };
    let mut primary = spec(req, "PRIMARY", kind, key);
    primary.expected = target(req);
    primary.unit = unit(req.content.unit.as_deref()).unwrap_or(c::Unit::None);
    primary.operation = if matches!(primary.expected, c::Value::Range { .. }) {
        c::Operation::ContainsRange
    } else if matches!(primary.expected, c::Value::Dimension { .. }) {
        c::Operation::DimensionsFit
    } else if matches!(primary.expected, c::Value::Enum { .. }) && key == "INTERFACES" {
        c::Operation::Includes
    } else if matches!(
        primary.expected,
        c::Value::Boolean { .. } | c::Value::Enum { .. }
    ) {
        c::Operation::Equals
    } else if matches!(primary.expected, c::Value::List { .. }) {
        c::Operation::Includes
    } else if req.content.maximum.is_some()
        || title.contains("maximum")
        || title.contains("at most")
        || title.contains("ttff")
        || title.contains("<=")
        || title.contains("≤")
        || title.contains("no more than")
        || kind == CheckType::NumericMaximum
    {
        c::Operation::AtMost
    } else if !matches!(primary.expected, c::Value::Unknown) {
        c::Operation::AtLeast
    } else {
        c::Operation::Unresolved
    };
    if let (Some(minimum), None) = (req.content.minimum, req.content.maximum) {
        primary.expected = c::engine::guaranteed_number(minimum);
        primary.operation = c::Operation::AtLeast;
    }
    if let (None, Some(maximum)) = (req.content.minimum, req.content.maximum) {
        primary.expected = c::engine::guaranteed_number(maximum);
        primary.operation = c::Operation::AtMost;
    }
    if matches!(kind, CheckType::ChannelCount) {
        primary.quantity_mode = QuantityMode::SumCapacity;
    }
    if matches!(kind, CheckType::SamplingRate) {
        primary.conditions.sampling =
            if title.contains("per channel") || title.contains("per-channel") {
                c::Sampling::PerChannel
            } else if title.contains("aggregate") {
                c::Sampling::Aggregate
            } else {
                c::Sampling::Unspecified
            };
    }
    primary.rationale = format!(
        "Approved {} content revision {}; target and units preserved. Scoped assessment only",
        req.id, req.content_revision
    );
    let mut checks = vec![primary];
    if kind == CheckType::SamplingRate
        || (kind == CheckType::ChannelCount
            && (title.contains("sampl") || title.contains("simultaneous")))
    {
        for (key, kind, param) in [
            (
                "ADC_RESOLUTION",
                CheckType::NumericMinimum,
                "ADC_RESOLUTION",
            ),
            ("ADC_SAMPLING", CheckType::SamplingRate, "ADC_SAMPLE_RATE"),
            (
                "ADC_SIMULTANEOUS",
                CheckType::BooleanCapability,
                "ADC_SIMULTANEOUS",
            ),
            (
                "ADC_THROUGHPUT",
                CheckType::AdcThroughput,
                "INTERFACE_DATA_RATE",
            ),
            ("ADC_CLOCK", CheckType::Other, "ADC_CLOCKING_FEASIBILITY"),
        ] {
            if checks.iter().any(|c| c.parameter == param) {
                continue;
            }
            let mut item = spec(req, key, kind, param);
            if param == "ADC_SAMPLE_RATE"
                && let Some((rate, u, sampling)) = rate_from_text(&title)
            {
                item.expected = c::engine::guaranteed_number(rate);
                item.unit = u;
                item.operation = c::Operation::AtLeast;
                item.conditions.sampling = sampling;
                item.rationale="Sampling target parsed unambiguously from approved requirement text; original requirement preserved".into();
            }
            if param == "ADC_CLOCKING_FEASIBILITY" {
                item.expected = c::Value::Boolean { value: true };
                item.operation = c::Operation::Equals;
                item.rationale = "Recorded clocking and synchronization analysis of this actual approved implementation, not a component capability claim".into();
            }
            if param == "ADC_SIMULTANEOUS" && title.contains("simultaneous") {
                item.expected = c::Value::Boolean { value: true };
                item.operation = c::Operation::Equals;
            }
            checks.push(item);
        }
    }
    if interface {
        for (key, kind, param) in [
            (
                "INTERFACE_DIRECTION",
                CheckType::Other,
                "INTERFACE_DIRECTION_AND_ROLES",
            ),
            ("INTERFACE_LEVELS", CheckType::LogicLevel, "LOGIC_LEVELS"),
            (
                "INTERFACE_RATE",
                CheckType::InterfaceSpeed,
                "INTERFACE_DATA_RATE",
            ),
            (
                "INTERFACE_PINS",
                CheckType::Other,
                "INTERFACE_PIN_AVAILABILITY",
            ),
        ] {
            let mut item = spec(req, key, kind, param);
            if kind == CheckType::Other {
                item.expected = c::Value::Boolean { value: true };
                item.operation = c::Operation::Equals;
                item.rationale = "Recorded engineering analysis of actual endpoint roles and allocated pins, scoped to this approved implementation revision; manufacturer protocol support alone is insufficient".into();
            }
            checks.push(item);
        }
    }
    if power && !runtime {
        checks.push(spec(
            req,
            "POWER_CAPACITY",
            CheckType::PowerBudget,
            "POWER_CAPACITY",
        ));
        if title.contains("peak") {
            checks.push(spec(
                req,
                "PULSE_RESPONSE",
                CheckType::Other,
                "SOURCE_TRANSIENT_RESPONSE",
            ));
        }
    }
    let classification = if regulatory {
        Classification::RegulatoryRequirement
    } else if physical {
        Classification::EnvironmentalRequirement
    } else if power || runtime {
        Classification::PowerRequirement
    } else if interface {
        Classification::InterfaceRequirement
    } else if board {
        Classification::MechanicalRequirement
    } else if matches!(req.content.requirement_type, Type::Range) {
        Classification::RangeConstraint
    } else if matches!(req.content.requirement_type, Type::Boolean) {
        Classification::BooleanCapability
    } else if matches!(kind, CheckType::SamplingRate | CheckType::ChannelCount) {
        Classification::PerformanceRequirement
    } else {
        Classification::NumericConstraint
    };
    PlanInput{requirement_id:req.id.clone(),method,scope,classification,acceptance_criteria:format!("{} — {}. Approved target {:?} {}; all mandatory checks must pass within {:?} scope",req.content.title,req.content.description,target(req),req.content.unit.as_deref().unwrap_or("unit UNKNOWN"),scope),required_inputs:vec!["Current approved baseline revisions and explicit implementation/evidence mappings".into()],required_evidence:vec![EvidenceRequirement{evidence_type:if physical{"Physical test record"}else if regulatory{"Product certification record"}else if board{"Board/enclosure inspection record"}else{"Reviewed exact-variant manufacturer parameters and/or reproducible approved power calculation"}.into(),required_scope:scope,required_conditions:c::Conditions::default(),rationale:"Datasheet capability is not physical product verification".into()}],planned_checks:checks,status:PlanStatus::Draft,rationale:"Rule-generated proposal for engineer review; unresolved criteria remain NOT VERIFIED".into()}
}
fn rate_from_text(text: &str) -> Option<(f64, c::Unit, c::Sampling)> {
    let words = text
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '/'))
        .collect::<Vec<_>>();
    let mut found = vec![];
    for pair in words.windows(2) {
        if let Ok(v) = pair[0].parse::<f64>() {
            let unit = match pair[1] {
                "ksps" | "ks/s" => Some(c::Unit::Ksps),
                "sps" | "s/s" => Some(c::Unit::Sps),
                "msps" | "ms/s" => Some(c::Unit::Msps),
                _ => None,
            };
            if let Some(unit) = unit
                && v.is_finite()
                && v > 0.
                && !found.contains(&(v, unit))
            {
                found.push((v, unit));
            }
        }
    }
    if found.len() != 1 {
        return None;
    }
    let (v, u) = found[0];
    Some((
        v,
        u,
        if text.contains("per channel") || text.contains("per-channel") {
            c::Sampling::PerChannel
        } else if text.contains("aggregate") {
            c::Sampling::Aggregate
        } else {
            c::Sampling::Unspecified
        },
    ))
}
pub fn validate_plan(
    req: &EngineeringRequirement,
    input: &PlanInput,
) -> std::result::Result<(), DomainError> {
    text(&input.acceptance_criteria, 6000)?;
    text(&input.rationale, 4000)?;
    if input.requirement_id != req.id
        || input.planned_checks.is_empty()
        || input.planned_checks.len() > 32
        || input.required_inputs.len() > 32
        || input.required_evidence.len() > 32
    {
        return Err(DomainError("Invalid requirement/verification plan bounds"));
    }
    let generated = generate(req);
    let mut keys = std::collections::HashSet::new();
    for check in &input.planned_checks {
        text(&check.key, 120)?;
        text(&check.parameter, 160)?;
        text(&check.rationale, 4000)?;
        check.expected.validate(check.unit)?;
        if !keys.insert(&check.key)
            || !check.requirement_ids.contains(&req.id)
            || check.selection_ids.len() > 64
            || check.requirement_ids.len() > 32
            || check
                .requirement_ids
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                != check.requirement_ids.len()
        {
            return Err(DomainError(
                "Duplicate check keys or invalid requirement/selection links",
            ));
        }
        if let Some(base) = generated.planned_checks.iter().find(|b| b.key == check.key)
            && (!check.mandatory
                || !check.critical
                || ((!matches!(base.expected, c::Value::Unknown)
                    || check.key == "PRIMARY"
                    || check.requirement_ids.len() < 2)
                    && (check.expected != base.expected
                        || check.unit != base.unit
                        || check.operation != base.operation))
                || check.check_type != base.check_type
                || (!base.parameter.ends_with("MAPPING_REQUIRED")
                    && check.parameter != base.parameter)
                || (check.quantity_mode == QuantityMode::PhysicalQuantity
                    && check.parameter != "PHYSICAL_COMPONENT_QUANTITY"))
        {
            return Err(DomainError(
                "Cannot weaken generated mandatory acceptance criteria or change approved requirement targets/units",
            ));
        }
    }
    if generated
        .planned_checks
        .iter()
        .any(|c| !keys.contains(&c.key))
    {
        return Err(DomainError(
            "Missing mandatory generated verification check",
        ));
    }
    for note in &input.required_inputs {
        text(note, 2000)?;
    }
    Ok(())
}
