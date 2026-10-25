use super::*;
pub fn applicable_parameters<'a>(
    constraint: &Constraint,
    parameters: &'a [Parameter],
) -> Vec<&'a Parameter> {
    parameters
        .iter()
        .filter(|p| {
            p.input.parameter == constraint.parameter
                && p.review_status == Review::Reviewed
                && matches!(
                    p.source_authority,
                    TrustTier::Tier1Manufacturer | TrustTier::Tier2AuthorizedDistributor
                )
                && p.input.conditions.basis != Basis::AbsoluteMaximum
                && (!matches!(
                    constraint.parameter.as_str(),
                    "SUPPLY_VOLTAGE" | "OPERATING_TEMPERATURE"
                ) || p.input.conditions.basis == Basis::RecommendedOperating)
                && p.evidence.review_status == crate::research::EvidenceReview::Approved
                && condition_range(
                    constraint.conditions.temperature,
                    p.input.conditions.temperature,
                )
                && condition_range(
                    constraint.conditions.supply_voltage,
                    p.input.conditions.supply_voltage,
                )
                && (constraint.parameter != "ADC_SAMPLE_RATE"
                    || constraint.conditions.sampling != Sampling::Unspecified)
                && p.input.conditions.operating_mode == constraint.conditions.operating_mode
                && p.input.conditions.supply_domain == constraint.conditions.supply_domain
                && (constraint.conditions.sampling == Sampling::Unspecified
                    || p.input.conditions.sampling == constraint.conditions.sampling)
        })
        .collect()
}
fn limits(value: &Value, unit: Unit) -> Option<(f64, f64)> {
    match value {
        Value::Range { minimum, maximum } => {
            Some((unit.normalize(*minimum)?, unit.normalize(*maximum)?))
        }
        Value::Numeric {
            minimum: Some(min),
            maximum: Some(max),
            ..
        } => Some((unit.normalize(*min)?, unit.normalize(*max)?)),
        _ => None,
    }
}
fn numeric(value: &Value, unit: Unit, maximum: bool) -> Option<f64> {
    match value {
        Value::Numeric {
            minimum,
            maximum: max,
            ..
        } => unit.normalize(if maximum { (*max)? } else { (*minimum)? }),
        _ => None,
    }
}
fn words(v: &Value) -> Option<Vec<String>> {
    Some(match v {
        Value::List { values } => values
            .iter()
            .map(|s| normalize(s).to_ascii_uppercase())
            .collect(),
        Value::Enum { value } => vec![normalize(value).to_ascii_uppercase()],
        _ => return None,
    })
}
fn check(c: &Constraint, p: &Parameter) -> Option<bool> {
    compare_value(c, &p.input.value, p.input.unit)
}
/// Shared deterministic value comparison for downstream verification and manual measurements.
pub fn compare_value(c: &Constraint, v: &Value, u: Unit) -> Option<bool> {
    if c.unit.dimension() != u.dimension()
        || c.required.validate(c.unit).is_err()
        || v.validate(u).is_err()
    {
        return None;
    }

    match c.operation {
        Operation::ContainsRange => {
            let (a, b) = limits(&c.required, c.unit)?;
            let (x, y) = limits(v, u)?;
            Some(a >= x && b <= y)
        }
        Operation::AtLeast => {
            let target = numeric(&c.required, c.unit, false)
                .or_else(|| numeric(&c.required, c.unit, true))?;
            Some(numeric(v, u, false)? >= target)
        }
        Operation::AtMost => {
            let target = numeric(&c.required, c.unit, true)
                .or_else(|| numeric(&c.required, c.unit, false))?;
            Some(numeric(v, u, true)? <= target)
        }
        Operation::Includes => {
            let needed = words(&c.required)?;
            let offered = words(v)?;
            Some(needed.iter().all(|n| offered.contains(n)))
        }
        Operation::Equals => match (&c.required, v) {
            (Value::Boolean { value: a }, Value::Boolean { value: b }) => Some(a == b),
            _ => {
                let a = words(&c.required)?;
                let b = words(v)?;
                Some(a == b)
            }
        },
        Operation::DimensionsFit => {
            let Value::Dimension { values: needed } = &c.required else {
                return None;
            };
            let Value::Dimension { values: actual } = v else {
                return None;
            };
            if needed.len() != actual.len() {
                return None;
            }
            Some(needed.iter().zip(actual).all(|(a, b)| {
                u.normalize(*b)
                    .zip(c.unit.normalize(*a))
                    .is_some_and(|(b, a)| b <= a)
            }))
        }
        Operation::Unresolved => None,
    }
}
pub fn evaluate(
    component: &Component,
    block: &str,
    constraints: &[Constraint],
    parameters: &[Parameter],
) -> Evaluation {
    let mut results = vec![];
    let mut warnings = vec![];
    for c in constraints {
        let p = applicable_parameters(c, parameters);
        let mut ids = vec![];
        let mut outcomes = vec![];
        for param in &p {
            ids.push(param.evidence.id.clone());
            outcomes.push(check(c, param));
        }
        let conflicting = p.iter().enumerate().any(|(i, a)| {
            p.iter().skip(i + 1).any(|b| {
                a.input.unit == b.input.unit
                    && a.input.conditions == b.input.conditions
                    && a.input.value != b.input.value
            })
        });
        let (status, message) = if component.identity_status != Identity::IdentityConfirmed {
            (
                Status::NotVerified,
                "Exact component identity is not confirmed",
            )
        } else if conflicting {
            (
                Status::NotVerified,
                "CONFLICTING_EVIDENCE: applicable source claims differ; resolve the conflict",
            )
        } else if outcomes.contains(&Some(false)) {
            (
                Status::Fail,
                "Declared manufacturer limits fail this constraint",
            )
        } else if outcomes.is_empty() || outcomes.iter().any(Option::is_none) {
            (
                Status::NotVerified,
                "Missing reviewed evidence, compatible units, guaranteed limits or matching operating conditions",
            )
        } else if c.parameter == "INTERFACES" {
            (
                Status::Warning,
                "Interface presence is potentially compatible; logic levels, protocol version and performance require separate checks",
            )
        } else {
            (
                Status::Pass,
                "Compatible within the declared constraints and cited operating conditions",
            )
        };
        results.push(Compatibility {
            id: format!("CHECK-{:03}", results.len() + 1),
            component_id: component.id.clone(),
            functional_block_id: block.into(),
            constraint_id: c.id.clone(),
            requirement_ids: c.requirement_ids.clone(),
            parameter: c.parameter.clone(),
            required: c.required.clone(),
            component_value: p.first().map(|p| p.input.value.clone()),
            unit: c.unit,
            status,
            mandatory: c.mandatory,
            explanation: message.into(),
            evidence_ids: ids,
            missing_information: if status == Status::NotVerified {
                vec![message.into()]
            } else {
                vec![]
            },
        });
    }
    if component.lifecycle != Lifecycle::Active {
        warnings.push(format!(
            "Manufacturer lifecycle {:?}; distributor stock cannot prove active lifecycle",
            component.lifecycle
        ));
    }
    warnings.push("Candidate is not a selected component. RF overlap and interface presence do not establish full integration or carrier certification.".into());
    let suitability = if results
        .iter()
        .any(|r| r.mandatory && r.status == Status::Fail)
        || component.lifecycle == Lifecycle::Obsolete
        || component.identity_status == Identity::Rejected
    {
        Suitability::Ineligible
    } else if component.identity_status != Identity::IdentityConfirmed
        || results.is_empty()
        || results
            .iter()
            .any(|r| r.mandatory && r.status == Status::NotVerified)
    {
        Suitability::InsufficientEvidence
    } else if results.iter().any(|r| r.status != Status::Pass)
        || component.lifecycle != Lifecycle::Active
    {
        Suitability::ConditionallyEligible
    } else {
        Suitability::Eligible
    };
    Evaluation {
        id: String::new(),
        component_id: component.id.clone(),
        functional_block_id: block.into(),
        fingerprint: String::new(),
        status: "CURRENT".into(),
        suitability,
        results,
        warnings,
        evaluated_at: String::new(),
    }
}
pub fn rank(evaluations: &[Evaluation], weights: &[Weight]) -> Result<Vec<Ranked>, DomainError> {
    let mut seen = HashSet::new();
    if weights.is_empty()
        || weights.len() > 64
        || weights
            .iter()
            .any(|w| !seen.insert(&w.parameter) || !w.weight.is_finite() || w.weight < 0.)
        || weights.iter().map(|w| w.weight).sum::<f64>() <= 0.
    {
        return Err(DomainError(
            "Weights must be unique, finite, nonnegative and have positive total",
        ));
    }
    let total = weights.iter().map(|w| w.weight).sum::<f64>();
    if !total.is_finite() {
        return Err(DomainError("Weight total overflow"));
    }
    let mut rows = evaluations
        .iter()
        .map(|e| {
            let mut score = 0.;
            let mut known = 0.;
            for w in weights {
                let checks = e
                    .results
                    .iter()
                    .filter(|r| r.parameter == w.parameter)
                    .collect::<Vec<_>>();
                if checks.is_empty() || checks.iter().any(|r| r.status == Status::NotVerified) {
                    continue;
                }
                known += w.weight;
                if checks.iter().all(|r| r.status == Status::Pass) {
                    score += w.weight;
                }
            }
            Ranked {
                component_id: e.component_id.clone(),
                suitability: e.suitability,
                score: if e.status == "CURRENT"
                    && matches!(
                        e.suitability,
                        Suitability::Eligible | Suitability::ConditionallyEligible
                    )
                    && (known - total).abs() < 1e-9
                {
                    Some(score / total * 100.)
                } else {
                    None
                },
                completeness_percent: known / total * 100.,
                rank: None,
                evaluation_id: e.id.clone(),
            }
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.component_id.cmp(&b.component_id))
    });
    let mut n = 0;
    for r in &mut rows {
        if r.score.is_some() {
            n += 1;
            r.rank = Some(n);
        }
    }
    Ok(rows)
}
/// Typical current is intentionally insufficient for a maximum-current constraint.
pub fn guaranteed_number(value: f64) -> Value {
    Value::Numeric {
        minimum: Some(value),
        typical: None,
        maximum: Some(value),
    }
}

fn condition_range(required: Option<[f64; 2]>, specified: Option<[f64; 2]>) -> bool {
    match (required, specified) {
        (None, None) => true,
        (Some([a, b]), Some([x, y])) => a >= x && b <= y,
        _ => false,
    }
}
