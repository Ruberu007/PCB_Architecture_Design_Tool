//! Deterministic scoped verification, reusing M7 comparisons and M6 calculated snapshots.
use super::*;
use crate::{
    components::{self as cmp, engine as compatibility},
    functional, power, selection,
};
use std::collections::HashSet;
pub const VERSION: &str = "verification-v1";
pub struct Context<'a> {
    pub component: &'a selection::Baseline,
    pub functional: &'a functional::Baseline,
    pub power: &'a power::Baseline,
    pub calculation: &'a power::Calculation,
    pub parameters: &'a [cmp::Parameter],
    pub links: &'a [Link],
    pub manual: &'a [ManualEvidence],
    pub assumptions: &'a [Assumption],
    pub power_evidence: &'a [InputValue],
    pub power_evidence_complete: bool,
}
pub struct Assessment {
    pub result: Result,
    pub calculations: Vec<Calculation>,
    pub issues: Vec<Issue>,
}
pub fn aggregate(checks: &[Check]) -> Outcome {
    if checks
        .iter()
        .any(|c| c.spec.mandatory && c.status == Outcome::Fail)
    {
        Outcome::Fail
    } else if checks.is_empty()
        || checks
            .iter()
            .any(|c| c.spec.mandatory && c.spec.critical && c.status == Outcome::NotVerified)
    {
        Outcome::NotVerified
    } else if checks.iter().any(|c| c.status != Outcome::Pass) {
        Outcome::Warning
    } else {
        Outcome::Pass
    }
}
fn constraint(spec: &CheckSpec) -> cmp::Constraint {
    cmp::Constraint {
        id: spec.key.clone(),
        parameter: spec.parameter.clone(),
        operation: spec.operation,
        required: spec.expected.clone(),
        unit: spec.unit,
        conditions: spec.conditions.clone(),
        mandatory: spec.mandatory,
        requirement_ids: spec.requirement_ids.clone(),
        origin: "APPROVED_VERIFICATION_PLAN".into(),
        rationale: spec.rationale.clone(),
    }
}
fn unknown(spec: &CheckSpec, plan: &Plan, why: &str) -> Check {
    Check{id:format!("TEMP:{}",spec.key),plan_id:plan.id.clone(),spec:spec.clone(),status:Outcome::NotVerified,actual_value:cmp::Value::Unknown,actual_unit:None,explanation:why.into(),evidence_ids:vec![],input_references:vec![],calculation_ids:vec![],missing_information:vec![why.into()],limitations:vec!["Assessment is limited to the stated verification scope; no physical or certification claim from analytical data".into()],calculated_at:String::new()}
}
fn map_status(v: cmp::Status) -> Outcome {
    match v {
        cmp::Status::Pass => Outcome::Pass,
        cmp::Status::Fail => Outcome::Fail,
        cmp::Status::Warning => Outcome::Warning,
        cmp::Status::NotVerified => Outcome::NotVerified,
    }
}
pub fn mapped_selections<'a>(
    req: &str,
    spec: &CheckSpec,
    ctx: &'a Context<'_>,
) -> Vec<&'a selection::Selection> {
    let linked = ctx
        .links
        .iter()
        .filter(|l| l.input.requirement_id == req)
        .collect::<Vec<_>>();
    ctx.component
        .selections
        .iter()
        .filter(|s| {
            selection::engine::active(s)
                && if !spec.selection_ids.is_empty() {
                    spec.selection_ids.contains(&s.id)
                } else {
                    linked.iter().any(|l| match l.input.implementation_type {
                        ImplementationType::ComponentSelection => l.input.implementation_id == s.id,
                        ImplementationType::FunctionalBlock => {
                            ctx.component.allocations.iter().any(|a| {
                                !a.deleted
                                    && a.input.selection_id == s.id
                                    && a.input.block_id == l.input.implementation_id
                            })
                        }
                        _ => false,
                    })
                }
        })
        .collect()
}
fn input(p: &cmp::Parameter) -> InputValue {
    InputValue {
        reference: p.id.clone(),
        label: p.input.parameter.clone(),
        value: p.input.value.clone(),
        unit: p.input.unit,
        conditions: p.input.conditions.clone(),
        source_hash: Some(p.evidence.source_hash.clone()),
        document_revision: None,
    }
}
fn numeric(value: &cmp::Value, unit: cmp::Unit, maximum: bool) -> Option<f64> {
    match value {
        cmp::Value::Numeric {
            minimum,
            maximum: max,
            ..
        } => unit.normalize(if maximum { (*max)? } else { (*minimum)? }),
        cmp::Value::Range {
            minimum,
            maximum: max,
        } => unit.normalize(if maximum { *max } else { *minimum }),
        _ => None,
    }
}
fn denormalize(v: f64, u: cmp::Unit) -> Option<f64> {
    let value = match u {
        cmp::Unit::Kelvin => v + 273.15,
        cmp::Unit::Fahrenheit => v * 9. / 5. + 32.,
        _ => v / u.factor(),
    };
    value.is_finite().then_some(value)
}
fn scalar(v: f64) -> cmp::Value {
    compatibility::guaranteed_number(v)
}
fn bound(
    ctx: &Context<'_>,
    selection: &selection::Selection,
    spec: &CheckSpec,
    key: &str,
    maximum: bool,
) -> Option<(f64, Vec<InputValue>, Vec<String>)> {
    let part = ctx.component.components.iter().find(|p| {
        p.id == selection.input.component_id
            && p.identity_status == cmp::Identity::IdentityConfirmed
    })?;
    let mut check = constraint(spec);
    check.parameter = key.into();
    let parameters = ctx
        .parameters
        .iter()
        .filter(|p| p.component_id == part.id)
        .cloned()
        .collect::<Vec<_>>();
    let applicable = compatibility::applicable_parameters(&check, &parameters);
    if applicable.is_empty() {
        return None;
    }
    let mut values = vec![];
    for p in &applicable {
        if p.input.value.validate(p.input.unit).is_err()
            || p.input.unit.dimension() != spec.unit.dimension()
        {
            return None;
        }
        if ["ADC_CHANNELS", "ADC_OUTPUT_WORD_BITS"].contains(&key)
            && p.input.value.numbers().iter().any(|v| v.fract() != 0.)
        {
            return None;
        }
        values.push(numeric(&p.input.value, p.input.unit, maximum)?);
    }
    if values.iter().any(|v| (*v - values[0]).abs() > 1e-12) {
        return None;
    }
    Some((
        values[0],
        applicable.iter().map(|p| input(p)).collect(),
        applicable.iter().map(|p| p.evidence.id.clone()).collect(),
    ))
}
fn calculation(
    check: &mut Check,
    formula: &str,
    inputs: Vec<InputValue>,
    actual: cmp::Value,
    unit: cmp::Unit,
    assumptions: Vec<String>,
) -> Calculation {
    let id = format!("TEMP:CALC:{}", check.spec.key);
    check.calculation_ids.push(id.clone());
    check
        .input_references
        .extend(inputs.iter().map(|v| v.reference.clone()));
    Calculation {
        id,
        check_id: check.id.clone(),
        formula: formula.into(),
        inputs,
        result: actual,
        unit,
        calculation_version: VERSION.into(),
        assumptions,
        calculated_at: String::new(),
    }
}
fn compare(check: &mut Check, actual: cmp::Value, u: cmp::Unit) {
    check.status = match compatibility::compare_value(&constraint(&check.spec), &actual, u) {
        Some(true) => Outcome::Pass,
        Some(false) => Outcome::Fail,
        None => Outcome::NotVerified,
    };
    check.actual_value = actual;
    check.actual_unit = Some(u);
    check.explanation = match check.status {
        Outcome::Pass => "Shared Rust comparison passes the stated scoped acceptance criterion",
        Outcome::Fail => "Shared Rust comparison fails the stated acceptance criterion",
        _ => {
            "Missing supported value, guaranteed bound, unit compatibility or measurable criterion"
        }
    }
    .into();
    check.missing_information = if check.status == Outcome::NotVerified {
        vec![check.explanation.clone()]
    } else {
        vec![]
    };
}
fn evidence_check(
    plan: &Plan,
    spec: &CheckSpec,
    req: &EngineeringRequirement,
    ctx: &Context<'_>,
) -> (Check, Vec<Calculation>) {
    let mut check = unknown(
        spec,
        plan,
        "No reviewed performed test/inspection/certification record matches this requirement, scope, method, subject revision and conditions",
    );
    let subject = format!("{}@{}", ctx.component.id, ctx.component.version);
    let evidence = ctx
        .manual
        .iter()
        .filter(|e| {
            e.review_status == ReviewStatus::Reviewed
                && e.evidence.review_status == crate::research::EvidenceReview::Approved
                && e.input.requirement_ids.contains(&req.id)
                && e.input.parameter == spec.parameter
                && e.input.method == plan.input.method
                && e.input.scope == plan.input.scope
                && e.input.subject_baseline == subject
                && e.input.performed
                && e.input.conditions == spec.conditions
        })
        .collect::<Vec<_>>();
    if evidence.is_empty() {
        return (check, vec![]);
    }
    let mut outcomes = vec![];
    let mut inputs = vec![];
    for e in &evidence {
        let result = compatibility::compare_value(&constraint(spec), &e.input.value, e.input.unit);
        outcomes.push(result);
        check.evidence_ids.push(e.evidence.id.clone());
        inputs.push(InputValue {
            reference: e.id.clone(),
            label: e.input.description.clone(),
            value: e.input.value.clone(),
            unit: e.input.unit,
            conditions: e.input.conditions.clone(),
            source_hash: Some(e.evidence.source_hash.clone()),
            document_revision: Some(format!("manual revision {}", e.revision)),
        });
    }
    let conflict = evidence.iter().enumerate().any(|(i, a)| {
        evidence
            .iter()
            .skip(i + 1)
            .any(|b| a.input.value != b.input.value || a.input.unit != b.input.unit)
    });
    check.status = if conflict {
        Outcome::NotVerified
    } else if outcomes.contains(&Some(false)) {
        Outcome::Fail
    } else if outcomes.iter().all(|o| *o == Some(true)) {
        Outcome::Pass
    } else {
        Outcome::NotVerified
    };
    check.actual_value = evidence[0].input.value.clone();
    check.actual_unit = Some(evidence[0].input.unit);
    check.explanation=if conflict{"Conflicting reviewed manual records require resolution"}else{"Comparison uses explicit engineer-recorded observations for the exact subject, scope, method and conditions"}.into();
    check.limitations.push("Metadata-only external evidence: attachments are unavailable and authenticity was not independently inspected by this application".into());
    if check.status != Outcome::NotVerified {
        check.missing_information.clear();
    }
    let calc=calculation(&mut check,"Shared comparison of reviewed engineer-recorded value and approved acceptance criterion",inputs,evidence[0].input.value.clone(),evidence[0].input.unit,vec!["External report reference is a local engineer assertion, not automatically authenticated evidence".into()]);
    (check, vec![calc])
}
fn component_check(
    plan: &Plan,
    spec: &CheckSpec,
    req: &EngineeringRequirement,
    ctx: &Context<'_>,
) -> (Check, Vec<Calculation>) {
    let mut check = unknown(
        spec,
        plan,
        "No explicit approved component/functional implementation mapping or applicable reviewed parameter",
    );
    let selected = mapped_selections(&req.id, spec, ctx);
    if selected.is_empty() {
        return (check, vec![]);
    }
    if spec.quantity_mode == QuantityMode::PhysicalQuantity {
        let total = selected
            .iter()
            .map(|s| f64::from(s.input.quantity))
            .sum::<f64>();
        compare(&mut check, scalar(total), cmp::Unit::Count);
        let inputs = selected
            .iter()
            .map(|s| InputValue {
                reference: s.id.clone(),
                label: "Selected physical quantity (not inferred capability)".into(),
                value: scalar(f64::from(s.input.quantity)),
                unit: cmp::Unit::Count,
                conditions: cmp::Conditions::default(),
                source_hash: None,
                document_revision: Some(s.revision.to_string()),
            })
            .collect();
        let calc = calculation(
            &mut check,
            "Σ unique approved selection quantities (each selection counted once)",
            inputs,
            scalar(total),
            cmp::Unit::Count,
            vec![],
        );
        return (check, vec![calc]);
    }
    if spec.quantity_mode == QuantityMode::SumCapacity {
        if ![
            "ADC_CHANNELS",
            "MEMORY_CAPACITY",
            "STORAGE_CAPACITY",
            "FLASH",
            "RAM",
        ]
        .contains(&spec.parameter.as_str())
        {
            check.explanation="Quantity summation is supported only for explicit additive capacity/channel parameters, not clock or sample rates".into();
            return (check, vec![]);
        }
        let mut total = 0.;
        let mut inputs = vec![];
        for s in &selected {
            let Some((capacity, values, ids)) = bound(
                ctx,
                s,
                spec,
                &spec.parameter,
                spec.operation == cmp::Operation::AtMost,
            ) else {
                return (check, vec![]);
            };
            total += capacity * f64::from(s.input.quantity);
            inputs.extend(values);
            check.evidence_ids.extend(ids);
            inputs.push(InputValue {
                reference: s.id.clone(),
                label: "Physical quantity, not functional allocation count".into(),
                value: scalar(f64::from(s.input.quantity)),
                unit: cmp::Unit::Count,
                conditions: cmp::Conditions::default(),
                source_hash: None,
                document_revision: Some(s.revision.to_string()),
            });
        }
        let Some(total) = denormalize(total, spec.unit) else {
            return (check, vec![]);
        };
        compare(&mut check, scalar(total), spec.unit);
        let calc=calculation(&mut check,"Σ(guaranteed per-device capacity × unique selection physical quantity)",inputs,scalar(total),spec.unit,vec!["Functional mapping does not independently verify channel routing, simultaneity, bus bandwidth or synchronization".into()]);
        return (check, vec![calc]);
    }
    let mut outcomes = vec![];
    let mut values = vec![];
    let mut value_units = vec![];
    let mut inputs = vec![];
    let mut reasons = vec![];
    for s in &selected {
        let Some(part) = ctx
            .component
            .components
            .iter()
            .find(|p| p.id == s.input.component_id)
        else {
            outcomes.push(Outcome::NotVerified);
            continue;
        };
        let parameters = ctx
            .parameters
            .iter()
            .filter(|p| p.component_id == part.id)
            .cloned()
            .collect::<Vec<_>>();
        let result = compatibility::evaluate(part, &req.id, &[constraint(spec)], &parameters);
        let r = &result.results[0];
        reasons.push(format!("{}: {}", s.id, r.explanation));
        let mut outcome = map_status(r.status);
        if spec.parameter.contains("TTFF")
            && (spec.conditions.notes.trim().is_empty()
                || compatibility::applicable_parameters(&constraint(spec), &parameters)
                    .iter()
                    .any(|p| p.input.conditions.notes != spec.conditions.notes))
        {
            outcome = Outcome::NotVerified;
        }
        if outcome == Outcome::Warning
            && spec.parameter == "INTERFACES"
            && plan.input.scope == Scope::ComponentLevel
        {
            outcome = Outcome::Pass;
            check.limitations.push(
                "Component protocol presence only; no complete interface compatibility claim"
                    .into(),
            );
        }
        outcomes.push(outcome);
        check.evidence_ids.extend(r.evidence_ids.clone());
        if let Some(value) = &r.component_value {
            let applicable = compatibility::applicable_parameters(&constraint(spec), &parameters);
            if let Some(first) = applicable.first() {
                value_units.push(first.input.unit);
            }
            values.push(value.clone());
        }
        inputs.extend(
            compatibility::applicable_parameters(&constraint(spec), &parameters)
                .into_iter()
                .map(input),
        );
        check.input_references.push(s.id.clone());
    }
    check.status = if outcomes.contains(&Outcome::Fail) {
        Outcome::Fail
    } else if outcomes.contains(&Outcome::NotVerified) {
        Outcome::NotVerified
    } else if outcomes.contains(&Outcome::Warning) {
        Outcome::Warning
    } else {
        Outcome::Pass
    };
    check.actual_unit = value_units.first().copied();
    check.actual_value = if value_units.windows(2).all(|v| v[0] == v[1])
        && (values.len() == 1 || values.windows(2).all(|v| v[0] == v[1]))
    {
        values.first().cloned().unwrap_or(cmp::Value::Unknown)
    } else {
        cmp::Value::Unknown
    };
    check.explanation="Each explicitly mapped exact component is evaluated by the existing compatibility engine using reviewed operating conditions and guaranteed bounds; no cross-variant or typical-to-maximum inference".into();
    check
        .explanation
        .push_str(&format!("; {}", reasons.join("; ")));
    if check.status != Outcome::NotVerified {
        check.missing_information.clear();
    }
    let actual = check.actual_value.clone();
    let actual_unit = check.actual_unit.unwrap_or(cmp::Unit::None);
    let calc = calculation(
        &mut check,
        "Existing ComponentCompatibility engine: each applicable manufacturer bound versus approved constraint, with unit normalization",
        inputs,
        actual,
        actual_unit,
        vec![],
    );
    (check, vec![calc])
}
fn logic_check(
    plan: &Plan,
    spec: &CheckSpec,
    req: &EngineeringRequirement,
    ctx: &Context<'_>,
) -> (Check, Vec<Calculation>) {
    let mut check = unknown(
        spec,
        plan,
        "Logic verification requires one driver, one mapped peer, current interface direction, VOH/VOL/VIH/VIL, I/O voltage tolerance and matching endpoint conditions",
    );
    let selected = mapped_selections(&req.id, spec, ctx);
    if selected.len() != 1 {
        return (check, vec![]);
    }
    let Some(peer) = ctx
        .component
        .selections
        .iter()
        .find(|s| Some(&s.id) == spec.peer_selection_id.as_ref())
    else {
        return (check, vec![]);
    };
    let Some(interface) = ctx
        .functional
        .interfaces
        .iter()
        .find(|i| Some(&i.id) == spec.implementation_id.as_ref())
    else {
        return (check, vec![]);
    };
    if matches!(
        interface.input.direction,
        functional::Direction::Unspecified | functional::Direction::Input
    ) {
        return (check, vec![]);
    }
    let allocated = |selection: &str, block: &str| {
        ctx.component
            .allocations
            .iter()
            .any(|a| !a.deleted && a.input.selection_id == selection && a.input.block_id == block)
    };
    if !allocated(&selected[0].id, &interface.input.source_block_id)
        || !allocated(&peer.id, &interface.input.target_block_id)
    {
        return (check, vec![]);
    }
    let mut driver = spec.clone();
    driver.unit = cmp::Unit::V;
    let mut receiver = driver.clone();
    receiver.conditions = spec.peer_conditions.clone();
    let mut all_inputs = vec![];
    let mut outcomes = vec![];
    for (output, input_key, maximum, operation) in [
        ("VOH", "VIH", false, cmp::Operation::AtLeast),
        ("VOL", "VIL", true, cmp::Operation::AtMost),
    ] {
        let Some((actual, inputs, ids)) = bound(ctx, selected[0], &driver, output, maximum) else {
            return (check, vec![]);
        };
        all_inputs.extend(inputs);
        check.evidence_ids.extend(ids);
        let Some((limit, inputs, ids)) = bound(ctx, peer, &receiver, input_key, maximum) else {
            return (check, vec![]);
        };
        all_inputs.extend(inputs);
        check.evidence_ids.extend(ids);
        let mut c = constraint(&driver);
        c.operation = operation;
        c.required = scalar(limit);
        outcomes.push(compatibility::compare_value(
            &c,
            &scalar(actual),
            cmp::Unit::V,
        ));
    }
    // A bidirectional interface must separately evaluate the reverse direction.
    if interface.input.direction == functional::Direction::Bidirectional {
        for (output, input_key, maximum, operation) in [
            ("VOH", "VIH", false, cmp::Operation::AtLeast),
            ("VOL", "VIL", true, cmp::Operation::AtMost),
        ] {
            let Some((actual, inputs, ids)) = bound(ctx, peer, &receiver, output, maximum) else {
                return (check, vec![]);
            };
            all_inputs.extend(inputs);
            check.evidence_ids.extend(ids);
            let Some((limit, inputs, ids)) = bound(ctx, selected[0], &driver, input_key, maximum)
            else {
                return (check, vec![]);
            };
            all_inputs.extend(inputs);
            check.evidence_ids.extend(ids);
            let mut c = constraint(&driver);
            c.operation = operation;
            c.required = scalar(limit);
            outcomes.push(compatibility::compare_value(
                &c,
                &scalar(actual),
                cmp::Unit::V,
            ));
        }
    }
    let mut tolerance_missing = false;
    let mut directions = vec![(selected[0], peer, &driver, &receiver)];
    if interface.input.direction == functional::Direction::Bidirectional {
        directions.push((peer, selected[0], &receiver, &driver));
    }
    for (sender, recipient, sender_spec, recipient_spec) in directions {
        let output_min = bound(ctx, sender, sender_spec, "IO_VOLTAGE", false);
        let output_max = bound(ctx, sender, sender_spec, "IO_VOLTAGE", true);
        let input_min = bound(
            ctx,
            recipient,
            recipient_spec,
            "INPUT_VOLTAGE_TOLERANCE",
            false,
        );
        let input_max = bound(
            ctx,
            recipient,
            recipient_spec,
            "INPUT_VOLTAGE_TOLERANCE",
            true,
        );
        if let (
            Some((omin, oi, oe)),
            Some((omax, oxi, oxe)),
            Some((imin, ii, ie)),
            Some((imax, ixi, ixe)),
        ) = (output_min, output_max, input_min, input_max)
        {
            outcomes.push(Some(omin >= imin && omax <= imax));
            all_inputs.extend(oi);
            all_inputs.extend(oxi);
            all_inputs.extend(ii);
            all_inputs.extend(ixi);
            check.evidence_ids.extend(oe);
            check.evidence_ids.extend(oxe);
            check.evidence_ids.extend(ie);
            check.evidence_ids.extend(ixe);
        } else {
            tolerance_missing = true;
        }
    }
    check.status = if outcomes.contains(&Some(false)) {
        Outcome::Fail
    } else if !tolerance_missing && outcomes.iter().all(|v| *v == Some(true)) {
        Outcome::Pass
    } else {
        Outcome::NotVerified
    };
    check.actual_value = if check.status == Outcome::NotVerified {
        cmp::Value::Unknown
    } else {
        cmp::Value::Boolean {
            value: check.status == Outcome::Pass,
        }
    };
    check.actual_unit = Some(cmp::Unit::None);
    check.explanation="VOH(min) ≥ VIH(min), VOL(max) ≤ VIL(max), including reverse direction for bidirectional links. I/O tolerance, pin routing and timing remain independently required".into();
    check.missing_information = if tolerance_missing {
        vec!["Input voltage tolerance, pin applicability and transient/timing behavior still require separate evidence".into()]
    } else {
        vec![]
    };
    let actual = check.actual_value.clone();
    let calc=calculation(&mut check,"Driver VOH(min) >= receiver VIH(min); driver VOL(max) <= receiver VIL(max); reverse if bidirectional",all_inputs,actual,cmp::Unit::None,vec!["Threshold comparisons alone do not establish complete interface timing or pin feasibility".into()]);
    (check, vec![calc])
}
fn throughput_check(
    plan: &Plan,
    spec: &CheckSpec,
    req: &EngineeringRequirement,
    ctx: &Context<'_>,
) -> (Check, Vec<Calculation>) {
    let mut check = unknown(
        spec,
        plan,
        "ADC throughput requires per-channel target, reviewed channel counts/output word width/framing, actual interface and a mapped host capacity",
    );
    let selected = mapped_selections(&req.id, spec, ctx);
    if selected.is_empty() {
        return (check, vec![]);
    }
    let Some(rate) = plan.input.planned_checks.iter().find(|c| {
        c.parameter == "ADC_SAMPLE_RATE" && c.conditions.sampling == cmp::Sampling::PerChannel
    }) else {
        return (check, vec![]);
    };
    let Some(fs) = numeric(&rate.expected, rate.unit, false) else {
        return (check, vec![]);
    };
    let Some(peer) = ctx
        .component
        .selections
        .iter()
        .find(|s| Some(&s.id) == spec.peer_selection_id.as_ref())
    else {
        return (check, vec![]);
    };
    let Some(interface) = ctx
        .functional
        .interfaces
        .iter()
        .find(|i| Some(&i.id) == spec.implementation_id.as_ref())
    else {
        return (check, vec![]);
    };
    let allocated = |selection: &str, block: &str| {
        ctx.component
            .allocations
            .iter()
            .any(|a| !a.deleted && a.input.selection_id == selection && a.input.block_id == block)
    };
    if selected
        .iter()
        .any(|s| !allocated(&s.id, &interface.input.source_block_id))
        || !allocated(&peer.id, &interface.input.target_block_id)
        || matches!(
            interface.input.direction,
            functional::Direction::Unspecified | functional::Direction::Input
        )
    {
        return (check, vec![]);
    }
    let mut demand = 0.;
    let mut inputs = vec![];
    let mut ids = vec![];
    for selection in &selected {
        let mut query = spec.clone();
        query.unit = cmp::Unit::Count;
        let Some((channels, values, evidence)) =
            bound(ctx, selection, &query, "ADC_CHANNELS", true)
        else {
            return (check, vec![]);
        };
        inputs.extend(values);
        ids.extend(evidence);
        query.unit = cmp::Unit::Bit;
        let Some((word, values, evidence)) =
            bound(ctx, selection, &query, "ADC_OUTPUT_WORD_BITS", true)
        else {
            return (check, vec![]);
        };
        inputs.extend(values);
        ids.extend(evidence);
        query.unit = cmp::Unit::Ratio;
        let Some((framing, values, evidence)) =
            bound(ctx, selection, &query, "INTERFACE_FRAMING_OVERHEAD", true)
        else {
            return (check, vec![]);
        };
        if framing < 1. {
            return (check, vec![]);
        }
        inputs.extend(values);
        ids.extend(evidence);
        demand += channels * f64::from(selection.input.quantity) * fs * word * framing;
        inputs.push(InputValue {
            reference: selection.id.clone(),
            label: "Physical quantity; conservative all advertised channels active".into(),
            value: scalar(f64::from(selection.input.quantity)),
            unit: cmp::Unit::Count,
            conditions: spec.conditions.clone(),
            source_hash: None,
            document_revision: Some(selection.revision.to_string()),
        });
    }
    if !demand.is_finite() || demand <= 0. {
        return (check, vec![]);
    }
    let mut query = spec.clone();
    query.unit = cmp::Unit::Bps;
    query.conditions = spec.peer_conditions.clone();
    let Some((capacity, values, evidence)) = bound(ctx, peer, &query, "INTERFACE_DATA_RATE", false)
    else {
        return (check, vec![]);
    };
    inputs.extend(values);
    ids.extend(evidence);
    check.status = if capacity >= demand {
        Outcome::Pass
    } else {
        Outcome::Fail
    };
    check.actual_value = scalar(capacity);
    check.actual_unit = Some(cmp::Unit::Bps);
    check.evidence_ids = ids;
    check.explanation = format!(
        "Conservative all-channel serialized demand {demand} bit/s versus mapped host guaranteed capacity {capacity} bit/s; per-channel sample rate is not aggregate throughput"
    );
    check.missing_information.clear();
    inputs.push(InputValue {
        reference: format!("{}:{}", plan.id, rate.key),
        label: "Approved-text per-channel sampling target".into(),
        value: rate.expected.clone(),
        unit: rate.unit,
        conditions: rate.conditions.clone(),
        source_hash: None,
        document_revision: Some(plan.revision.to_string()),
    });
    let calc=calculation(&mut check,"required bit/s = Σ(channels/device × quantity × S/s/channel × serialized output word bits × framing factor); compare mapped host guaranteed bit/s",inputs,scalar(demand),cmp::Unit::Bps,vec!["Conservative all advertised channels active; does not establish pin routing, clock synchronization or signal integrity".into()]);
    (check, vec![calc])
}
fn current_check(
    plan: &Plan,
    spec: &CheckSpec,
    req: &EngineeringRequirement,
    ctx: &Context<'_>,
) -> (Check, Vec<Calculation>) {
    let (mut check, mut calculations) = component_check(plan, spec, req, ctx);
    if check.status == Outcome::Fail {
        return (check, calculations);
    }
    let selected = mapped_selections(&req.id, spec, ctx);
    let Some(node) = ctx
        .power
        .records
        .iter()
        .find(|r| Some(&r.id) == spec.implementation_id.as_ref())
    else {
        check.status = Outcome::NotVerified;
        check.explanation="Current check also needs an explicitly mapped approved source/rail and mode/pulse conditions".into();
        return (check, calculations);
    };
    let (limit, peak) = match &node.entity {
        power::Entity::Rail(r) => (&r.current_limit, &r.peak_limit),
        power::Entity::Source(s) => (&s.current_limit, &s.peak_limit),
        _ => {
            check.status = Outcome::NotVerified;
            return (check, calculations);
        }
    };
    let quantity = if spec.parameter == "CURRENT_PEAK" {
        peak
    } else {
        limit
    };
    let Some(capacity) = quantity.si(power::Dimension::Current) else {
        check.status = Outcome::NotVerified;
        check
            .missing_information
            .push("Guaranteed applicable source/rail current capability unknown".into());
        return (check, calculations);
    };
    let mut total = 0.;
    let mut inputs = vec![];
    let mut query = spec.clone();
    query.unit = cmp::Unit::A;
    for selection in selected {
        let Some((current, values, evidence)) =
            bound(ctx, selection, &query, &spec.parameter, true)
        else {
            check.status = Outcome::NotVerified;
            return (check, calculations);
        };
        total += current * f64::from(selection.input.quantity);
        inputs.extend(values);
        check.evidence_ids.extend(evidence);
    }
    if !total.is_finite() {
        check.status = Outcome::NotVerified;
        return (check, calculations);
    }
    if total > capacity {
        check.status = Outcome::Fail;
    } else if spec.parameter == "CURRENT_PEAK" {
        check.status = Outcome::NotVerified;
        check.missing_information.push("Pulse duration, source transient response and simultaneous events require independent verification".into());
    }
    if check.status == Outcome::Pass {
        check.status = if !ctx.power_evidence_complete {
            Outcome::NotVerified
        } else {
            Outcome::Warning
        };
        check.limitations.push(format!("Source capability origin {:?}; full rail headroom after other loads remains independently required",quantity.origin));
    }
    check.explanation = format!(
        "Selected guaranteed load total {total} A versus mapped {} capability {capacity} A; other rail loads and pulse/transient conditions remain independent checks",
        node.id
    );
    inputs.push(InputValue {
        reference: node.id.clone(),
        label: "Approved current capability".into(),
        value: scalar(capacity),
        unit: cmp::Unit::A,
        conditions: spec.conditions.clone(),
        source_hash: None,
        document_revision: Some(node.revision.to_string()),
    });
    calculations.push(calculation(&mut check,"Σ guaranteed maximum/peak current per device × physical quantity <= explicitly mapped source/rail capability",inputs,scalar(total),cmp::Unit::A,vec!["This check alone does not establish headroom after other loads or transient capability".into()]));
    (check, calculations)
}
fn power_check(plan: &Plan, spec: &CheckSpec, ctx: &Context<'_>) -> (Check, Vec<Calculation>) {
    let mut check = unknown(
        spec,
        plan,
        "Approved power calculation has missing inputs or no applicable source/rail/runtime result",
    );
    check.input_references = vec![ctx.power.id.clone(), ctx.calculation.id.clone()];
    let assumptions = ctx
        .power
        .records
        .iter()
        .filter(|r| {
            matches!(
                r.origin,
                power::ValueOrigin::Assumed
                    | power::ValueOrigin::AiSuggested
                    | power::ValueOrigin::EngineerEntered
            )
        })
        .map(|r| {
            format!(
                "{} input origin {:?}; engineer approval is not independent evidence",
                r.id, r.origin
            )
        })
        .collect::<Vec<_>>();
    if spec.parameter == "POWER_CAPACITY" {
        let states = ctx
            .calculation
            .scenarios
            .iter()
            .flat_map(|s| {
                s.sources
                    .iter()
                    .chain(s.rails.iter())
                    .chain(s.stages.iter())
            })
            .map(|n| n.power_margin_status)
            .collect::<Vec<_>>();
        check.status = if states.contains(&power::Check::Fail) {
            Outcome::Fail
        } else if states.is_empty() || states.contains(&power::Check::NotVerified) {
            Outcome::NotVerified
        } else if states.iter().any(|s| *s != power::Check::Pass) || !assumptions.is_empty() {
            Outcome::Warning
        } else {
            Outcome::Pass
        };
        check.actual_value = cmp::Value::Boolean {
            value: check.status == Outcome::Pass,
        };
        check.actual_unit = Some(cmp::Unit::None);
        check.explanation="Existing PowerBudgetService source/rail/stage scenario margins, converter losses and frozen input traces".into();
    } else {
        let (actual, unit) = if spec.check_type == CheckType::BatteryRuntime {
            let runtimes = ctx
                .calculation
                .runtimes
                .iter()
                .filter(|r| {
                    spec.implementation_id
                        .as_ref()
                        .is_none_or(|id| r.battery_id == *id)
                })
                .collect::<Vec<_>>();
            if runtimes.len() != 1 {
                return (check, vec![]);
            }
            (runtimes[0].runtime_h, cmp::Unit::Hour)
        } else if spec.parameter == "PEAK_POWER" {
            (ctx.calculation.peak_power_w, cmp::Unit::W)
        } else {
            (ctx.calculation.average_power_w, cmp::Unit::W)
        };
        let Some(actual) = actual.filter(|v| v.is_finite()) else {
            return (check, vec![]);
        };
        compare(&mut check, scalar(actual), unit);
        if check.status == Outcome::Pass && !assumptions.is_empty() {
            check.status = Outcome::Warning;
            check
                .explanation
                .push_str("; analytical estimate depends on explicit unverified input assumptions");
        }
    }
    if check.status != Outcome::Fail && !ctx.power_evidence_complete {
        check.status = Outcome::NotVerified;
        check.missing_information.push("Approved power input manufacturer evidence is missing, stale, unreviewed or outside current trust policy".into());
    }
    check
        .evidence_ids
        .extend(ctx.power_evidence.iter().map(|e| e.reference.clone()));
    if check.status != Outcome::Fail
        && ctx
            .component
            .validation
            .power_impacts
            .iter()
            .any(|p| p.status != selection::PowerStatus::NoChange)
    {
        check.status = Outcome::NotVerified;
        check.explanation.push_str(
            "; selected component power impacts are unresolved or differ from approved assumptions",
        );
    }
    if check.status != Outcome::NotVerified {
        check.missing_information.clear();
    }
    let mut inputs = ctx
        .calculation
        .traces
        .iter()
        .map(|t| InputValue {
            reference: t.id.clone(),
            label: format!(
                "{}: {}; inputs {:?}",
                t.calculation_type, t.formula, t.inputs
            ),
            value: t.result.map(scalar).unwrap_or(cmp::Value::Unknown),
            unit: unit(Some(&t.unit)).unwrap_or(cmp::Unit::None),
            conditions: cmp::Conditions::default(),
            source_hash: None,
            document_revision: Some(ctx.power.id.clone()),
        })
        .collect::<Vec<_>>();
    inputs.extend_from_slice(ctx.power_evidence);
    let actual = check.actual_value.clone();
    let actual_unit = check.actual_unit.unwrap_or(cmp::Unit::None);
    let calc = calculation(
        &mut check,
        "Reuse approved-input PowerBudgetService / battery runtime output; original formulas, traces and inputs preserved",
        inputs,
        actual,
        actual_unit,
        assumptions,
    );
    (check, vec![calc])
}
pub fn evaluate(req: &EngineeringRequirement, plan: &Plan, ctx: &Context<'_>) -> Assessment {
    let mut checks = vec![];
    let mut calculations = vec![];
    for spec in &plan.input.planned_checks {
        let (check, mut calc) = if plan.input.status != PlanStatus::Reviewed {
            (
                unknown(spec, plan, "Verification plan is not engineer-reviewed"),
                vec![],
            )
        } else if matches!(
            plan.input.method,
            Method::Test | Method::Demonstration | Method::Certification | Method::Inspection
        ) || [
            "ADC_CLOCKING_FEASIBILITY",
            "INTERFACE_DIRECTION_AND_ROLES",
            "INTERFACE_PIN_AVAILABILITY",
        ]
        .contains(&spec.parameter.as_str())
        {
            evidence_check(plan, spec, req, ctx)
        } else if plan.input.method == Method::Other {
            (
                unknown(
                    spec,
                    plan,
                    "OTHER verification method needs an explicit supported procedure; no automatic manufacturer-to-test promotion",
                ),
                vec![],
            )
        } else if matches!(
            spec.check_type,
            CheckType::PowerBudget | CheckType::BatteryRuntime
        ) {
            power_check(plan, spec, ctx)
        } else if spec.check_type == CheckType::LogicLevel {
            logic_check(plan, spec, req, ctx)
        } else if spec.check_type == CheckType::AdcThroughput {
            throughput_check(plan, spec, req, ctx)
        } else if spec.check_type == CheckType::CurrentCapability {
            current_check(plan, spec, req, ctx)
        } else if matches!(spec.operation, cmp::Operation::Unresolved)
            || matches!(spec.expected, cmp::Value::Unknown)
        {
            (
                unknown(
                    spec,
                    plan,
                    "Mandatory acceptance criterion, engineering mapping or independent timing/test evidence is unresolved",
                ),
                vec![],
            )
        } else {
            component_check(plan, spec, req, ctx)
        };
        checks.push(check);
        calculations.append(&mut calc);
    }
    let mut outcome = aggregate(&checks);
    let assumptions = ctx
        .assumptions
        .iter()
        .filter(|a| a.input.requirement_ids.contains(&req.id))
        .collect::<Vec<_>>();
    if outcome != Outcome::Fail && !assumptions.is_empty() {
        outcome = if assumptions.iter().any(|a| !a.input.accepted) {
            Outcome::NotVerified
        } else if outcome == Outcome::Pass {
            Outcome::Warning
        } else {
            outcome
        };
    }
    if outcome == Outcome::Pass && !req.assumptions.is_empty() {
        outcome = Outcome::Warning;
    }
    let required_scope = planning::generate(req).scope;
    if outcome != Outcome::Fail && plan.input.scope != required_scope {
        outcome = Outcome::NotVerified;
        let mut scope_spec = planning::spec(
            req,
            "SCOPE_COMPLETENESS",
            CheckType::Other,
            "REQUIRED_VERIFICATION_SCOPE",
        );
        scope_spec.rationale =
            "A narrower or unrelated verification scope cannot establish this approved requirement"
                .into();
        checks.push(unknown(&scope_spec,plan,"Plan scope differs from the requirement's generated scope; clarify the approved requirement or provide the required scoped verification"));
    }
    let evidence_ids = checks
        .iter()
        .flat_map(|c| c.evidence_ids.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let calculation_ids = calculations.iter().map(|c| c.id.clone()).collect();
    let mut result=Result{id:String::new(),requirement_id:req.id.clone(),plan_id:plan.id.clone(),method:plan.input.method,scope:plan.input.scope,outcome,execution_state:"COMPLETED".into(),summary:format!("{:?} within {:?} using {:?}; mandatory FAIL takes precedence over missing critical checks, then warnings, then complete PASS",outcome,plan.input.scope,plan.input.method),checks,evidence_ids,calculation_ids,assumptions:assumptions.iter().map(|a|format!("{}: {} (accepted={}, impact={})",a.id,a.input.description,a.input.accepted,a.input.impact)).collect(),limitations:vec!["Component selected ≠ requirement verified; analytical PASS ≠ physical test or product certification; report approval preserves original outcomes".into()],dependency_fingerprint:String::new(),reviewed_status:ReviewStatus::PendingReview,created_at:String::new()};
    result.assumptions.extend(
        req.assumptions
            .iter()
            .map(|a| format!("Approved requirement assumption (not a verified fact): {a}")),
    );
    if ctx.component.approval_status == "APPROVED_WITH_EXCEPTIONS" {
        result.limitations.push("Component architecture has explicit exceptions; relevant missing verification remains unverified and exceptions do not establish evidence".into());
    }
    let mut issues: Vec<Issue> = result
        .checks
        .iter()
        .filter(|c| c.status != Outcome::Pass)
        .map(|c| Issue {
            id: format!("TEMP:ISSUE:{}", c.spec.key),
            requirement_id: req.id.clone(),
            verification_id: String::new(),
            related_selection_ids: mapped_selections(&req.id, &c.spec, ctx)
                .iter()
                .map(|s| s.id.clone())
                .collect(),
            issue_type: if c.status == Outcome::Fail {
                match c.spec.check_type {
                    CheckType::VoltageCompatibility => "VOLTAGE_CONFLICT",
                    CheckType::CurrentCapability => "CURRENT_CONFLICT",
                    CheckType::PowerBudget => "POWER_BUDGET_FAILURE",
                    CheckType::BatteryRuntime => "BATTERY_RUNTIME_FAILURE",
                    CheckType::LogicLevel
                    | CheckType::InterfaceSpeed
                    | CheckType::InterfaceProtocol => "INTERFACE_CONFLICT",
                    _ => "PERFORMANCE_FAILURE",
                }
            } else if matches!(plan.input.scope, Scope::RegulatoryLevel) {
                "REGULATORY_UNVERIFIED"
            } else if matches!(
                plan.input.classification,
                Classification::MechanicalRequirement
            ) {
                "MECHANICAL_UNVERIFIED"
            } else {
                "MISSING_EVIDENCE"
            }
            .into(),
            severity: if c.status == Outcome::Fail
                || (c.status == Outcome::NotVerified && c.spec.critical)
            {
                "HIGH"
            } else {
                "MEDIUM"
            }
            .into(),
            description: format!("{}: {:?}; {}", c.spec.key, c.status, c.explanation),
            evidence_ids: c.evidence_ids.clone(),
            status: "OPEN".into(),
            origin: "RULE_DETECTED".into(),
        })
        .collect();
    if outcome != Outcome::Pass && issues.is_empty() {
        issues.push(Issue{id:"TEMP:ISSUE:ASSUMPTION".into(),requirement_id:req.id.clone(),verification_id:String::new(),issue_type:"ASSUMPTION_DEPENDENT_RESULT".into(),related_selection_ids:vec![],severity:"MEDIUM".into(),description:"Result depends on explicit engineering assumptions; accepting an assumption does not establish evidence".into(),evidence_ids:vec![],status:"OPEN".into(),origin:"RULE_DETECTED".into()});
    }
    Assessment {
        result,
        calculations,
        issues,
    }
}
pub fn coverage(
    requirements: &[EngineeringRequirement],
    plans: &[Plan],
    results: &[Result],
) -> Coverage {
    let mut c = Coverage {
        total_requirements: requirements.len(),
        ..Default::default()
    };
    for req in requirements {
        if plans.iter().any(|p| {
            p.input.requirement_id == req.id && p.requirement_revision == req.content_revision
        }) {
            c.with_plans += 1;
        }
        if let Some(result) = results.iter().rev().find(|r| r.requirement_id == req.id) {
            if result.execution_state == "STALE" {
                c.stale += 1;
                continue;
            }
            if result.execution_state != "COMPLETED" {
                continue;
            }
            c.evaluated += 1;
            if !result.evidence_ids.is_empty() {
                c.with_evidence += 1;
            }
            match result.outcome {
                Outcome::Pass => c.pass += 1,
                Outcome::Fail => c.fail += 1,
                Outcome::Warning => c.warning += 1,
                Outcome::NotVerified => c.not_verified += 1,
            }
        }
    }
    let percent = |n: usize, d: usize| {
        if d == 0 {
            0.
        } else {
            100. * n as f64 / d as f64
        }
    };
    c.planning_percent = percent(c.with_plans, c.total_requirements);
    c.evaluation_percent = percent(c.evaluated, c.total_requirements);
    c.pass_percent = percent(c.pass, c.total_requirements);
    c.success_rate_percent = percent(c.pass, c.evaluated);
    c
}
