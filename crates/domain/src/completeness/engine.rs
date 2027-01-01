use super::*;
use crate::{functional as f, selection as s, verification as v};
use std::collections::BTreeSet;
pub struct Context<'a> {
    pub functional: &'a f::Baseline,
    pub component: &'a s::Baseline,
    pub requirements: &'a [crate::requirements::EngineeringRequirement],
    pub verification: &'a [v::Result],
    pub dependencies: &'a [Dependency],
    pub power: &'a crate::power::Baseline,
}
fn unique(v: impl Iterator<Item = String>) -> Vec<String> {
    v.collect::<BTreeSet<_>>().into_iter().collect()
}
fn category<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .unwrap()
        .as_str()
        .unwrap_or("OTHER")
        .to_string()
}
fn selected(c: &Context<'_>, id: &str) -> bool {
    c.component
        .selections
        .iter()
        .any(|s| s.id == id && !s.deleted && s.input.status == s::SelectionStatus::Selected)
}
fn function(id: String, name: String, cat: String, origin: &str) -> RequiredFunction {
    RequiredFunction {
        id,
        name,
        category: cat,
        obligation_type: "ARCHITECTURE_REQUIRED".into(),
        origin: origin.into(),
        requirement_ids: vec![],
        block_ids: vec![],
        dependency_ids: vec![],
        selection_ids: vec![],
        interface_ids: vec![],
        power_rail_ids: vec![],
        evidence_ids: vec![],
        applicability: Applicability::Applicable,
        implementation_status: ImplementationStatus::NotVerified,
        implementation_type: ImplementationType::Unknown,
        protection_functions: vec![],
        reason: "Implementation requires supporting evidence".into(),
    }
}
/// Inventory is built from approved records, never a universal component shopping list.
pub fn inventory(c: &Context<'_>) -> Vec<RequiredFunction> {
    let mut out = vec![];
    for b in &c.functional.blocks {
        if b.status != f::Review::Approved {
            continue;
        }
        let mut x = function(
            format!("FUNC:{}", b.id),
            b.input.name.clone(),
            category(&b.input.category),
            "M5_APPROVED_BLOCK",
        );
        x.requirement_ids = b.input.requirement_ids.clone();
        x.block_ids = vec![b.id.clone()];
        x.evidence_ids = b.input.evidence_ids.clone();
        x.obligation_type = match b.input.necessity {
            f::Necessity::Required => "ARCHITECTURE_REQUIRED",
            f::Necessity::ConditionallyRequired => "CONDITIONALLY_REQUIRED",
            f::Necessity::Optional => "OPTIONAL",
        }
        .into();
        if b.input.necessity == f::Necessity::ConditionallyRequired {
            x.applicability = Applicability::Unknown;
        }
        let allocations: Vec<_> = c
            .component
            .allocations
            .iter()
            .filter(|a| {
                !a.deleted && a.input.block_id == b.id && selected(c, &a.input.selection_id)
            })
            .collect();
        x.selection_ids = unique(allocations.iter().map(|a| a.input.selection_id.clone()));
        x.evidence_ids.extend(
            allocations
                .iter()
                .flat_map(|a| a.input.evidence_ids.clone()),
        );
        let implemented = allocations.iter().any(|a| {
            a.input.status == s::AllocationStatus::Implemented && !a.input.evidence_ids.is_empty()
        });
        x.implementation_status = if implemented {
            ImplementationStatus::Implemented
        } else if allocations
            .iter()
            .any(|a| a.input.status == s::AllocationStatus::PartiallyImplemented)
        {
            ImplementationStatus::PartiallyImplemented
        } else {
            ImplementationStatus::NotVerified
        };
        x.implementation_type = if allocations
            .iter()
            .any(|a| a.input.allocation_type == s::AllocationType::IntegratedFunction)
        {
            ImplementationType::IntegratedFunction
        } else if x.selection_ids.len() > 1 {
            ImplementationType::MultipleComponents
        } else if !x.selection_ids.is_empty() {
            ImplementationType::DedicatedComponent
        } else {
            ImplementationType::Unknown
        };
        x.reason=if implemented{"Approved evidenced M8 functional allocation; electrical/system compliance remains in M9"}else if allocations.is_empty(){"No approved component allocation establishes this function; absence in the model does not prove absence on hardware"}else{"Allocation is partial or lacks implementation evidence"}.into();
        out.push(x);
    }
    for r in c.requirements {
        if out.iter().any(|x| x.requirement_ids.contains(&r.id)) {
            continue;
        }
        let mut x = function(
            format!("FUNC:{}", r.id),
            r.content.title.clone(),
            "REQUIREMENT".into(),
            "M2_APPROVED_REQUIREMENT",
        );
        x.requirement_ids = vec![r.id.clone()];
        x.obligation_type = "MANDATORY_REQUIREMENT".into();
        x.reason="Requirement has no mapped functional implementation; investigate whether hardware is applicable".into();
        out.push(x);
    }
    for dep in &c.component.dependencies {
        if dep.deleted || !selected(c, &dep.input.selection_id) {
            continue;
        }
        let mut x = function(
            format!("FUNC:{}", dep.id),
            dep.input.description.clone(),
            category(&dep.input.dependency_type),
            "M8_INTEGRATION_DEPENDENCY",
        );
        x.dependency_ids = vec![dep.id.clone()];
        x.selection_ids = vec![dep.input.selection_id.clone()];
        x.block_ids = dep.input.related_block_id.clone().into_iter().collect();
        x.evidence_ids = dep.input.evidence_ids.clone();
        x.implementation_status = match dep.input.status {
            s::IntegrationStatus::Satisfied if !x.evidence_ids.is_empty() => {
                ImplementationStatus::Implemented
            }
            s::IntegrationStatus::PartiallySatisfied => ImplementationStatus::PartiallyImplemented,
            s::IntegrationStatus::Missing => ImplementationStatus::NotImplemented,
            s::IntegrationStatus::NotApplicable => ImplementationStatus::NotApplicable,
            _ => ImplementationStatus::NotVerified,
        };
        x.implementation_type = if dep.input.integrated {
            ImplementationType::IntegratedFunction
        } else {
            ImplementationType::ArchitecturalFunction
        };
        x.reason = dep.input.rationale.clone();
        out.push(x);
    }
    for dep in &c.functional.dependencies {
        if dep.status != f::Review::Approved {
            continue;
        }
        let mut x = function(
            format!("FUNC:{}", dep.id),
            dep.input.reason.clone(),
            category(&dep.input.dependency_type),
            "M5_FUNCTIONAL_DEPENDENCY",
        );
        x.block_ids = vec![
            dep.input.source_block_id.clone(),
            dep.input.target_block_id.clone(),
        ];
        x.dependency_ids = vec![dep.id.clone()];
        x.evidence_ids = dep.input.evidence_ids.clone();
        x.obligation_type = match dep.input.necessity {
            f::Necessity::Required => "ARCHITECTURE_REQUIRED",
            f::Necessity::Optional => "OPTIONAL",
            _ => "CONDITIONALLY_REQUIRED",
        }
        .into();
        if dep.input.necessity == f::Necessity::ConditionallyRequired {
            x.applicability = Applicability::Unknown;
        }
        x.reason="Supporting dependency needs implementation review independently of its endpoint components".into();
        out.push(x);
    }
    // Protocol names establish investigation topics, never mandatory external ICs.
    for interface in c
        .functional
        .interfaces
        .iter()
        .filter(|i| i.status == f::Review::Approved)
    {
        let topics: &[&str] = match interface.input.interface_type {
            f::InterfaceType::Can | f::InterfaceType::CanFd => {
                &["CAN physical layer, integrated/external transceiver and applicable termination"]
            }
            f::InterfaceType::Ethernet => {
                &["Ethernet PHY, integrated functions and applicable magnetics"]
            }
            f::InterfaceType::Usb => {
                &["USB PHY, physical connection, VBUS and applicable USB-C CC roles"]
            }
            f::InterfaceType::I2c => {
                &["I2C topology, applicable pull-ups and voltage compatibility"]
            }
            f::InterfaceType::Lvds | f::InterfaceType::Pcie => {
                &["High-speed signaling, clocking and applicable termination"]
            }
            f::InterfaceType::Rf => {
                &["RF path, integrated/external antenna and applicable matching/filtering"]
            }
            f::InterfaceType::Swd | f::InterfaceType::Jtag => {
                &["Programming/debug physical access: pads, connector or integrated connection"]
            }
            f::InterfaceType::Clock => {
                &["Clock source and distribution; internal versus external applicability"]
            }
            f::InterfaceType::Reset => {
                &["Reset implementation; integrated versus external applicability"]
            }
            f::InterfaceType::Analog | f::InterfaceType::Adc => {
                &["Analog reference, driver, filtering and input protection applicability"]
            }
            _ => &["Interface physical implementation and supporting circuit applicability"],
        };
        for (n, name) in topics.iter().enumerate() {
            let mut x = function(
                format!("FUNC:{}:{n}", interface.id),
                name.to_string(),
                if interface.input.interface_type == f::InterfaceType::Rf {
                    "RF"
                } else {
                    "INTERFACE"
                }
                .into(),
                "M5_INTERFACE_INVESTIGATION",
            );
            x.interface_ids = vec![interface.id.clone()];
            x.block_ids = vec![
                interface.input.source_block_id.clone(),
                interface.input.target_block_id.clone(),
            ];
            x.evidence_ids = interface.input.evidence_ids.clone();
            x.applicability = Applicability::Unknown;
            x.obligation_type = "CONDITIONALLY_REQUIRED".into();
            x.reason="Review exact device and topology; this is not evidence that an external component is missing".into();
            out.push(x);
        }
    }
    let battery_records = c
        .power
        .records
        .iter()
        .filter(|r| r.status == crate::power::Review::Approved)
        .filter_map(|r| {
            if let crate::power::Entity::Battery(b) = &r.entity {
                Some((r, b))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let battery_requirements = c
        .requirements
        .iter()
        .filter(|r| r.review_status == crate::requirements::ReviewStatus::Approved)
        .filter(|r| {
            format!(
                "{} {} {:?}",
                r.content.title, r.content.description, r.content.target
            )
            .to_lowercase()
            .contains("batter")
                || r.content.category == crate::requirements::RequirementCategory::Battery
        })
        .collect::<Vec<_>>();
    let text = battery_requirements
        .iter()
        .map(|r| {
            format!(
                "{} {} {:?}",
                r.content.title, r.content.description, r.content.target
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let primary = if battery_records.is_empty() {
        [
            "non-rechargeable",
            "non rechargeable",
            "primary lithium",
            "primary cell",
        ]
        .iter()
        .any(|t| text.contains(t))
    } else {
        battery_records
            .iter()
            .all(|(_, b)| b.chemistry == crate::power::Chemistry::PrimaryLithium)
    };
    let lithium = if battery_records.is_empty() {
        !primary
            && [
                "li-ion",
                "li ion",
                "li-po",
                "lipo",
                "lifepo4",
                "rechargeable lithium",
            ]
            .iter()
            .any(|t| text.contains(t))
    } else {
        battery_records.iter().any(|(_, b)| {
            matches!(
                b.chemistry,
                crate::power::Chemistry::LiIon
                    | crate::power::Chemistry::LiPo
                    | crate::power::Chemistry::LiFePo4
            )
        })
    };
    if !battery_records.is_empty() || !battery_requirements.is_empty() {
        let (id, name, checks) = if lithium {
            (
                "FUNC:BATTERY_PROTECTION",
                "Rechargeable lithium protection: overcharge, overdischarge, overcurrent and short circuit",
                vec![
                    "OVERCHARGE",
                    "OVERDISCHARGE",
                    "OVERCURRENT",
                    "SHORT_CIRCUIT",
                ],
            )
        } else if primary {
            (
                "FUNC:PRIMARY_BATTERY_SAFETY",
                "Primary battery safety: current limits, short circuit and prevention of unintended charging",
                vec![
                    "PRIMARY_CURRENT_LIMIT",
                    "PRIMARY_SHORT_CIRCUIT",
                    "PREVENT_CHARGING",
                ],
            )
        } else {
            (
                "FUNC:BATTERY_CHEMISTRY",
                "Battery chemistry, rechargeable status and applicable protection require evidence",
                vec![
                    "CHEMISTRY_AND_RECHARGEABILITY",
                    "CHEMISTRY_SPECIFIC_PROTECTION",
                ],
            )
        };
        let mut x = function(
            id.into(),
            name.into(),
            "PROTECTION".into(),
            "BATTERY_PROTECTION_INVESTIGATION",
        );
        x.requirement_ids = battery_requirements.iter().map(|r| r.id.clone()).collect();
        x.dependency_ids = battery_records.iter().map(|(r, _)| r.id.clone()).collect();
        x.protection_functions = checks.into_iter().map(String::from).collect();
        x.applicability = Applicability::Unknown;
        x.obligation_type = "CONDITIONALLY_REQUIRED".into();
        x.reason="Confirm each applicable protection with evidence from a protected pack, integrated circuit or dedicated implementation. A charger alone is not proof of cell protection; no separate IC is presumed necessary".into();
        out.push(x);
    }
    for selection in c
        .component
        .selections
        .iter()
        .filter(|s| s.input.status == s::SelectionStatus::Selected && !s.deleted)
    {
        let blocks = unique(
            c.component
                .allocations
                .iter()
                .filter(|a| !a.deleted && a.input.selection_id == selection.id)
                .map(|a| a.input.block_id.clone()),
        );
        let loads: Vec<_> = c
            .power
            .records
            .iter()
            .filter(|r| r.status == crate::power::Review::Approved)
            .filter_map(|r| {
                if let crate::power::Entity::Load(l) = &r.entity {
                    blocks.contains(&l.functional_block_id).then_some((r, l))
                } else {
                    None
                }
            })
            .collect();
        let mut x = function(
            format!("FUNC:POWER:{}", selection.id),
            "Supply implementation and peak-current support".into(),
            "POWER".into(),
            "M6_POWER_IMPLEMENTATION",
        );
        x.selection_ids = vec![selection.id.clone()];
        x.block_ids = blocks;
        x.power_rail_ids = unique(loads.iter().map(|(_, l)| l.rail_id.clone()));
        x.evidence_ids = unique(loads.iter().flat_map(|(_, l)| l.evidence_ids.clone()));
        x.dependency_ids = loads.iter().map(|(r, _)| r.id.clone()).collect();
        x.reason=if loads.is_empty(){"No approved M6 load maps this selection's block to a supply rail; confirm integrated regulation and supply domains"}else{"Approved M6 loads/rails exist. Review M8 power impact and M9 voltage, peak-current and sequencing evidence; the presence of a rail is not a verified supply implementation"}.into();
        out.push(x);
    }
    for d in c.dependencies {
        let i = &d.input;
        let mut x = function(
            format!("FUNC:{}", d.id),
            i.name.clone(),
            i.category.clone(),
            "MANUFACTURER_EVIDENCE",
        );
        x.obligation_type = match i.classification {
            Classification::MandatoryExternal => "MANUFACTURER_REQUIRED",
            Classification::ConditionallyMandatory | Classification::Unknown => {
                "CONDITIONALLY_REQUIRED"
            }
            _ => "OPTIONAL",
        }
        .into();
        x.applicability = if d.evidence_valid && i.classification != Classification::Unknown {
            i.applicability
        } else {
            Applicability::Unknown
        };
        x.implementation_status = if d.evidence_valid {
            i.implementation_status
        } else {
            ImplementationStatus::NotVerified
        };
        x.implementation_type = i.implementation_type;
        x.dependency_ids = vec![d.id.clone()];
        x.selection_ids = unique(
            std::iter::once(i.selection_id.clone()).chain(i.implementation_selection_ids.clone()),
        );
        x.requirement_ids = i.requirement_ids.clone();
        x.block_ids = i.block_ids.clone();
        x.interface_ids = i.interface_ids.clone();
        x.power_rail_ids = i.power_rail_ids.clone();
        x.evidence_ids = i.evidence_ids.clone();
        x.reason = format!(
            "{} Condition: {}. Exact current evidence: {}",
            i.rationale, i.condition, d.evidence_valid
        );
        if let Some(target) = &i.target_function_id
            && let Some(original) = out.iter_mut().find(|f| f.id == *target)
            && d.evidence_valid
        {
            original.implementation_status = x.implementation_status;
            original.implementation_type = x.implementation_type;
            original.applicability = x.applicability;
            original.evidence_ids.extend(x.evidence_ids.clone());
            original.dependency_ids.push(d.id.clone());
            original.reason = x.reason.clone();
        } else {
            out.push(x);
        }
    }
    for item in &mut out {
        let conflicts: Vec<_> = c
            .dependencies
            .iter()
            .filter(|d| {
                d.evidence_valid && d.input.target_function_id.as_deref() == Some(item.id.as_str())
            })
            .collect();
        if conflicts.iter().any(|a| {
            conflicts.iter().any(|b| {
                a.input.implementation_status != b.input.implementation_status
                    || a.input.applicability != b.input.applicability
            })
        }) {
            item.implementation_status = ImplementationStatus::NotVerified;
            item.applicability = Applicability::Unknown;
            item.reason="Conflicting reviewed dependency assessments; reconcile all cited evidence before deciding".into();
            item.evidence_ids
                .extend(conflicts.iter().flat_map(|d| d.input.evidence_ids.clone()));
        }
    }
    out
}
fn finding(x: &RequiredFunction) -> Finding {
    let determination =
        if x.applicability == Applicability::NotApplicable || x.obligation_type == "OPTIONAL" {
            Determination::NotApplicable
        } else if x.applicability == Applicability::Applicable
            && x.implementation_status == ImplementationStatus::NotImplemented
            && !x.evidence_ids.is_empty()
        {
            Determination::ConfirmedMissing
        } else if x.implementation_status == ImplementationStatus::PartiallyImplemented {
            Determination::LikelyMissing
        } else {
            Determination::NotVerified
        };
    let finding_type = if x.obligation_type == "OPTIONAL" {
        "POTENTIAL_DESIGN_IMPROVEMENT"
    } else if determination == Determination::LikelyMissing {
        "INCOMPLETE_IMPLEMENTATION"
    } else if determination != Determination::ConfirmedMissing {
        "UNVERIFIED_DEPENDENCY"
    } else {
        match x.category.as_str() {
            "POWER" | "POWER_SUPPLY" | "BATTERY" | "CHARGING" => "MISSING_POWER_FUNCTION",
            "CLOCK" | "CLOCKS" => "MISSING_CLOCK_FUNCTION",
            "RESET" | "RESETS" => "MISSING_RESET_FUNCTION",
            "PROGRAMMING" => "MISSING_PROGRAMMING_ACCESS",
            "DEBUG" => "MISSING_DEBUG_ACCESS",
            "RF" | "RF_INTERFACE" | "ANTENNA" => "MISSING_RF_FUNCTION",
            "PROTECTION" | "PROTECTS" => "MISSING_PROTECTION_FUNCTION",
            "INTERFACE" | "HOST_COMMUNICATION" | "TERMINATION" | "LEVEL_SHIFTING"
            | "SIM_INTERFACE" => "MISSING_INTERFACE_IMPLEMENTATION",
            _ if x.origin == "MANUFACTURER_EVIDENCE" || x.origin == "M8_INTEGRATION_DEPENDENCY" => {
                "MISSING_SUPPORTING_HARDWARE"
            }
            _ => "MISSING_FUNCTION",
        }
    };
    Finding {
        id:String::new(), key:x.id.clone(), function_id:x.id.clone(),
        finding_type:finding_type.into(), category:x.category.clone(), title:x.name.clone(),description:x.reason.clone(),
        severity:if x.obligation_type=="OPTIONAL"{"INFO"}else if determination==Determination::ConfirmedMissing{"HIGH"}else{"MEDIUM"}.into(),
        confidence:if determination==Determination::ConfirmedMissing{"HIGH"}else{"LOW"}.into(),
        determination,
        origin:if x.origin=="MANUFACTURER_EVIDENCE"{"MANUFACTURER_EVIDENCE"}else{"RULE_DETECTED"}.into(),
        rule_id:format!("HC:{}:v1",x.origin),applicability:x.applicability,
        requirement_ids:x.requirement_ids.clone(), block_ids:x.block_ids.clone(), selection_ids:x.selection_ids.clone(),
        interface_ids:x.interface_ids.clone(), power_rail_ids:x.power_rail_ids.clone(),verification_ids:vec![], evidence_ids:x.evidence_ids.clone(),
        input_records:x.dependency_ids.iter().chain(x.block_ids.iter()).chain(x.interface_ids.iter()).cloned().collect(),
        investigation:"Confirm applicability and existing integrated/external implementation using exact current manufacturer documentation, approved allocations and verification evidence".into(),
        review_status:ReviewStatus::PendingReview,resolution_status:ResolutionStatus::Open,state:"CURRENT".into(),
    }
}
pub fn analyze(c: &Context<'_>) -> Analysis {
    analyze_incremental(c, None)
}
/// Reuse only when the caller has established identical frozen engineering provenance.
/// Human review and risk acceptance are deliberately never reused as rule conclusions.
pub fn analyze_incremental(c: &Context<'_>, previous: Option<&Analysis>) -> Analysis {
    let functions = inventory(c);
    let mut findings = vec![];
    for x in &functions {
        if matches!(
            x.implementation_status,
            ImplementationStatus::Implemented | ImplementationStatus::NotApplicable
        ) || x.applicability == Applicability::NotApplicable
        {
            continue;
        }
        if let Some(old) =
            previous.and_then(|a| a.findings.iter().find(|old| old.function_id == x.id))
        {
            let mut cached = old.clone();
            cached.review_status = ReviewStatus::PendingReview;
            cached.resolution_status = ResolutionStatus::Open;
            cached.state = "CURRENT".into();
            findings.push(cached);
        } else {
            findings.push(finding(x));
        }
    }
    for r in c
        .verification
        .iter()
        .filter(|r| r.outcome != v::Outcome::Pass)
    {
        let mut x = function(
            format!("VERIFICATION:{}", r.requirement_id),
            format!("Verification investigation: {}", r.requirement_id),
            "VERIFICATION".into(),
            "M9_VERIFICATION",
        );
        x.requirement_ids = vec![r.requirement_id.clone()];
        x.evidence_ids = r.evidence_ids.clone();
        let cause = if r.method == v::Method::Certification {
            "REGULATORY_EVIDENCE_MISSING"
        } else if matches!(r.method, v::Method::Test | v::Method::Demonstration) {
            "PHYSICAL_TEST_EVIDENCE_REVIEW"
        } else if r.checks.iter().any(|check| {
            check.status == v::Outcome::Fail
                && ["POWER", "CURRENT", "RUNTIME", "BATTERY"]
                    .iter()
                    .any(|key| check.spec.parameter.contains(key))
        }) {
            "POWER_ARCHITECTURE_CONFLICT"
        } else if r.scope == v::Scope::InterfaceLevel {
            "UNVERIFIED_OR_INCOMPATIBLE_INTERFACE"
        } else if r.outcome == v::Outcome::Fail {
            "INCOMPATIBLE_IMPLEMENTATION_REVIEW"
        } else if r
            .checks
            .iter()
            .any(|check| !check.missing_information.is_empty())
        {
            "MISSING_EVIDENCE"
        } else {
            "UNDETERMINED_CAUSE"
        };
        x.reason = format!(
            "{cause}: {:?}: {}. A failed check or missing test/evidence does not establish missing hardware.",
            r.outcome, r.summary
        );
        let mut f = finding(&x);
        f.origin = "VERIFICATION_DERIVED".into();
        f.verification_ids = vec![r.id.clone()];
        f.investigation=if matches!(r.method,v::Method::Test|v::Method::Certification|v::Method::Demonstration){"Perform or obtain the applicable physical test/certification evidence; do not infer a new component"}else{"Review M9 checks/calculations to distinguish incompatible selection, power conflict, missing implementation and missing evidence"}.into();
        findings.push(f);
    }
    // Stable input identity deduplicates repeated rules; unrelated issues never merge by category.
    let mut seen = BTreeSet::new();
    findings.retain(|f| seen.insert(f.key.clone()));
    let mut result = Analysis {
        functions,
        findings,
        groups: vec![],
        metrics: Metrics::default(),
    };
    result.metrics = metrics(&result);
    result
}
pub fn metrics(a: &Analysis) -> Metrics {
    let mandatory: Vec<_> = a
        .functions
        .iter()
        .filter(|f| {
            f.obligation_type != "OPTIONAL"
                && f.applicability != Applicability::NotApplicable
                && f.implementation_status != ImplementationStatus::NotApplicable
        })
        .collect();
    let mut m = Metrics {
        required_functions: mandatory.len(),
        ..Metrics::default()
    };
    for f in mandatory {
        if f.origin == "M5_APPROVED_BLOCK" {
            m.required_functional_blocks += 1;
            if f.implementation_status == ImplementationStatus::Implemented {
                m.implemented_required_blocks += 1;
            } else {
                m.unverified_implementation += 1;
            }
            if f.selection_ids.is_empty()
                && !matches!(
                    f.implementation_status,
                    ImplementationStatus::Implemented | ImplementationStatus::NotApplicable
                )
            {
                m.unallocated_required_blocks += 1;
            }
        }
        if f.evidence_ids.is_empty() && f.implementation_status != ImplementationStatus::Implemented
        {
            m.missing_evidence += 1;
        }
        match f.implementation_status {
            ImplementationStatus::Implemented => m.implemented += 1,
            ImplementationStatus::PartiallyImplemented => m.partially_implemented += 1,
            ImplementationStatus::NotImplemented
                if f.applicability == Applicability::Applicable =>
            {
                m.missing += 1
            }
            _ => m.not_verified += 1,
        }
    }
    for f in &a.findings {
        if matches!(
            f.resolution_status,
            ResolutionStatus::Resolved | ResolutionStatus::NotApplicable
        ) {
            m.resolved += 1;
            continue;
        }
        match f.determination {
            Determination::ConfirmedMissing => m.confirmed_missing += 1,
            Determination::LikelyMissing => m.likely_missing += 1,
            Determination::NotVerified => m.unverified_dependencies += 1,
            _ => {}
        }
        if f.severity == "CRITICAL" {
            m.open_critical += 1;
        }
    }
    let pct = |n, d| {
        if d == 0 {
            None
        } else {
            Some(n as f64 * 100.0 / d as f64)
        }
    };
    m.functional_coverage_percent = pct(m.implemented, m.required_functions);
    m.resolution_rate_percent = pct(m.resolved, a.findings.len());
    m.dependency_review_percent = pct(
        a.findings
            .iter()
            .filter(|f| f.review_status != ReviewStatus::PendingReview)
            .count(),
        a.findings.len(),
    );
    m.status = if m.missing > 0 || m.confirmed_missing > 0 {
        "INCOMPLETE"
    } else if m.not_verified > 0 || m.unverified_dependencies > 0 {
        "INSUFFICIENT_EVIDENCE"
    } else if m.partially_implemented > 0 || m.likely_missing > 0 {
        "REVIEW_REQUIRED"
    } else {
        "COMPLETE_WITH_AVAILABLE_EVIDENCE"
    }
    .into();
    m
}

/// Group only matching documented functions on the same physical rail. Preserve all
/// child IDs in history while presenting one root cause and unioned impact references.
pub fn group_findings(a: &mut Analysis) {
    let mut roots: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut remove = BTreeSet::new();
    for n in 0..a.findings.len() {
        let f = &a.findings[n];
        if f.power_rail_ids.len() != 1
            || f.origin != "MANUFACTURER_EVIDENCE"
            || f.applicability != Applicability::Applicable
        {
            continue;
        }
        let key = format!(
            "{}:{}:{:?}",
            f.power_rail_ids[0],
            f.title.trim().to_ascii_lowercase(),
            f.determination
        );
        if let Some(root) = roots.get(&key).copied() {
            let child = a.findings[n].clone();
            let parent = &mut a.findings[root];
            parent.requirement_ids = unique(
                parent
                    .requirement_ids
                    .iter()
                    .cloned()
                    .chain(child.requirement_ids),
            );
            parent.selection_ids = unique(
                parent
                    .selection_ids
                    .iter()
                    .cloned()
                    .chain(child.selection_ids),
            );
            parent.block_ids = unique(parent.block_ids.iter().cloned().chain(child.block_ids));
            parent.evidence_ids = unique(
                parent
                    .evidence_ids
                    .iter()
                    .cloned()
                    .chain(child.evidence_ids),
            );
            parent.input_records = unique(
                parent
                    .input_records
                    .iter()
                    .cloned()
                    .chain(child.input_records),
            );
            if let Some(g) = a.groups.iter_mut().find(|g| g.root_finding_id == parent.id) {
                g.related_finding_ids.push(child.id);
                g.requirement_ids = parent.requirement_ids.clone();
                g.selection_ids = parent.selection_ids.clone();
            } else {
                a.groups.push(Group {
                    id: String::new(),
                    root_finding_id: parent.id.clone(),
                    related_finding_ids: vec![child.id],
                    requirement_ids: parent.requirement_ids.clone(),
                    selection_ids: parent.selection_ids.clone(),
                });
            }
            remove.insert(n);
        } else {
            roots.insert(key, n);
        }
    }
    let mut index = 0;
    a.findings.retain(|_| {
        let keep = !remove.contains(&index);
        index += 1;
        keep
    });
    a.metrics = metrics(a);
}
/// Preserve closure traceability when a later approved implementation suppresses
/// an earlier gap. Selection alone leaves closure pending verification.
pub fn reconcile_previous(a: &mut Analysis, previous: &Analysis, verification: &[v::Result]) {
    for old in &previous.findings {
        if a.findings.iter().any(|f| f.key == old.key) {
            continue;
        }
        let function = a.functions.iter().find(|f| f.id == old.function_id);
        let implemented = function.is_some_and(|f| {
            matches!(
                f.implementation_status,
                ImplementationStatus::Implemented | ImplementationStatus::NotApplicable
            )
        });
        let verified = !old.requirement_ids.is_empty()
            && old.requirement_ids.iter().all(|id| {
                verification.iter().any(|r| {
                    r.requirement_id == *id
                        && r.outcome == v::Outcome::Pass
                        && r.execution_state == "COMPLETED"
                        && (old.origin == "VERIFICATION_DERIVED"
                            || r.scope != v::Scope::ComponentLevel)
                })
            });
        if !(implemented || old.origin == "VERIFICATION_DERIVED" && verified) {
            continue;
        }
        let not_applicable = function.is_some_and(|f| {
            f.applicability == Applicability::NotApplicable
                || f.implementation_status == ImplementationStatus::NotApplicable
        });
        let mut closed = old.clone();
        closed.review_status = ReviewStatus::PendingReview;
        closed.state = "CURRENT".into();
        closed.resolution_status = if verified || not_applicable {
            ResolutionStatus::Resolved
        } else {
            ResolutionStatus::ImplementedPendingVerification
        };
        closed.determination = if verified || not_applicable {
            Determination::NotApplicable
        } else {
            Determination::NotVerified
        };
        closed.description=if verified||not_applicable{"Previous finding has a current evidenced implementation with linked M9 PASS results, or an evidence-backed not-applicable disposition. Review closure evidence."}else{"Approved implementation now represents the function. Appropriate linked M9 verification remains incomplete; selection alone cannot establish a verified resolution."}.into();
        if let Some(function) = function {
            closed.evidence_ids = unique(
                closed
                    .evidence_ids
                    .into_iter()
                    .chain(function.evidence_ids.clone()),
            );
            closed.input_records.extend(function.dependency_ids.clone());
            closed.selection_ids = function.selection_ids.clone();
        }
        a.findings.push(closed);
    }
    a.metrics = metrics(a);
}
