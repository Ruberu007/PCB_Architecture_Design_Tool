use super::*;
use pcb_domain::{
    components::engine::guaranteed_number,
    power::{Dimension, Entity},
    requirements::{EngineeringValue, Priority},
};
pub async fn create(s: &AppState, p: Uuid, input: PlanInput) -> Result<SearchPlan, ApiError> {
    let w = service::workspace(s, p).await?;
    let block = service::block(&w, &input.functional_block_id)?;
    if !(1..=20).contains(&input.maximum_candidates)
        || input.extra_constraints.len() > 64
        || input.preferred_manufacturers.len() > 16
        || input.excluded_manufacturers.len() > 16
    {
        return Err(service::bad("Component search limits exceed bounds"));
    }
    for name in input
        .preferred_manufacturers
        .iter()
        .chain(&input.excluded_manufacturers)
    {
        pcb_domain::comparison::check_text(name, 160).map_err(|e| service::bad(e.0))?;
    }
    let power = crate::power::service::workspace(&s.store, p).await?;
    let baseline = power
        .baselines
        .iter()
        .find(|b| Some(&b.id) == w.power_baseline_id.as_ref())
        .ok_or_else(service::missing)?;
    let mut constraints = vec![];
    let mut unknown = vec![];
    let mut add = |parameter: &str,
                   operation: Operation,
                   required: Value,
                   unit: Unit,
                   mandatory: bool,
                   req: Vec<String>,
                   rationale: String,
                   conditions: Conditions| {
        let id = format!("CRIT-{:03}", constraints.len() + 1);
        constraints.push(Constraint {
            id,
            parameter: parameter.into(),
            operation,
            required,
            unit,
            conditions,
            mandatory,
            requirement_ids: req,
            origin: "APPROVED_ENGINEERING_DATA".into(),
            rationale,
        });
    };
    for req in w
        .requirements
        .iter()
        .filter(|r| block.input.requirement_ids.contains(&r.id))
    {
        let c = &req.content;
        let title = c.title.to_ascii_lowercase();
        let unit = c.unit.as_deref().and_then(parse_unit);
        let key = if title.contains("resolution") {
            Some("ADC_RESOLUTION")
        } else if title.contains("sampl") {
            Some("ADC_SAMPLE_RATE")
        } else if title.contains("channel") {
            Some("ADC_CHANNELS")
        } else if title.contains("temperature") {
            Some("OPERATING_TEMPERATURE")
        } else if title.contains("dimension") || title.contains("size") {
            Some("PACKAGE_DIMENSIONS")
        } else if title.contains("clock") || title.contains("frequency") {
            Some("CLOCK_FREQUENCY")
        } else if title.contains("ram") {
            Some("RAM")
        } else if title.contains("flash") {
            Some("FLASH")
        } else {
            None
        };
        let mandatory = c.priority == Priority::Mandatory;
        if let (Some(key), Some(unit), Some(value)) = (key, unit, &c.target) {
            let target = match value {
                EngineeringValue::Number(v) => guaranteed_number(*v),
                EngineeringValue::Range { minimum, maximum } => Value::Range {
                    minimum: *minimum,
                    maximum: *maximum,
                },
                EngineeringValue::Dimensions(v) => Value::Dimension { values: v.clone() },
                _ => Value::Unknown,
            };
            let op = if matches!(target, Value::Range { .. }) {
                Operation::ContainsRange
            } else if matches!(target, Value::Dimension { .. }) {
                Operation::DimensionsFit
            } else if title.contains("maximum") || title.contains("at most") {
                Operation::AtMost
            } else {
                Operation::AtLeast
            };
            let sampling = if title.contains("per-channel") || title.contains("per channel") {
                Sampling::PerChannel
            } else if title.contains("aggregate") {
                Sampling::Aggregate
            } else {
                Sampling::Unspecified
            };
            add(
                key,
                op,
                target,
                unit,
                mandatory,
                vec![req.id.clone()],
                format!(
                    "Approved requirement {} revision {}",
                    req.id, req.content_revision
                ),
                Conditions {
                    sampling,
                    ..Default::default()
                },
            );
        } else {
            unknown.push(format!("{}: {} needs explicit technical mapping; text is not converted into an invented numeric constraint",req.id,c.title));
            add(
                &format!("REQUIREMENT:{}", req.id),
                Operation::Unresolved,
                Value::Unknown,
                Unit::None,
                mandatory,
                vec![req.id.clone()],
                "Approved requirement preserved; structured technical mapping is not available"
                    .into(),
                Conditions::default(),
            );
        }
    }
    let loads = baseline
        .records
        .iter()
        .filter_map(|r| match &r.entity {
            Entity::Load(l) if l.functional_block_id == block.id => Some((r.id.as_str(), l)),
            _ => None,
        })
        .collect::<Vec<_>>();
    if loads.is_empty() {
        unknown.push("No approved power load allocation for this block".into());
        add(
            "SUPPLY_VOLTAGE",
            Operation::Unresolved,
            Value::Unknown,
            Unit::V,
            true,
            vec![],
            "Power allocation missing".into(),
            Conditions::default(),
        );
    }
    for (load_id, load) in &loads {
        let rail = baseline.records.iter().find_map(|r| match &r.entity {
            Entity::Rail(v) if r.id == load.rail_id => Some(v),
            _ => None,
        });
        let voltage = rail
            .and_then(|v| {
                v.voltage
                    .minimum
                    .si(Dimension::Voltage)
                    .zip(v.voltage.maximum.si(Dimension::Voltage))
            })
            .map(|(a, b)| Value::Range {
                minimum: a,
                maximum: b,
            })
            .unwrap_or(Value::Unknown);
        let domain = if loads.len() > 1 {
            unknown.push(format!(
                "{load_id}: exact datasheet supply-domain mapping required for {}",
                load.name
            ));
            Some(load.name.clone())
        } else {
            None
        };
        let conditions = Conditions {
            supply_domain: domain,
            ..Default::default()
        };
        add(
            "SUPPLY_VOLTAGE",
            Operation::ContainsRange,
            voltage,
            Unit::V,
            true,
            vec![],
            format!(
                "Approved power baseline {} rail {}; full declared rail range",
                baseline.id, load.rail_id
            ),
            conditions.clone(),
        );
        for (key, peak) in [("CURRENT_MAXIMUM", false), ("CURRENT_PEAK", true)] {
            let capacity = baseline
                .calculation
                .scenarios
                .iter()
                .map(|scenario| {
                    let budget = scenario.rails.iter().find(|v| v.id == load.rail_id)?;
                    let total = if peak {
                        budget.current.peak?
                    } else {
                        budget.current.maximum?
                    };
                    // Grouped peak events need an explicit replacement/coincidence mapping.
                    // Give no credit for the replaced load until that mapping exists.
                    let own = if peak {
                        0.
                    } else {
                        scenario_profile(&baseline.records, &scenario.id, load_id, false)?
                    };
                    let available = if peak {
                        rail?.peak_limit.si(Dimension::Current)?
                    } else {
                        rail?.current_limit.si(Dimension::Current)?
                    };
                    Some(available - (total - own).max(0.))
                })
                .collect::<Option<Vec<_>>>()
                .and_then(|v| v.into_iter().reduce(f64::min));
            add(
                key,
                Operation::AtMost,
                capacity
                    .filter(|v| *v >= 0.)
                    .map(guaranteed_number)
                    .unwrap_or(Value::Unknown),
                Unit::A,
                true,
                vec![],
                format!(
                    "Headroom after other scenario loads on {}. Candidate current conditions and concurrency still require review",
                    load.rail_id
                ),
                conditions.clone(),
            );
        }
    }
    let interfaces = w
        .interfaces
        .iter()
        .filter(|i| i.input.source_block_id == block.id || i.input.target_block_id == block.id)
        .filter(|i| i.input.interface_type != pcb_domain::functional::InterfaceType::Other)
        .map(|i| {
            store::encode(&i.input.interface_type)
                .trim_matches('"')
                .to_string()
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if !interfaces.is_empty() {
        add(
            "INTERFACES",
            Operation::Includes,
            Value::List { values: interfaces },
            Unit::None,
            true,
            vec![],
            "Approved functional interfaces; presence does not prove electrical compatibility"
                .into(),
            Conditions::default(),
        );
        add(
            "LOGIC_LEVELS",
            Operation::Unresolved,
            Value::Unknown,
            Unit::V,
            true,
            vec![],
            "VIH/VIL/VOH/VOL and peer-device levels require explicit evidence/mapping".into(),
            Conditions::default(),
        );
    }
    for key in ["OPERATING_TEMPERATURE", "PACKAGE_DIMENSIONS"] {
        if !constraints.iter().any(|c| c.parameter == key) {
            constraints.push(Constraint {
                id: format!("CRIT-{:03}", constraints.len() + 1),
                parameter: key.into(),
                operation: Operation::Unresolved,
                required: Value::Unknown,
                unit: if key == "PACKAGE_DIMENSIONS" {
                    Unit::Mm
                } else {
                    Unit::C
                },
                conditions: Conditions::default(),
                mandatory: false,
                requirement_ids: vec![],
                origin: "MISSING_CONSTRAINT".into(),
                rationale: "Project constraint not available; no fit/environment claim".into(),
            });
            unknown.push(format!("{key}: project constraint UNKNOWN"));
        }
    }
    // Explicit engineer criteria are additional constraints, never edits to approved requirements.
    for mut c in input.extra_constraints {
        c.required.validate(c.unit).map_err(|e| service::bad(e.0))?;
        pcb_domain::comparison::check_text(&c.parameter, 120).map_err(|e| service::bad(e.0))?;
        pcb_domain::comparison::check_text(&c.rationale, 2000).map_err(|e| service::bad(e.0))?;
        if c.requirement_ids
            .iter()
            .any(|id| !w.requirements.iter().any(|r| r.id == *id))
        {
            return Err(service::bad("Unknown approved requirement reference"));
        }
        c.id = format!("CRIT-{:03}", constraints.len() + 1);
        c.origin = "ENGINEER_CRITERION".into();
        constraints.push(c);
    }
    let queries = std::iter::once(format!(
        "{} {} manufacturer exact orderable part datasheet",
        block.input.name,
        store::encode(&block.input.category)
    ))
    .chain(input.preferred_manufacturers.iter().map(|m| {
        format!(
            "{m} {} official datasheet ordering information",
            block.input.name
        )
    }))
    .take(s.research.limits.max_queries)
    .collect();
    let mut plan = SearchPlan {
        id: String::new(),
        functional_block_id: block.id.clone(),
        functional_baseline_id: w.functional_baseline_id.clone().unwrap(),
        power_baseline_id: w.power_baseline_id.clone().unwrap(),
        fingerprint: w.fingerprint.clone(),
        constraints,
        queries,
        unknown_constraints: unknown,
        preferred_manufacturers: input.preferred_manufacturers,
        excluded_manufacturers: input.excluded_manufacturers,
        maximum_candidates: input.maximum_candidates,
        revision: 1,
    };
    let mut tx = s.store.pool.begin().await?;
    service::guard(&mut tx, p, &w.fingerprint).await?;
    plan.id = store::next(&mut tx, p, "CPLAN").await?;
    sqlx::query("INSERT INTO component_search_plans VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&plan.id)
        .bind(&plan.functional_block_id)
        .bind(store::encode(&plan))
        .bind(1i64)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(plan)
}
fn scenario_profile(
    records: &[pcb_domain::power::Record],
    scenario_id: &str,
    load_id: &str,
    peak: bool,
) -> Option<f64> {
    let scenario = records.iter().find_map(|r| match &r.entity {
        Entity::Scenario(s) if r.id == scenario_id => Some(s),
        _ => None,
    })?;
    let a = scenario.assignments.iter().find(|a| a.load_id == load_id)?;
    records.iter().find_map(|r| match &r.entity {
        Entity::Profile(p) if p.load_id == load_id && p.mode_id == a.mode_id => {
            if peak {
                p.peak.si(Dimension::Current)
            } else {
                p.maximum.si(Dimension::Current)
            }
        }
        _ => None,
    })
}
fn parse_unit(s: &str) -> Option<Unit> {
    serde_json::from_value(json!(s)).ok()
}
