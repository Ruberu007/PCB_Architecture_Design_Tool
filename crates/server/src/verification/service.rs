use super::*;
use pcb_domain::{
    components as cmp, functional, power, requirements::EngineeringRequirement, selection,
};
use serde::de::DeserializeOwned;
use sqlx::{Row, SqliteConnection};
#[derive(Clone)]
pub struct Inputs {
    pub ready: bool,
    pub requirements: Vec<EngineeringRequirement>,
    pub refs: Option<BaselineRefs>,
    pub component: Option<selection::Baseline>,
    pub functional: Option<functional::Baseline>,
    pub power: Option<power::Baseline>,
    pub calculation: Option<power::Calculation>,
    pub parameters: Vec<cmp::Parameter>,
    pub plans: Vec<Plan>,
    pub links: Vec<Link>,
    pub manual: Vec<ManualEvidence>,
    pub assumptions: Vec<Assumption>,
    pub power_evidence: Vec<domain::InputValue>,
    pub power_evidence_complete: bool,
}
pub fn actor(v: &str) -> Result<String, ApiError> {
    text(v, 120)?;
    Ok(format!("LOCAL_UNAUTHENTICATED:{v}"))
}
pub fn text(v: &str, max: usize) -> Result<(), ApiError> {
    domain::text(v, max).map_err(|e| bad(e.0))
}
fn parse<T: DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| bad("Invalid closed verification input"))
}
pub fn context(i: &Inputs) -> Result<engine::Context<'_>, ApiError> {
    Ok(engine::Context {
        component: i
            .component
            .as_ref()
            .ok_or_else(|| bad("Approved component architecture missing"))?,
        functional: i
            .functional
            .as_ref()
            .ok_or_else(|| bad("Approved functional baseline missing"))?,
        power: i
            .power
            .as_ref()
            .ok_or_else(|| bad("Approved power baseline missing"))?,
        calculation: i
            .calculation
            .as_ref()
            .ok_or_else(|| bad("Approved power calculation unavailable"))?,
        parameters: &i.parameters,
        links: &i.links,
        manual: &i.manual,
        assumptions: &i.assumptions,
        power_evidence: &i.power_evidence,
        power_evidence_complete: i.power_evidence_complete,
    })
}
pub async fn inputs(s: &AppState, p: Uuid) -> Result<Inputs, ApiError> {
    let selected = crate::selection::service::workspace(s, p).await?;
    let pw = crate::power::service::workspace(&s.store, p).await?;
    let component = selected.baselines.last().cloned();
    let functional = component
        .as_ref()
        .and_then(|b| {
            pw.functional
                .baselines
                .iter()
                .find(|f| f.id == b.functional_baseline_id)
        })
        .cloned();
    let power = component
        .as_ref()
        .and_then(|b| pw.baselines.iter().find(|f| f.id == b.power_baseline_id))
        .cloned();
    let ready = selected.prerequisite_met
        && component
            .as_ref()
            .is_some_and(|b| b.approval_status.starts_with("APPROVED"))
        && functional.as_ref().is_some_and(|b| b.status == "CURRENT")
        && power.as_ref().is_some_and(|b| b.status == "CURRENT");
    let requirements = selected.candidates.requirements;
    let refs = component.as_ref().map(|b| BaselineRefs {
        requirements_baseline: format!("REQBASE:{}", store::digest(&requirements)),
        architecture_id: b.architecture_id.clone(),
        functional_baseline_id: b.functional_baseline_id.clone(),
        power_baseline_id: b.power_baseline_id.clone(),
        component_baseline_id: b.id.clone(),
        component_baseline_version: b.version,
    });
    let calculation = power.as_ref().and_then(|base| {
        pw.architectures
            .iter()
            .find(|a| a.id == base.architecture_id)
            .map(|a| {
                power::engine::PowerBudgetService::calculate(
                    &base.architecture_id,
                    &base.records,
                    a.warning_margin_percent,
                )
            })
    });
    let mut parameters = component
        .as_ref()
        .map(|b| b.parameters.clone())
        .unwrap_or_default();
    for parameter in &mut parameters {
        let frozen_source = component.as_ref().and_then(|b| {
            b.sources
                .iter()
                .find(|src| src.id == parameter.input.source_id)
        });
        let current_source = selected
            .candidates
            .sources
            .iter()
            .find(|src| src.id == parameter.input.source_id);
        let current_parameter = selected
            .candidates
            .parameters
            .iter()
            .find(|v| v.id == parameter.id);
        let (tier, _, maker) = current_source
            .map(|src| s.research.registry.classify(&src.domain))
            .unwrap_or((pcb_domain::research::TrustTier::Unknown, None, None));
        let exact = component
            .as_ref()
            .and_then(|b| b.components.iter().find(|c| c.id == parameter.component_id))
            .is_some_and(|part| {
                part.identity_status == cmp::Identity::IdentityConfirmed
                    && part.source_ids.contains(&parameter.input.source_id)
                    && (tier != pcb_domain::research::TrustTier::Tier1Manufacturer
                        || maker.as_ref().is_some_and(|m| {
                            cmp::normalized_manufacturer(m)
                                == cmp::normalized_manufacturer(&part.input.manufacturer)
                        }))
            });
        if !exact
            || !matches!(
                tier,
                pcb_domain::research::TrustTier::Tier1Manufacturer
                    | pcb_domain::research::TrustTier::Tier2AuthorizedDistributor
            )
            || current_parameter.is_none_or(|q| {
                q.revision != parameter.revision || q.review_status != cmp::Review::Reviewed
            })
            || current_source.zip(frozen_source).is_none_or(|(a, b)| {
                matches!(
                    a.status,
                    pcb_domain::research::SourceStatus::Rejected
                        | pcb_domain::research::SourceStatus::Unavailable
                        | pcb_domain::research::SourceStatus::Stale
                        | pcb_domain::research::SourceStatus::Error
                ) || a.content_hash != b.content_hash
                    || a.document_revision != b.document_revision
                    || a.content_hash.as_deref() != Some(parameter.evidence.source_hash.as_str())
            })
        {
            parameter.review_status = cmp::Review::NeedsInvestigation;
            parameter.evidence.review_status =
                pcb_domain::research::EvidenceReview::NeedsClarification;
        }
        parameter.source_authority = tier;
    }
    let mut links = store::all::<Link>(&s.store, p, "requirement_implementation_links").await?;
    if let (Some(fb), Some(cb)) = (&functional, &component) {
        for allocation in &fb.allocations {
            if requirements
                .iter()
                .any(|r| r.id == allocation.input.requirement_id)
            {
                links.push(Link{id:format!("DERIVED:{}",allocation.id),input:LinkInput{requirement_id:allocation.input.requirement_id.clone(),implementation_type:domain::ImplementationType::FunctionalBlock,implementation_id:allocation.input.block_id.clone(),relationship:"Existing approved M5 requirement allocation (not duplicated in verification storage)".into(),evidence_ids:allocation.input.evidence_ids.clone(),rationale:allocation.input.reason.clone()},revision:allocation.revision,actor:"EXISTING_APPROVED_BASELINE".into(),origin:"M5_DERIVED".into(),created_at:fb.created_at.clone()});
            }
        }
        for allocation in &cb.allocations {
            for requirement in requirements.iter().filter(|req| {
                fb.blocks.iter().any(|b| {
                    b.id == allocation.input.block_id && b.input.requirement_ids.contains(&req.id)
                })
            }) {
                links.push(Link {
                    id: format!("DERIVED:{}:{}", allocation.id, requirement.id),
                    input: LinkInput {
                        requirement_id: requirement.id.clone(),
                        implementation_type: domain::ImplementationType::ComponentSelection,
                        implementation_id: allocation.input.selection_id.clone(),
                        relationship: "Existing frozen M8 component/block allocation".into(),
                        evidence_ids: allocation.input.evidence_ids.clone(),
                        rationale: allocation.input.rationale.clone(),
                    },
                    revision: allocation.revision,
                    actor: "EXISTING_APPROVED_BASELINE".into(),
                    origin: "M8_DERIVED".into(),
                    created_at: allocation.created_at.clone(),
                });
            }
        }
    }
    // Inspect existing typed M6 records for referenced M3 evidence; never create claims.
    fn references(v: &Value, ids: &mut std::collections::HashSet<String>, missing: &mut bool) {
        match v {
            Value::Object(map) => {
                if let Some(Value::Array(eids)) = map.get("evidence_ids") {
                    ids.extend(eids.iter().filter_map(Value::as_str).map(str::to_string));
                    if map.get("origin").and_then(Value::as_str) == Some("MANUFACTURER_EVIDENCE")
                        && eids.is_empty()
                    {
                        *missing = true;
                    }
                }
                for value in map.values() {
                    references(value, ids, missing);
                }
            }
            Value::Array(list) => {
                for value in list {
                    references(value, ids, missing);
                }
            }
            _ => {}
        }
    }
    let mut eids = std::collections::HashSet::new();
    let mut missing = false;
    if let Some(base) = &power {
        references(
            &serde_json::to_value(&base.records).map_err(|_| bad("Invalid frozen power input"))?,
            &mut eids,
            &mut missing,
        );
    }
    let research = s.store.research_workspace(p).await?;
    let mut power_evidence = vec![];
    for id in eids {
        // The source lookup depends on the matched evidence; Option::zip would lose that binding.
        #[allow(clippy::manual_option_zip)]
        let valid = research.evidence.iter().find(|e| e.id == id).and_then(|e| {
            research
                .sources
                .iter()
                .find(|src| src.id == e.source_id)
                .filter(|src| {
                    e.review_status == pcb_domain::research::EvidenceReview::Approved
                        && src.status == pcb_domain::research::SourceStatus::Approved
                        && src.content_hash.as_deref() == Some(e.source_hash.as_str())
                        && matches!(
                            s.research.registry.classify(&src.domain).0,
                            pcb_domain::research::TrustTier::Tier1Manufacturer
                                | pcb_domain::research::TrustTier::Tier2AuthorizedDistributor
                        )
                        && e.requirement_links.iter().all(|l| {
                            requirements.iter().any(|r| {
                                r.id == l.requirement_id && r.content_revision == l.content_revision
                            })
                        })
                })
                .map(|src| (e, src))
        });
        if let Some((e, src)) = valid {
            power_evidence.push(domain::InputValue {
                reference: id,
                label: format!("Reviewed M3 power evidence: {}", e.claim),
                value: cmp::Value::Unknown,
                unit: cmp::Unit::None,
                conditions: cmp::Conditions::default(),
                source_hash: Some(e.source_hash.clone()),
                document_revision: src.document_revision.clone(),
            });
        } else {
            missing = true;
        }
    }
    power_evidence.sort_by(|a, b| a.reference.cmp(&b.reference));
    Ok(Inputs {
        power_evidence,
        power_evidence_complete: !missing,
        ready,
        requirements,
        refs,
        component,
        functional,
        power,
        calculation,
        parameters,
        plans: store::all(&s.store, p, "verification_plans").await?,
        links,
        manual: store::all(&s.store, p, "verification_manual_evidence").await?,
        assumptions: store::all(&s.store, p, "verification_assumptions").await?,
    })
}
pub fn dependency(req: &EngineeringRequirement, plan: Option<&Plan>, i: &Inputs) -> String {
    let relevant_links = i
        .links
        .iter()
        .filter(|l| l.input.requirement_id == req.id)
        .collect::<Vec<_>>();
    let mut ids = std::collections::HashSet::new();
    if let (Ok(ctx), Some(plan)) = (context(i), plan) {
        for check in &plan.input.planned_checks {
            for s in engine::mapped_selections(&req.id, check, &ctx) {
                ids.insert(s.id.clone());
            }
            if let Some(peer) = &check.peer_selection_id {
                ids.insert(peer.clone());
            }
        }
    }
    let selections = i
        .component
        .as_ref()
        .map(|b| {
            b.selections
                .iter()
                .filter(|s| ids.contains(&s.id))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let parts = selections
        .iter()
        .map(|s| s.input.component_id.as_str())
        .collect::<std::collections::HashSet<_>>();
    let parameters = i
        .parameters
        .iter()
        .filter(|p| parts.contains(p.component_id.as_str()))
        .collect::<Vec<_>>();
    let power_related = plan.is_some_and(|p| {
        p.input.scope == domain::Scope::PowerArchitectureLevel
            || p.input.planned_checks.iter().any(|c| {
                matches!(
                    c.check_type,
                    domain::CheckType::PowerBudget
                        | domain::CheckType::BatteryRuntime
                        | domain::CheckType::VoltageCompatibility
                        | domain::CheckType::CurrentCapability
                )
            })
    });
    store::digest(&(
        engine::VERSION,
        req,
        plan,
        relevant_links,
        plan.map(|p| {
            i.requirements
                .iter()
                .filter(|r| {
                    p.input
                        .planned_checks
                        .iter()
                        .any(|c| c.requirement_ids.contains(&r.id))
                })
                .collect::<Vec<_>>()
        }),
        selections,
        parameters,
        if power_related {
            i.power.as_ref()
        } else {
            None
        },
        i.manual
            .iter()
            .filter(|e| e.input.requirement_ids.contains(&req.id))
            .collect::<Vec<_>>(),
        i.assumptions
            .iter()
            .filter(|a| a.input.requirement_ids.contains(&req.id))
            .collect::<Vec<_>>(),
        i.functional.as_ref().map(|f| &f.interfaces),
        (&i.power_evidence, i.power_evidence_complete),
    ))
}
pub async fn workspace(s: &AppState, p: Uuid) -> Result<Workspace, ApiError> {
    let i = inputs(s, p).await?;
    let fingerprint = store::fingerprint(&mut *s.store.pool.acquire().await?, p, s).await?;
    let review_stamp = store::review_stamp(&mut *s.store.pool.acquire().await?, p).await?;
    let reviews = store::all::<Review>(&s.store, p, "verification_review_records").await?;
    let mut runs = store::runs(s, p).await?;
    for run in &mut runs {
        for result in &mut run.results {
            let req = i
                .requirements
                .iter()
                .find(|r| r.id == result.requirement_id);
            let plan = i.plans.iter().find(|p| p.id == result.plan_id);
            if !i.ready
                || run.fingerprint != fingerprint
                || req.is_none_or(|req| result.dependency_fingerprint != dependency(req, plan, &i))
            {
                result.execution_state = "STALE".into();
            }
            if let Some(review) = reviews.iter().rev().find(|r| {
                r.fingerprint == run.fingerprint
                    && r.input.verification_id.as_deref() == Some(result.id.as_str())
                    && r.input.action != ReviewAction::Comment
            }) {
                result.reviewed_status = match review.input.action {
                    ReviewAction::Reviewed
                    | ReviewAction::AcceptRisk
                    | ReviewAction::Exception
                    | ReviewAction::AcknowledgeWarning => ReviewStatus::Reviewed,
                    ReviewAction::RequestReverification => {
                        result.execution_state = "STALE".into();
                        ReviewStatus::NeedsReverification
                    }
                    _ => ReviewStatus::PendingReview,
                };
            }
        }
        if run.fingerprint != fingerprint && run.status == "COMPLETED" {
            run.status = "STALE".into();
        }
    }
    let latest = runs.iter().rev().find(|r| !r.results.is_empty());
    let results = latest.map(|r| r.results.clone()).unwrap_or_default();
    let calculations = latest.map(|r| r.calculations.clone()).unwrap_or_default();
    let mut issues = latest.map(|r| r.issues.clone()).unwrap_or_default();
    for issue in &mut issues {
        if let Some(review) = reviews.iter().rev().find(|r| {
            r.fingerprint == fingerprint
                && r.input.action != ReviewAction::Comment
                && (r.input.issue_id.as_deref() == Some(issue.id.as_str())
                    || r.input.verification_id.as_deref() == Some(issue.verification_id.as_str()))
        }) {
            issue.status = match review.input.action {
                ReviewAction::Exception | ReviewAction::AcceptRisk => "ACCEPTED_RISK",
                ReviewAction::UnderReview | ReviewAction::RequestReverification => "UNDER_REVIEW",
                _ => "OPEN",
            }
            .into();
        }
    }
    let coverage = engine::coverage(&i.requirements, &i.plans, &results);
    let mut baselines = baselines(s, p).await?;
    let last = baselines.last().map(|b| b.version);
    for b in &mut baselines {
        if Some(b.version) != last {
            b.approval_status = "SUPERSEDED".into();
        } else if b.run.results.iter().any(|v| {
            i.requirements
                .iter()
                .find(|r| r.id == v.requirement_id)
                .is_none_or(|r| {
                    v.dependency_fingerprint
                        != dependency(r, i.plans.iter().find(|p| p.id == v.plan_id), &i)
                })
        }) || b.fingerprint != fingerprint
            || !i.ready
            || reviews.iter().any(|r| {
                r.fingerprint == b.fingerprint
                    && r.input.action == ReviewAction::RequestReverification
                    && b.run
                        .results
                        .iter()
                        .any(|v| r.input.verification_id.as_deref() == Some(v.id.as_str()))
            })
        {
            b.approval_status = "STALE".into();
        }
    }
    let mut ai_suggestions =
        store::all::<AiSuggestion>(&s.store, p, "verification_ai_suggestions").await?;
    for a in &mut ai_suggestions {
        if a.fingerprint != fingerprint {
            a.status = "STALE".into();
        }
    }
    let implementation_options = options(&i);
    let selections = i
        .component
        .as_ref()
        .map(|b| b.selections.clone())
        .unwrap_or_default();
    let components = i
        .component
        .as_ref()
        .map(|b| b.components.clone())
        .unwrap_or_default();
    let sources = i
        .component
        .as_ref()
        .map(|b| b.sources.clone())
        .unwrap_or_default();
    let blocks = i
        .functional
        .as_ref()
        .map(|b| b.blocks.clone())
        .unwrap_or_default();
    let interfaces = i
        .functional
        .as_ref()
        .map(|b| b.interfaces.clone())
        .unwrap_or_default();
    Ok(Workspace{prerequisite_met:i.ready,prerequisite_message:if i.ready{"Current approved requirement/architecture/functional/power/component revisions loaded"}else{"A current human-approved component architecture and matching approved upstream baselines are required to run verification. Planning and historical inspection remain available"}.into(),fingerprint,review_stamp,baseline_refs:i.refs,requirements:i.requirements,plans:i.plans,links:i.links,evidence:i.manual,assumptions:i.assumptions,reviews,runs,results,calculations,issues,coverage,baselines,ai_suggestions,selections,components,parameters:i.parameters,sources,blocks,interfaces,implementation_options})
}
fn options(i: &Inputs) -> Vec<(String, String)> {
    let mut out = vec![];
    if let Some(c) = &i.component {
        out.push((c.architecture_id.clone(), "ARCHITECTURE".into()));
        out.extend(
            c.selections
                .iter()
                .map(|s| (s.id.clone(), "COMPONENT_SELECTION".into())),
        );
    }
    if let Some(f) = &i.functional {
        out.extend(
            f.blocks
                .iter()
                .map(|b| (b.id.clone(), "FUNCTIONAL_BLOCK".into())),
        );
        out.extend(
            f.interfaces
                .iter()
                .map(|b| (b.id.clone(), "INTERFACE".into())),
        );
    }
    if let Some(p) = &i.power {
        out.extend(p.records.iter().filter_map(|r| match r.entity {
            power::Entity::Rail(_) => Some((r.id.clone(), "POWER_RAIL".into())),
            power::Entity::Source(_) => Some((r.id.clone(), "POWER_SOURCE".into())),
            _ => None,
        }));
        out.push((p.calculation.id.clone(), "CALCULATION".into()));
    }
    out.extend(
        i.manual
            .iter()
            .map(|e| (e.id.clone(), "TEST_RECORD".into())),
    );
    out
}
fn requirement<'a>(i: &'a Inputs, id: &str) -> Result<&'a EngineeringRequirement, ApiError> {
    i.requirements
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| bad("Unknown current approved requirement"))
}
fn references(i: &Inputs, ids: &[String]) -> Result<(), ApiError> {
    if ids.is_empty()
        || ids.len() > 64
        || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len()
    {
        return Err(bad(
            "At least one bounded approved requirement reference is required",
        ));
    }
    for id in ids {
        requirement(i, id)?;
    }
    Ok(())
}
fn conditions(v: &cmp::Conditions) -> Result<(), ApiError> {
    for range in [v.temperature, v.supply_voltage].into_iter().flatten() {
        if range.iter().any(|n| !n.is_finite()) || range[0] > range[1] {
            return Err(bad("Invalid operating condition range"));
        }
    }
    for value in [&v.operating_mode, &v.supply_domain].into_iter().flatten() {
        text(value, 200)?;
    }
    if v.notes.len() > 4000 {
        return Err(bad("Condition notes exceed bounds"));
    }
    Ok(())
}
pub(crate) fn validate_plan(i: &Inputs, input: &PlanInput) -> Result<(), ApiError> {
    let req = requirement(i, &input.requirement_id)?;
    domain::planning::validate_plan(req, input).map_err(|e| bad(e.0))?;
    for evidence in &input.required_evidence {
        text(&evidence.evidence_type, 200)?;
        text(&evidence.rationale, 4000)?;
        conditions(&evidence.required_conditions)?;
    }
    let generated = domain::planning::generate(requirement(i, &input.requirement_id)?);
    for spec in &input.planned_checks {
        if let Some(base) = generated.planned_checks.iter().find(|c| c.key == spec.key)
            && matches!(base.expected, cmp::Value::Unknown)
            && spec.expected != base.expected
        {
            let grounded = spec
                .requirement_ids
                .iter()
                .filter(|id| **id != input.requirement_id)
                .any(|id| {
                    i.requirements
                        .iter()
                        .find(|r| r.id == *id)
                        .is_some_and(|r| {
                            let other = domain::planning::generate(r);
                            other.planned_checks.iter().any(|c| {
                                c.key == "PRIMARY"
                                    && c.parameter == spec.parameter
                                    && c.expected == spec.expected
                                    && c.unit == spec.unit
                                    && c.operation == spec.operation
                            })
                        })
                });
            if !grounded {
                return Err(bad(
                    "Supplemental acceptance must match a linked current approved requirement's typed criterion, parameter, operation and unit",
                ));
            }
        }
        references(i, &spec.requirement_ids)?;
        conditions(&spec.conditions)?;
        conditions(&spec.peer_conditions)?;
        let unique = spec
            .selection_ids
            .iter()
            .collect::<std::collections::HashSet<_>>();
        if unique.len() != spec.selection_ids.len() {
            return Err(bad(
                "Duplicate selection references would double-count physical instances",
            ));
        }
        for id in spec
            .selection_ids
            .iter()
            .chain(spec.peer_selection_id.iter())
        {
            if !i
                .component
                .as_ref()
                .is_some_and(|b| b.selections.iter().any(|s| s.id == *id))
            {
                return Err(bad("Unknown approved component selection"));
            }
        }
        if let Some(id) = &spec.implementation_id
            && !options(i).iter().any(|(key, _)| key == id)
        {
            return Err(bad("Unknown approved implementation record"));
        }
    }
    Ok(())
}
async fn write_plan(
    c: &mut SqliteConnection,
    p: Uuid,
    input: PlanInput,
    old: Option<&Plan>,
    actor: &str,
    revision: i64,
) -> Result<String, ApiError> {
    let id = if let Some(v) = old {
        v.id.clone()
    } else {
        store::next(c, p, "VPLAN").await?
    };
    let record = Plan {
        id: id.clone(),
        project_id: p.to_string(),
        input,
        requirement_revision: revision,
        revision: old.map_or(1, |v| v.revision + 1),
        actor: actor.into(),
        created_at: old.map(|v| v.created_at.clone()).unwrap_or_else(now),
        updated_at: now(),
        origin: if old.is_some() {
            "ENGINEER_REVIEWED"
        } else {
            "RULE_GENERATED"
        }
        .into(),
    };
    sqlx::query("INSERT INTO verification_plans VALUES (?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET revision=excluded.revision,snapshot=excluded.snapshot").bind(p.to_string()).bind(&id).bind(&record.input.requirement_id).bind(record.revision).bind(store::encode(&record)).execute(&mut *c).await?;
    sqlx::query("DELETE FROM verification_evidence_requirements WHERE project_id=? AND plan_id=?")
        .bind(p.to_string())
        .bind(&id)
        .execute(&mut *c)
        .await?;
    for item in &record.input.required_evidence {
        let eid = store::next(c, p, "VEQ").await?;
        sqlx::query("INSERT INTO verification_evidence_requirements VALUES (?,?,?,?)")
            .bind(p.to_string())
            .bind(eid)
            .bind(&id)
            .bind(store::encode(item))
            .execute(&mut *c)
            .await?;
    }
    store::audit(
        c,
        p,
        "PLAN",
        &id,
        "SAVE",
        actor,
        &record.input.rationale,
        &record,
    )
    .await?;
    Ok(id)
}
pub async fn generate(s: &AppState, p: Uuid, m: GenerateInput) -> Result<Vec<String>, ApiError> {
    let i = inputs(s, p).await?;
    if i.requirements.is_empty() {
        return Err(bad("Approve engineering requirements before planning"));
    }
    let who = actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let mut ids = vec![];
    for req in &i.requirements {
        if let Some(plan) = i.plans.iter().find(|v| {
            v.input.requirement_id == req.id && v.requirement_revision == req.content_revision
        }) {
            ids.push(plan.id.clone());
            continue;
        }
        let old = i.plans.iter().find(|v| v.input.requirement_id == req.id);
        ids.push(
            write_plan(
                &mut tx,
                p,
                domain::planning::generate(req),
                old,
                &who,
                req.content_revision,
            )
            .await?,
        );
    }
    tx.commit().await?;
    Ok(ids)
}
pub async fn plan(
    s: &AppState,
    p: Uuid,
    id: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    let input: PlanInput = parse(m.input)?;
    validate_plan(&i, &input)?;
    let who = actor(&m.actor)?;
    let old = if let Some(id) = id {
        Some(
            i.plans
                .iter()
                .find(|v| v.id == id)
                .ok_or_else(|| bad("Plan not found"))?,
        )
    } else {
        None
    };
    if old.is_some_and(|v| Some(v.revision) != m.expected_revision)
        || id.is_none()
            && i.plans
                .iter()
                .any(|v| v.input.requirement_id == input.requirement_id)
    {
        return Err(bad(
            "Plan exists or revision changed; edit the current record",
        ));
    }
    let req = requirement(&i, &input.requirement_id)?;
    if old.is_some_and(|v| v.input.requirement_id != input.requirement_id) {
        return Err(bad(
            "A plan cannot be reassigned to a different requirement",
        ));
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let id = write_plan(&mut tx, p, input, old, &who, req.content_revision).await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn link(
    s: &AppState,
    p: Uuid,
    id: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    let input: LinkInput = parse(m.input)?;
    requirement(&i, &input.requirement_id)?;
    text(&input.relationship, 2000)?;
    text(&input.rationale, 4000)?;
    let expected = serde_json::to_value(input.implementation_type).expect("enum");
    if !options(&i)
        .iter()
        .any(|(id, kind)| id == &input.implementation_id && kind == expected.as_str().unwrap())
    {
        return Err(bad(
            "Unknown or mismatched implementation type in approved baselines",
        ));
    }
    validate_evidence_refs(&i, &input.evidence_ids)?;
    let old=id.map(|id|i.links.iter().find(|l|l.id==id&&l.origin=="ENGINEER_ADDED").ok_or_else(||bad("Only stored engineer links can be edited; upstream allocations remain unchanged"))).transpose()?;
    if old.is_some_and(|l| Some(l.revision) != m.expected_revision) {
        return Err(bad("Link revision changed"));
    }
    if i.links.iter().any(|l| {
        Some(l.id.as_str()) != id
            && l.input.requirement_id == input.requirement_id
            && l.input.implementation_type == input.implementation_type
            && l.input.implementation_id == input.implementation_id
    }) {
        return Err(bad("Equivalent implementation mapping already exists"));
    }
    let who = actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let id = if let Some(old) = old {
        old.id.clone()
    } else {
        store::next(&mut tx, p, "VLINK").await?
    };
    let record = Link {
        id: id.clone(),
        input,
        revision: old.map_or(1, |v| v.revision + 1),
        actor: who.clone(),
        origin: "ENGINEER_ADDED".into(),
        created_at: now(),
    };
    sqlx::query("INSERT INTO requirement_implementation_links VALUES (?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET requirement_id=excluded.requirement_id,snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&id).bind(&record.input.requirement_id).bind(store::encode(&record)).bind(record.revision).execute(&mut *tx).await?;
    store::audit(
        &mut tx,
        p,
        "LINK",
        &id,
        "SAVE",
        &who,
        &record.input.rationale,
        &record,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
pub fn validate_evidence_refs(i: &Inputs, ids: &[String]) -> Result<(), ApiError> {
    if ids.len() > 64
        || ids.iter().any(|id| {
            !i.parameters
                .iter()
                .any(|p| p.evidence.id == *id && p.review_status == cmp::Review::Reviewed)
                && !i
                    .manual
                    .iter()
                    .any(|e| e.evidence.id == *id && e.review_status == ReviewStatus::Reviewed)
        })
    {
        return Err(bad("Unknown or unreviewed evidence reference"));
    }
    Ok(())
}
fn valid_date(v: &str) -> bool {
    let parts = v.split('-').collect::<Vec<_>>();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<usize>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    year >= 1970 && (1..=12).contains(&month) && day > 0 && day <= days[month - 1]
}
pub async fn evidence(
    s: &AppState,
    p: Uuid,
    id: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    let input: ManualEvidenceInput = parse(m.input)?;
    references(&i, &input.requirement_ids)?;
    conditions(&input.conditions)?;
    text(&input.parameter, 160)?;
    text(&input.description, 6000)?;
    text(&input.engineer, 120)?;
    text(&input.report_reference, 2000)?;
    input.value.validate(input.unit).map_err(|e| bad(e.0))?;
    if !valid_date(&input.date) {
        return Err(bad(
            "Evidence date must be an actual YYYY-MM-DD calendar date",
        ));
    }
    if let Some(v) = &input.attachment_reference {
        text(v, 2000)?;
    }
    if matches!(input.unit, cmp::Unit::Percent) && input.value.numbers().iter().any(|v| *v > 100.) {
        return Err(bad(
            "Percentage measurements must be within 0..100; use a clearly named ratio for other quantities",
        ));
    }
    let Some(baseline) = &i.component else {
        return Err(bad(
            "Manual evidence needs an existing approved component subject revision",
        ));
    };
    if input.subject_baseline != format!("{}@{}", baseline.id, baseline.version) {
        return Err(bad(
            "Manual evidence must identify the exact component baseline subject revision",
        ));
    }
    if input.evidence_type == domain::EvidenceType::CertificationRecord
        && (input.method != domain::Method::Certification
            || input.scope != domain::Scope::RegulatoryLevel)
    {
        return Err(bad(
            "Product certification records require certification method and regulatory scope",
        ));
    }
    let old = id
        .map(|id| {
            i.manual
                .iter()
                .find(|e| e.id == id)
                .ok_or_else(|| bad("Manual evidence not found in this project"))
        })
        .transpose()?;
    if old.is_some_and(|e| Some(e.revision) != m.expected_revision) {
        return Err(bad("Evidence revision changed"));
    }
    let who = actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let eid = if let Some(old) = old {
        old.id.clone()
    } else {
        store::next(&mut tx, p, "VMEAS").await?
    };
    let sid = if let Some(old) = old {
        old.source.id.clone()
    } else {
        store::next(&mut tx, p, "VSRC").await?
    };
    let ev_id = if let Some(old) = old {
        old.evidence.id.clone()
    } else {
        store::next(&mut tx, p, "VEVID").await?
    };
    let revision = old.map_or(1, |e| e.revision + 1);
    let hash = store::digest(&input);
    use pcb_domain::research as r;
    let source=r::EngineeringSource{id:sid.clone(),project_id:p,title:input.description.chars().take(160).collect(),publisher:Some(format!("Engineer-recorded external evidence: {}",input.engineer)),manufacturer:None,url:format!("local-record://{p}/{eid}"),canonical_url:format!("local-record://{p}/{eid}"),domain:"local-engineer-record".into(),source_type:if input.evidence_type==domain::EvidenceType::CertificationRecord{r::SourceType::RegulatoryDocument}else{r::SourceType::Other},trust_tier:r::TrustTier::Unknown,document_number:Some(input.report_reference.clone()),document_revision:Some(format!("Manual record revision {revision}")),publication_date:Some(input.date.clone()),retrieved_at:None,content_hash:Some(hash.clone()),status:r::SourceStatus::ReviewRequired,error_summary:Some("External attachment unavailable; metadata-only engineer declaration, not manufacturer retrieval".into()),requirement_ids:input.requirement_ids.clone(),revision,created_at:old.map(|e|e.source.created_at.clone()).unwrap_or_else(now),updated_at:now()};
    let evidence = r::EngineeringEvidence {
        id: ev_id.clone(),
        project_id: p,
        source_id: sid.clone(),
        requirement_links: input
            .requirement_ids
            .iter()
            .filter_map(|id| {
                i.requirements
                    .iter()
                    .find(|r| r.id == *id)
                    .map(|req| r::EvidenceRequirementLink {
                        requirement_id: id.clone(),
                        content_revision: req.content_revision,
                    })
            })
            .collect(),
        claim: input.description.clone(),
        claim_type: if input.scope == domain::Scope::RegulatoryLevel {
            r::ClaimType::Regulatory
        } else {
            r::ClaimType::Context
        },
        support_level: r::SupportLevel::Related,
        extracted_value: None,
        unit: Some(input.unit.symbol().into()),
        evidence_text: format!(
            "Engineer-recorded {:?} on {} for {}: {:?} {}. Report reference: {}. Conditions: {:?}. Performed assertion: {}",
            input.evidence_type,
            input.date,
            input.subject_baseline,
            input.value,
            input.unit.symbol(),
            input.report_reference,
            input.conditions,
            input.performed
        ),
        locator: r::EvidenceLocator {
            section: Some("Engineer-recorded metadata; attachment unavailable".into()),
            ..Default::default()
        },
        extraction_method: r::ExtractionMethod::EngineerAdded,
        confidence: pcb_domain::requirements::Confidence::Low,
        review_status: r::EvidenceReview::PendingReview,
        source_hash: hash,
        source_chunk_index: 0,
        revision,
        created_at: old
            .map(|e| e.evidence.created_at.clone())
            .unwrap_or_else(now),
        updated_at: now(),
    };
    let record = ManualEvidence {
        id: eid.clone(),
        input,
        source,
        evidence,
        revision,
        review_status: ReviewStatus::PendingReview,
        actor: who.clone(),
        reviewed_at: None,
        review_rationale: None,
        created_at: old.map(|e| e.created_at.clone()).unwrap_or_else(now),
        attachment_status: "UNAVAILABLE_METADATA_ONLY".into(),
    };
    sqlx::query("INSERT INTO verification_manual_sources VALUES (?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot").bind(p.to_string()).bind(&sid).bind(store::encode(&record.source)).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO verification_manual_evidence VALUES (?,?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&eid).bind(&sid).bind(&ev_id).bind(store::encode(&record)).bind(revision).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM verification_evidence_links WHERE project_id=? AND evidence_id=?")
        .bind(p.to_string())
        .bind(&eid)
        .execute(&mut *tx)
        .await?;
    for id in &record.input.requirement_ids {
        sqlx::query("INSERT INTO verification_evidence_links VALUES (?,?,?)")
            .bind(p.to_string())
            .bind(&eid)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    store::audit(
        &mut tx,
        p,
        "MANUAL_EVIDENCE",
        &eid,
        "SAVE_PENDING_REVIEW",
        &who,
        &record.input.description,
        &record,
    )
    .await?;
    tx.commit().await?;
    Ok(eid)
}
pub async fn review_evidence(
    s: &AppState,
    p: Uuid,
    id: &str,
    m: EvidenceReviewInput,
) -> Result<(), ApiError> {
    let i = inputs(s, p).await?;
    let mut record = i
        .manual
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| bad("Manual evidence not found"))?;
    if record.revision != m.expected_revision {
        return Err(bad("Manual evidence revision changed"));
    }
    let who = actor(&m.actor)?;
    text(&m.rationale, 4000)?;
    if m.status == ReviewStatus::Reviewed
        && (!record.input.performed
            || matches!(record.input.value, cmp::Value::Unknown)
            || record.input.conditions.notes.trim().is_empty())
    {
        return Err(bad(
            "Reviewed observations require a performed-test/inspection assertion, actual value and documented procedure/conditions; an external reference alone is insufficient",
        ));
    }
    record.revision += 1;
    record.review_status = m.status;
    record.actor = who.clone();
    record.reviewed_at = Some(now());
    record.review_rationale = Some(m.rationale.clone());
    record.evidence.revision = record.revision;
    record.evidence.updated_at = now();
    record.evidence.review_status = if m.status == ReviewStatus::Reviewed {
        pcb_domain::research::EvidenceReview::Approved
    } else if m.status == ReviewStatus::Rejected {
        pcb_domain::research::EvidenceReview::Rejected
    } else {
        pcb_domain::research::EvidenceReview::NeedsClarification
    };
    record.source.status = if m.status == ReviewStatus::Reviewed {
        pcb_domain::research::SourceStatus::Approved
    } else {
        pcb_domain::research::SourceStatus::ReviewRequired
    };
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    sqlx::query(
        "UPDATE verification_manual_evidence SET snapshot=?,revision=? WHERE project_id=? AND id=?",
    )
    .bind(store::encode(&record))
    .bind(record.revision)
    .bind(p.to_string())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE verification_manual_sources SET snapshot=? WHERE project_id=? AND id=?")
        .bind(store::encode(&record.source))
        .bind(p.to_string())
        .bind(&record.source.id)
        .execute(&mut *tx)
        .await?;
    store::audit(
        &mut tx,
        p,
        "MANUAL_EVIDENCE",
        id,
        "REVIEW",
        &who,
        &m.rationale,
        &record,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn assumption(
    s: &AppState,
    p: Uuid,
    id: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    let input: AssumptionInput = parse(m.input)?;
    references(&i, &input.requirement_ids)?;
    text(&input.description, 4000)?;
    text(&input.source, 2000)?;
    text(&input.impact, 4000)?;
    let who = actor(&m.actor)?;
    let old = id
        .map(|id| {
            i.assumptions
                .iter()
                .find(|a| a.id == id)
                .ok_or_else(|| bad("Assumption not found"))
        })
        .transpose()?;
    if old.is_some_and(|a| Some(a.revision) != m.expected_revision) {
        return Err(bad("Assumption revision changed"));
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let aid = if let Some(old) = old {
        old.id.clone()
    } else {
        store::next(&mut tx, p, "VASSUME").await?
    };
    let record = Assumption {
        id: aid.clone(),
        input,
        revision: old.map_or(1, |a| a.revision + 1),
        actor: who.clone(),
        created_at: now(),
    };
    sqlx::query("INSERT INTO verification_assumptions VALUES (?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&aid).bind(store::encode(&record)).bind(record.revision).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM verification_assumption_links WHERE project_id=? AND assumption_id=?")
        .bind(p.to_string())
        .bind(&aid)
        .execute(&mut *tx)
        .await?;
    for id in &record.input.requirement_ids {
        sqlx::query("INSERT INTO verification_assumption_links VALUES (?,?,?)")
            .bind(p.to_string())
            .bind(&aid)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    store::audit(
        &mut tx,
        p,
        "ASSUMPTION",
        &aid,
        "SAVE",
        &who,
        &record.input.description,
        &record,
    )
    .await?;
    tx.commit().await?;
    Ok(aid)
}
pub async fn result(s: &AppState, p: Uuid, id: &str) -> Result<VerificationResult, ApiError> {
    let w = workspace(s, p).await?;
    w.runs
        .into_iter()
        .flat_map(|r| r.results)
        .find(|r| r.id == id)
        .ok_or_else(|| bad("Verification result not found in this project"))
}
pub async fn review(s: &AppState, p: Uuid, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let mut input: ReviewInput = parse(m.input)?;
    text(&input.rationale, 6000)?;
    let who = actor(&m.actor)?;
    if input.requirement_ids.is_empty()
        || input
            .requirement_ids
            .iter()
            .any(|id| !w.requirements.iter().any(|r| r.id == *id))
    {
        return Err(bad("Review must reference current approved requirements"));
    }
    if let Some(issue) = &input.issue_id {
        let issue = w
            .issues
            .iter()
            .find(|i| i.id == *issue)
            .ok_or_else(|| bad("Review issue is not current in this project"))?;
        if input
            .verification_id
            .as_ref()
            .is_some_and(|id| *id != issue.verification_id)
        {
            return Err(bad("Issue does not belong to the reviewed result"));
        }
        input.verification_id = Some(issue.verification_id.clone());
    }
    let result = w
        .results
        .iter()
        .find(|r| Some(&r.id) == input.verification_id.as_ref())
        .ok_or_else(|| bad("Review a current verification result"))?;
    if result.execution_state != "COMPLETED"
        || !input.requirement_ids.contains(&result.requirement_id)
    {
        return Err(bad("Stale/not-run results cannot be reviewed as current"));
    }
    if matches!(
        input.action,
        ReviewAction::Exception | ReviewAction::AcceptRisk
    ) {
        text(input.known_risk.as_deref().unwrap_or(""), 4000)?;
        text(input.corrective_action.as_deref().unwrap_or(""), 4000)?;
        if result.outcome == Outcome::Fail && input.action != ReviewAction::Exception {
            return Err(bad(
                "Confirmed FAIL needs an explicit engineering exception; risk acknowledgment does not erase failure",
            ));
        }
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let id = store::next(&mut tx, p, "VREVIEW").await?;
    let record = Review {
        id: id.clone(),
        input,
        fingerprint: w.fingerprint,
        revision: 1,
        actor: who.clone(),
        created_at: now(),
    };
    sqlx::query("INSERT INTO verification_review_records VALUES (?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(&record.input.verification_id)
        .bind(&record.input.issue_id)
        .bind(store::encode(&record))
        .bind(record.revision)
        .execute(&mut *tx)
        .await?;
    store::audit(
        &mut tx,
        p,
        "REVIEW",
        &id,
        "APPEND",
        &who,
        &record.input.rationale,
        &record,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn history(s: &AppState, p: Uuid) -> Result<Vec<Value>, ApiError> {
    if s.store.get(p).await?.is_none() {
        return Err(bad("Unknown project"));
    }
    Ok(sqlx::query("SELECT * FROM verification_audit_events WHERE project_id=? ORDER BY rowid").bind(p.to_string()).fetch_all(&s.store.pool).await?.iter().map(|r|json!({"id":r.get::<String,_>("id"),"entity_id":r.get::<String,_>("entity_id"),"entity_kind":r.get::<String,_>("entity_kind"),"action":r.get::<String,_>("action"),"actor":r.get::<String,_>("actor"),"rationale":r.get::<String,_>("rationale"),"snapshot":serde_json::from_str::<Value>(&r.get::<String,_>("snapshot")).unwrap_or(Value::Null),"created_at":r.get::<String,_>("created_at")})).collect())
}
async fn baseline_items<T: DeserializeOwned>(
    s: &AppState,
    p: Uuid,
    id: &str,
    version: i64,
    kind: &str,
) -> Result<Vec<T>, ApiError> {
    sqlx::query_scalar::<_,String>("SELECT snapshot FROM verification_baseline_items WHERE project_id=? AND baseline_id=? AND version=? AND entity_kind=? ORDER BY rowid").bind(p.to_string()).bind(id).bind(version).bind(kind).fetch_all(&s.store.pool).await?.iter().map(|v|store::decode(v)).collect()
}
async fn baselines(s: &AppState, p: Uuid) -> Result<Vec<Baseline>, ApiError> {
    let rows = sqlx::query(
        "SELECT * FROM verification_baseline_revisions WHERE project_id=? ORDER BY version",
    )
    .bind(p.to_string())
    .fetch_all(&s.store.pool)
    .await?;
    let mut out = vec![];
    for r in rows {
        let id: String = r.get("id");
        let version: i64 = r.get("version");
        let run_id: String = r.get("run_id");
        let mut run = store::run(s, p, &run_id).await?;
        let reviews: Vec<Review> = baseline_items(s, p, &id, version, "reviews").await?;
        for result in &mut run.results {
            if reviews
                .iter()
                .any(|v| v.input.verification_id.as_deref() == Some(result.id.as_str()))
            {
                result.reviewed_status = ReviewStatus::Reviewed;
            }
        }
        out.push(Baseline {
            id: id.clone(),
            project_id: p.to_string(),
            version,
            run_id,
            fingerprint: r.get("fingerprint"),
            approval_status: r.get("status"),
            actor: r.get("actor"),
            rationale: r.get("rationale"),
            approved_at: r.get("approved_at"),
            run,
            plans: baseline_items(s, p, &id, version, "plans").await?,
            links: baseline_items(s, p, &id, version, "links").await?,
            reviews,
            assumptions: baseline_items(s, p, &id, version, "assumptions").await?,
            manual_evidence: baseline_items(s, p, &id, version, "manual_evidence").await?,
        });
    }
    Ok(out)
}
#[allow(clippy::too_many_arguments)]
async fn freeze<T: Serialize>(
    c: &mut SqliteConnection,
    p: Uuid,
    id: &str,
    version: i64,
    kind: &str,
    entity: &str,
    value: &T,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO verification_baseline_items VALUES (?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(id)
        .bind(version)
        .bind(kind)
        .bind(entity)
        .bind(store::encode(value))
        .execute(c)
        .await?;
    Ok(())
}
pub async fn approve(s: &AppState, p: Uuid, m: ApprovalInput) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let who = actor(&m.actor)?;
    text(&m.rationale, 6000)?;
    if !w.prerequisite_met
        || !m.acknowledged
        || m.expected_fingerprint != w.fingerprint
        || m.expected_review_stamp != w.review_stamp
    {
        return Err(bad(
            "Current baselines, exact input/review revisions and explicit human acknowledgment are required",
        ));
    }
    let run = w
        .runs
        .iter()
        .find(|r| r.id == m.run_id && r.status == "COMPLETED" && r.fingerprint == w.fingerprint)
        .ok_or_else(|| bad("Approve a completed current consistent verification run"))?;
    if run.results.len() != w.requirements.len()
        || run.results.iter().any(|r| {
            r.execution_state != "COMPLETED" || r.reviewed_status != ReviewStatus::Reviewed
        })
    {
        return Err(bad(
            "Every approved requirement needs a current evaluated and explicitly reviewed result",
        ));
    }
    for result in &run.results {
        if result.outcome != Outcome::Pass
            && !w
                .reviews
                .iter()
                .rev()
                .find(|r| {
                    r.fingerprint == w.fingerprint
                        && r.input.verification_id.as_deref() == Some(result.id.as_str())
                        && r.input.action != ReviewAction::Comment
                })
                .is_some_and(|r| {
                    r.input.action == ReviewAction::Exception
                        && r.input
                            .known_risk
                            .as_ref()
                            .is_some_and(|v| !v.trim().is_empty())
                        && r.input
                            .corrective_action
                            .as_ref()
                            .is_some_and(|v| !v.trim().is_empty())
                })
        {
            return Err(bad(
                "Every FAIL, WARNING or NOT_VERIFIED result requires an explicit current exception with risk and corrective action; approval cannot change the result",
            ));
        }
    }
    if w.baselines
        .last()
        .is_some_and(|b| b.run_id == run.id && b.approval_status.starts_with("APPROVED"))
    {
        return Err(bad("This exact verification report is already approved"));
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint, s).await?;
    if store::review_stamp(&mut tx, p).await? != w.review_stamp {
        return Err(bad("Review decisions changed before approval"));
    }
    let committed: Option<i64> = sqlx::query_scalar(
        "SELECT MAX(version) FROM verification_baseline_revisions WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_one(&mut *tx)
    .await?;
    if committed != w.baselines.last().map(|b| b.version) {
        return Err(ApiError(axum::http::StatusCode::CONFLICT,"VERIFICATION_BASELINE_CHANGED","A verification report was approved concurrently; refresh before approving another revision".into()));
    }
    let id = if let Some(b) = w.baselines.first() {
        b.id.clone()
    } else {
        let id = store::next(&mut tx, p, "VBASE").await?;
        sqlx::query("INSERT INTO verification_baselines VALUES (?,?)")
            .bind(p.to_string())
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        id
    };
    let version = committed.map_or(1, |v| v + 1);
    let status = if run.results.iter().any(|r| r.outcome != Outcome::Pass) {
        "APPROVED_WITH_EXCEPTIONS"
    } else {
        "APPROVED"
    };
    sqlx::query("INSERT INTO verification_baseline_revisions VALUES (?,?,?,?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(version)
        .bind(&run.id)
        .bind(&w.fingerprint)
        .bind(&w.review_stamp)
        .bind(status)
        .bind(&who)
        .bind(&m.rationale)
        .bind(now())
        .execute(&mut *tx)
        .await?;
    macro_rules! items {
        ($kind:literal,$values:expr) => {
            for record in $values {
                freeze(&mut tx, p, &id, version, $kind, &record.id, record).await?;
            }
        };
    }
    items!("plans", &w.plans);
    items!("links", &w.links);
    items!(
        "reviews",
        w.reviews.iter().filter(|r| r.fingerprint == w.fingerprint
            && run
                .results
                .iter()
                .any(|v| r.input.verification_id.as_deref() == Some(v.id.as_str())))
    );
    items!("assumptions", &w.assumptions);
    items!("manual_evidence", &w.evidence);
    store::audit(&mut tx,p,"BASELINE",&id,"APPROVE",&who,&m.rationale,&json!({"version":version,"run_id":run.id,"status":status,"original_outcomes_preserved":true})).await?;
    tx.commit().await?;
    Ok(id)
}
