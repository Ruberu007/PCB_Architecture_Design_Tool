use super::*;
use pcb_domain::{
    components::{Identity, Review as CandidateReview, Status as Check, Value as ParameterValue},
    selection::engine,
};
use serde::de::DeserializeOwned;
use sqlx::{Row, SqliteConnection};
fn actor(label: &str) -> Result<String, ApiError> {
    text(label, 120).map_err(|e| bad(e.0))?;
    Ok(format!("LOCAL_UNAUTHENTICATED:{label}"))
}
fn check_text(v: &str, max: usize) -> Result<(), ApiError> {
    text(v, max).map_err(|e| bad(e.0))
}
fn parse<T: DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| bad("Invalid typed component selection input"))
}
pub async fn workspace(s: &AppState, p: Uuid) -> Result<Workspace, ApiError> {
    let candidates = crate::components::service::workspace(s, p).await?;
    let power = crate::power::service::workspace(&s.store, p).await?;
    let candidate_baseline_id = candidates
        .baselines
        .iter()
        .rev()
        .find(|b| b.status == "CURRENT")
        .map(|b| b.id.clone());
    let prerequisite_met = candidates.prerequisite_met && candidate_baseline_id.is_some();
    let (upstream_stamp, technical_stamp, fingerprint) =
        store::fingerprints(&mut *s.store.pool.acquire().await?, p).await?;
    let selections = store::all::<Selection>(&s.store, p, "component_selections").await?;
    let allocations = store::all::<Allocation>(&s.store, p, "component_block_allocations").await?;
    let decisions = store::all::<Decision>(&s.store, p, "component_selection_decisions").await?;
    let alternatives = store::all::<Alternative>(&s.store, p, "component_alternatives").await?;
    let dependencies =
        store::all::<Dependency>(&s.store, p, "component_integration_dependencies").await?;
    let exceptions = store::all::<Exception>(&s.store, p, "component_selection_exceptions").await?;
    let issue_reviews =
        store::all::<IssueReview>(&s.store, p, "component_selection_issue_reviews").await?;
    let fb = power
        .functional
        .baselines
        .iter()
        .rev()
        .find(|b| b.status == "CURRENT")
        .or_else(|| power.functional.baselines.last());
    let pb = power.baselines.iter().rev().find(|b| b.status == "CURRENT");
    let mut validation = engine::evaluate(&engine::Context {
        upstream_stamp: &upstream_stamp,
        ready: prerequisite_met,
        blocks: &candidates.blocks,
        functional_dependencies: fb.map(|b| b.dependencies.as_slice()).unwrap_or(&[]),
        interfaces: &candidates.interfaces,
        components: &candidates.components,
        candidates: &candidates.candidates,
        parameters: &candidates.parameters,
        evaluations: &candidates.evaluations,
        selections: &selections,
        allocations: &allocations,
        alternatives: &alternatives,
        dependencies: &dependencies,
        exceptions: &exceptions,
        reviews: &issue_reviews,
        power: pb,
        technical_stamp: &technical_stamp,
    });
    validation.fingerprint = fingerprint.clone();
    let mut saved_validations =
        store::all::<Validation>(&s.store, p, "component_selection_validations").await?;
    for v in &mut saved_validations {
        if v.fingerprint != fingerprint || !prerequisite_met {
            v.status = "STALE".into();
        }
    }
    let mut ai_reviews =
        store::all::<AiReview>(&s.store, p, "component_selection_ai_reviews").await?;
    for r in &mut ai_reviews {
        if r.fingerprint != fingerprint || !prerequisite_met {
            r.status = "STALE".into();
        }
    }
    let mut baselines = baselines(s, p).await?;
    let last = baselines.last().map(|b| b.version);
    for b in &mut baselines {
        if Some(b.version) != last {
            b.approval_status = "SUPERSEDED".into();
        } else if b.fingerprint != fingerprint || !prerequisite_met {
            b.approval_status = "STALE".into();
        }
    }
    Ok(Workspace{prerequisite_met,prerequisite_message:if prerequisite_met{"Current reviewed candidates and approved engineering baselines loaded"}else{"Current selected architecture, functional/power baselines and reviewed Milestone 7 candidate baseline are required"}.into(),fingerprint,upstream_stamp,technical_stamp,candidate_baseline_id,architecture_id:fb.map(|b|b.architecture_id.clone()),instances:selections.iter().filter(|s|engine::active(s)).flat_map(pcb_domain::selection::instances).collect(),candidates,selections,allocations,decisions,alternatives,dependencies,exceptions,issue_reviews,validation,saved_validations,baselines,ai_reviews})
}
fn ready(w: &Workspace) -> Result<(), ApiError> {
    if !w.prerequisite_met {
        Err(bad(&w.prerequisite_message))
    } else {
        Ok(())
    }
}
fn selected<'a>(w: &'a Workspace, id: &str) -> Result<&'a Selection, ApiError> {
    w.selections
        .iter()
        .find(|x| {
            x.id == id
                && !x.deleted
                && !matches!(
                    x.input.status,
                    SelectionStatus::Superseded | SelectionStatus::Rejected
                )
        })
        .ok_or_else(|| bad("Unknown or inactive project selection"))
}
fn block(w: &Workspace, id: &str) -> Result<(), ApiError> {
    if !w.candidates.blocks.iter().any(|b| b.id == id) {
        return Err(bad("Use a block from the approved functional baseline"));
    }
    Ok(())
}
fn evidence(w: &Workspace, ids: &[String], component: Option<&str>) -> Result<(), ApiError> {
    if ids.len() > 64 {
        return Err(bad("Evidence reference limit exceeded"));
    }
    for id in ids {
        if !w.candidates.parameters.iter().any(|p| {
            p.evidence.id == *id
                && p.review_status == CandidateReview::Reviewed
                && component.is_none_or(|c| p.component_id == c)
                && w.candidates.sources.iter().any(|s| {
                    s.id == p.input.source_id
                        && s.content_hash.as_deref() == Some(p.evidence.source_hash.as_str())
                })
        }) {
            return Err(bad(
                "Evidence must reference a current reviewed parameter for the relevant component",
            ));
        }
    }
    Ok(())
}
fn candidate(w: &Workspace, id: &str) -> Result<(), ApiError> {
    if !w
        .candidates
        .components
        .iter()
        .any(|c| c.id == id && c.identity_status == Identity::IdentityConfirmed)
    {
        return Err(bad(
            "Component must have a confirmed exact manufacturer identity",
        ));
    }
    let baseline = w
        .candidates
        .baselines
        .iter()
        .rev()
        .find(|b| Some(&b.id) == w.candidate_baseline_id.as_ref())
        .ok_or_else(|| bad("No current reviewed candidate baseline"))?;
    if !baseline.candidates.iter().any(|c| {
        c.component_id == id
            && matches!(
                c.status,
                CandidateReview::Reviewed | CandidateReview::NeedsInvestigation
            )
    }) || !w.candidates.candidates.iter().any(|c| {
        c.component_id == id
            && matches!(
                c.status,
                CandidateReview::Reviewed | CandidateReview::NeedsInvestigation
            )
    }) {
        return Err(bad(
            "Select a reviewed non-rejected candidate from the current candidate baseline",
        ));
    }
    Ok(())
}
fn selection_rules(
    w: &Workspace,
    v: &SelectionInput,
    existing: Option<&str>,
) -> Result<(), ApiError> {
    pcb_domain::selection::selection_input(v).map_err(|e| bad(e.0))?;
    candidate(w, &v.component_id)?;
    evidence(w, &v.evidence_ids, Some(&v.component_id))?;
    if v.status == SelectionStatus::Selected {
        if w.selections.iter().any(|s| {
            engine::active(s)
                && Some(s.id.as_str()) != existing
                && s.input.component_id == v.component_id
        }) {
            return Err(bad(
                "Component type already selected; edit quantity or allocate it to another block",
            ));
        }
        let eval = w
            .candidates
            .evaluations
            .iter()
            .filter(|e| e.component_id == v.component_id && e.status == "CURRENT")
            .collect::<Vec<_>>();
        if (eval.is_empty()
            || eval
                .iter()
                .any(|e| e.results.iter().any(|r| r.status != Check::Pass)))
            && !v.acknowledged_unknowns
        {
            return Err(bad(
                "Explicit acknowledgment and rationale required for missing evidence, warnings or failures",
            ));
        }
    }
    if v.origin == Origin::AiRecommendationAccepted
        && !w.candidates.recommendations.iter().any(|r| {
            r.status != "STALE" && r.input.recommended_component_ids.contains(&v.component_id)
        })
    {
        return Err(bad("No current AI recommendation for this candidate"));
    }
    for r in &v.reference_designators {
        if w.selections.iter().any(|s| {
            engine::active(s)
                && Some(s.id.as_str()) != existing
                && s.input.reference_designators.contains(r)
        }) {
            return Err(bad(
                "Reference designator already assigned to another physical selection",
            ));
        }
    }
    Ok(())
}
fn notes(values: &[String]) -> Result<(), ApiError> {
    if values.len() > 32 {
        return Err(bad("Too many decision notes"));
    }
    for v in values {
        check_text(v, 2000)?;
    }
    Ok(())
}
pub async fn mutate(
    s: &AppState,
    p: Uuid,
    kind: &str,
    id: Option<&str>,
    m: Mutation,
    deleted: bool,
) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    if m.expected_fingerprint != w.fingerprint {
        return Err(bad("Selection input fingerprint changed"));
    }
    let who = actor(&m.actor)?;
    let (table, prefix) = store::table(kind)?;
    if matches!(kind, "decisions" | "exceptions" | "issue-reviews") && id.is_some() {
        return Err(bad(
            "Decisions, exceptions and issue reviews are append-only; record a new decision",
        ));
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint).await?;
    let old: Option<Value> = if let Some(id) = id {
        sqlx::query_scalar::<_, String>(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=? AND id=?"
        ))
        .bind(p.to_string())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .map(|s| store::decode(&s))
        .transpose()?
    } else {
        None
    };
    if id.is_some() && old.is_none() {
        return Err(bad("Selection record not found in this project"));
    }
    if let Some(old) = &old
        && (old["deleted"] == true || old["revision"].as_i64() != m.expected_revision)
    {
        return Err(bad("Record revision changed or record was removed"));
    }
    let eid = if let Some(id) = id {
        id.to_string()
    } else {
        store::next(&mut tx, p, prefix).await?
    };
    let rev = old
        .as_ref()
        .and_then(|v| v["revision"].as_i64())
        .unwrap_or(0)
        + 1;
    let created = old
        .as_ref()
        .and_then(|v| v["created_at"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(now);
    macro_rules! save {
        ($input:expr,$sel:expr,$comp:expr,$block:expr,$stamp:expr,$reason:expr) => {{
            let record = Record {
                id: eid.clone(),
                project_id: p.to_string(),
                input: $input,
                revision: rev,
                upstream_stamp: $stamp,
                actor: who.clone(),
                created_at: created.clone(),
                updated_at: now(),
                deleted,
            };
            store::write(&mut tx, p, kind, &eid, $sel, $comp, $block, &record).await?;
            store::audit(
                &mut tx,
                p,
                kind,
                &eid,
                if deleted {
                    "REMOVE"
                } else if id.is_some() {
                    "EDIT"
                } else {
                    "CREATE"
                },
                &who,
                $reason,
                &record,
            )
            .await?;
        }};
    }
    match kind {
        "selections" => {
            let mut v: SelectionInput = parse(m.input)?;
            if let Some(old) = &old {
                if old["input"]["component_id"] != v.component_id {
                    return Err(bad(
                        "Use the explicit replacement workflow to change a selected MPN",
                    ));
                }
                if old["input"]["status"] == "SUPERSEDED" {
                    return Err(bad("Superseded selections are immutable"));
                }
            }
            if deleted || v.status == SelectionStatus::Rejected {
                check_text(&v.rationale, 4000)?;
                if id.is_none() {
                    return Err(bad("Reject an existing project selection"));
                }
            } else {
                selection_rules(&w, &v, id)?;
            }
            let reason = v.rationale.clone();
            let comp = v.component_id.clone();
            if deleted {
                v.status = SelectionStatus::Rejected;
            }
            let decision = DecisionInput {
                selection_id: eid.clone(),
                decision_type: if deleted || v.status == SelectionStatus::Rejected {
                    DecisionType::RejectComponent
                } else if v.status != SelectionStatus::Selected {
                    DecisionType::RequestRevalidation
                } else if id.is_some() {
                    DecisionType::ChangeComponent
                } else {
                    DecisionType::SelectComponent
                },
                rationale: reason.clone(),
                alternatives_considered: vec![],
                tradeoffs: vec![],
                known_risks: if v.acknowledged_unknowns {
                    vec!["Explicitly acknowledged unresolved candidate compatibility; see unchanged evaluations".into()]
                } else {
                    vec![]
                },
                unresolved_questions: vec![],
                evidence_ids: v.evidence_ids.clone(),
            };
            save!(
                v,
                None,
                Some(comp.as_str()),
                None,
                w.upstream_stamp.clone(),
                &reason
            );
            write_decision(&mut tx, p, decision, &who, &w.upstream_stamp).await?;
        }
        "allocations" => {
            let v: AllocationInput = parse(m.input)?;
            let sel = selected(&w, &v.selection_id)?;
            block(&w, &v.block_id)?;
            check_text(&v.rationale, 4000)?;
            check_text(&v.capability_description, 4000)?;
            evidence(&w, &v.evidence_ids, Some(&sel.input.component_id))?;
            if v.status == AllocationStatus::Implemented && v.evidence_ids.is_empty() {
                return Err(bad(
                    "Implemented allocation requires reviewed capability evidence; quantity does not establish channel coverage",
                ));
            }
            if v.status == AllocationStatus::NotApplicable {
                return Err(bad(
                    "Use an explicit block exception for a required function that is not applicable",
                ));
            }
            if w.allocations.iter().any(|a| {
                !a.deleted
                    && Some(a.id.as_str()) != id
                    && a.input.selection_id == v.selection_id
                    && a.input.block_id == v.block_id
            }) {
                return Err(bad("Duplicate selection-to-block allocation"));
            }
            let reason = v.rationale.clone();
            let sid = v.selection_id.clone();
            let bid = v.block_id.clone();
            save!(
                v,
                Some(sid.as_str()),
                None,
                Some(bid.as_str()),
                engine::related_stamp(&w.upstream_stamp, sel),
                &reason
            );
        }
        "decisions" => {
            let v: DecisionInput = parse(m.input)?;
            selected(&w, &v.selection_id)?;
            check_text(&v.rationale, 4000)?;
            for list in [
                &v.alternatives_considered,
                &v.tradeoffs,
                &v.known_risks,
                &v.unresolved_questions,
            ] {
                notes(list)?;
            }
            for id in &v.alternatives_considered {
                if !w.candidates.components.iter().any(|c| c.id == *id) {
                    return Err(bad("Unknown considered component identity"));
                }
            }
            evidence(&w, &v.evidence_ids, None)?;
            let reason = v.rationale.clone();
            let sid = v.selection_id.clone();
            save!(
                v,
                Some(sid.as_str()),
                None,
                None,
                w.upstream_stamp.clone(),
                &reason
            );
        }
        "alternatives" => {
            let v: AlternativeInput = parse(m.input)?;
            let sel = selected(&w, &v.selection_id)?;
            candidate(&w, &v.component_id)?;
            if v.component_id == sel.input.component_id {
                return Err(bad("Primary component cannot be its own alternative"));
            }
            check_text(&v.rationale, 4000)?;
            notes(&v.substitution_constraints)?;
            evidence(&w, &v.evidence_ids, None)?;
            if v.status == AlternativeStatus::Stale {
                return Err(bad("Stale is calculated from engineering revisions"));
            }
            if w.alternatives.iter().any(|a| {
                !a.deleted
                    && Some(a.id.as_str()) != id
                    && a.input.selection_id == v.selection_id
                    && a.input.component_id == v.component_id
            }) {
                return Err(bad("Duplicate alternative"));
            }
            if v.classification == Substitution::DropInCandidate {
                for key in [
                    "PINOUT",
                    "PACKAGE_DIMENSIONS",
                    "SUPPLY_VOLTAGE",
                    "IO_VOLTAGE",
                    "INTERFACES",
                    "PERFORMANCE",
                    "THERMAL_REQUIREMENTS",
                    "EXTERNAL_COMPONENTS",
                    "FIRMWARE_IMPLICATIONS",
                ] {
                    let pairs = w
                        .candidates
                        .parameters
                        .iter()
                        .filter(|p| {
                            p.input.parameter == key
                                && p.review_status == CandidateReview::Reviewed
                                && v.evidence_ids.contains(&p.evidence.id)
                        })
                        .collect::<Vec<_>>();
                    if !pairs.iter().any(|a| {
                        a.component_id == sel.input.component_id
                            && !matches!(a.input.value, ParameterValue::Unknown)
                            && pairs.iter().any(|b| {
                                b.component_id == v.component_id
                                    && b.input.value == a.input.value
                                    && b.input.unit == a.input.unit
                                    && b.input.conditions == a.input.conditions
                            })
                    }) {
                        return Err(bad(
                            "Drop-in candidate needs reviewed matching primary/alternative evidence for pinout, package, supplies, interfaces, performance, thermal, external components and firmware",
                        ));
                    }
                }
            }
            let sid = v.selection_id.clone();
            let cid = v.component_id.clone();
            let reason = v.rationale.clone();
            let dtype = if v.status == AlternativeStatus::ApprovedAlternative {
                Some(DecisionType::ApproveAlternative)
            } else if v.status == AlternativeStatus::Rejected {
                Some(DecisionType::RejectAlternative)
            } else {
                None
            };
            save!(
                v,
                Some(sid.as_str()),
                Some(cid.as_str()),
                None,
                w.upstream_stamp.clone(),
                &reason
            );
            if let Some(decision_type) = dtype {
                write_decision(
                    &mut tx,
                    p,
                    DecisionInput {
                        selection_id: sid,
                        decision_type,
                        rationale: reason,
                        alternatives_considered: vec![cid],
                        tradeoffs: vec![],
                        known_risks: vec![
                            "Approved alternative is not a guaranteed drop-in replacement".into(),
                        ],
                        unresolved_questions: vec![],
                        evidence_ids: vec![],
                    },
                    &who,
                    &w.upstream_stamp,
                )
                .await?;
            }
        }
        "dependencies" => {
            let v: DependencyInput = parse(m.input)?;
            let sel = selected(&w, &v.selection_id)?;
            check_text(&v.description, 4000)?;
            check_text(&v.rationale, 4000)?;
            evidence(&w, &v.evidence_ids, None)?;
            if let Some(key) = &v.requirement_key {
                let requirement = w
                    .validation
                    .integration
                    .iter()
                    .find(|d| d.key == *key && d.selection_id == v.selection_id)
                    .ok_or_else(|| bad("Unknown exact integration requirement"))?;
                if requirement.related_block_id != v.related_block_id {
                    return Err(bad("Review must match the integration requirement block"));
                }
            }
            if let Some(b) = &v.related_block_id {
                block(&w, b)?;
            }
            if let Some(sid) = &v.related_selection_id {
                selected(&w, sid)?;
            }
            if let Some(aid) = &v.allocation_id {
                let a = w
                    .allocations
                    .iter()
                    .find(|a| a.id == *aid && !a.deleted)
                    .ok_or_else(|| bad("Unknown actual allocation"))?;
                if v.related_block_id
                    .as_ref()
                    .is_some_and(|b| a.input.block_id != *b)
                    || v.related_selection_id
                        .as_ref()
                        .is_some_and(|s| a.input.selection_id != *s)
                {
                    return Err(bad(
                        "Dependency allocation must match its related block and component",
                    ));
                }
            }
            if matches!(
                v.status,
                IntegrationStatus::Satisfied | IntegrationStatus::NotApplicable
            ) && (v.evidence_ids.is_empty() || (!v.integrated && v.allocation_id.is_none()))
            {
                return Err(bad(
                    "Satisfied/not-applicable dependency needs reviewed evidence and an actual allocation or justified integrated implementation",
                ));
            }
            if v.integrated {
                evidence(&w, &v.evidence_ids, Some(&sel.input.component_id))?;
                if v.related_selection_id
                    .as_ref()
                    .is_some_and(|id| id != &v.selection_id)
                {
                    return Err(bad(
                        "Integrated implementation cannot establish compatibility with a different physical selection",
                    ));
                }
                if let Some(block) = &v.related_block_id
                    && matches!(
                        v.status,
                        IntegrationStatus::Satisfied | IntegrationStatus::NotApplicable
                    )
                    && !w.allocations.iter().any(|a| {
                        !a.deleted
                            && a.input.selection_id == sel.id
                            && a.input.block_id == *block
                            && a.input.status == AllocationStatus::Implemented
                            && a.upstream_stamp == engine::related_stamp(&w.upstream_stamp, sel)
                    })
                {
                    return Err(bad(
                        "Integrated inter-block dependency needs a current implemented allocation of the same physical component to the related block",
                    ));
                }
            }
            let sid = v.selection_id.clone();
            let bid = v.related_block_id.clone();
            let reason = v.rationale.clone();
            save!(
                v,
                Some(sid.as_str()),
                None,
                bid.as_deref(),
                engine::related_stamp(&w.upstream_stamp, sel),
                &reason
            );
        }
        "exceptions" => {
            let v: ExceptionInput = parse(m.input)?;
            check_text(&v.exception_type, 120)?;
            check_text(&v.technical_justification, 4000)?;
            check_text(&v.known_risk, 4000)?;
            check_text(&v.corrective_action, 4000)?;
            let issue = w
                .validation
                .issues
                .iter()
                .find(|i| i.key == v.issue_key)
                .ok_or_else(|| bad("Exception must reference a current detected issue"))?;
            if !issue.waivable || v.selection_id != issue.selection_id {
                return Err(bad(
                    "This issue cannot be waived or selection does not match",
                ));
            }
            if v.requirement_ids
                .iter()
                .any(|id| !w.candidates.requirements.iter().any(|r| r.id == *id))
                || issue
                    .requirement_ids
                    .iter()
                    .any(|id| !v.requirement_ids.contains(id))
            {
                return Err(bad(
                    "Exception must preserve all failed requirement references",
                ));
            }
            let sid = v.selection_id.clone();
            let reason = v.technical_justification.clone();
            save!(
                v,
                sid.as_deref(),
                None,
                None,
                w.technical_stamp.clone(),
                &reason
            );
        }
        "issue-reviews" => {
            let v: IssueReviewInput = parse(m.input)?;
            check_text(&v.rationale, 4000)?;
            if !w.validation.issues.iter().any(|i| i.key == v.issue_key) {
                return Err(bad("Unknown current engineering issue"));
            }
            if matches!(
                v.status,
                IssueStatus::Resolved | IssueStatus::NotApplicable | IssueStatus::AcceptedRisk
            ) {
                return Err(bad(
                    "Resolve the underlying engineering input or record a controlled exception; a review cannot clear a deterministic issue",
                ));
            }
            let reason = v.rationale.clone();
            save!(v, None, None, None, w.technical_stamp.clone(), &reason);
        }
        _ => return Err(bad("Unknown selection record kind")),
    }
    tx.commit().await?;
    Ok(eid)
}
async fn write_decision(
    c: &mut SqliteConnection,
    p: Uuid,
    input: DecisionInput,
    who: &str,
    stamp: &str,
) -> Result<(), ApiError> {
    let id = store::next(c, p, "SDEC").await?;
    let sid = input.selection_id.clone();
    let reason = input.rationale.clone();
    let record = Record {
        id: id.clone(),
        project_id: p.to_string(),
        input,
        revision: 1,
        upstream_stamp: stamp.into(),
        actor: who.into(),
        created_at: now(),
        updated_at: now(),
        deleted: false,
    };
    store::write(c, p, "decisions", &id, Some(&sid), None, None, &record).await?;
    store::audit(c, p, "decisions", &id, "CREATE", who, &reason, &record).await
}
pub async fn replace(s: &AppState, p: Uuid, id: &str, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    let old = selected(&w, id)?;
    if m.expected_fingerprint != w.fingerprint || m.expected_revision != Some(old.revision) {
        return Err(bad("Selection changed before replacement"));
    }
    let input: SelectionInput = parse(m.input)?;
    if input.component_id == old.input.component_id {
        return Err(bad(
            "Use edit quantity/role for the same component identity",
        ));
    }
    selection_rules(&w, &input, Some(id))?;
    let who = actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint).await?;
    let mut superseded = old.clone();
    superseded.input.status = SelectionStatus::Superseded;
    superseded.revision += 1;
    superseded.updated_at = now();
    store::write(
        &mut tx,
        p,
        "selections",
        id,
        None,
        Some(&old.input.component_id),
        None,
        &superseded,
    )
    .await?;
    store::audit(
        &mut tx,
        p,
        "selections",
        id,
        "SUPERSEDE",
        &who,
        &input.rationale,
        &superseded,
    )
    .await?;
    let new_id = store::next(&mut tx, p, "SEL").await?;
    let component_id = input.component_id.clone();
    let rationale = input.rationale.clone();
    let evidence_ids = input.evidence_ids.clone();
    let new = Record {
        id: new_id.clone(),
        project_id: p.to_string(),
        input,
        revision: 1,
        upstream_stamp: w.upstream_stamp.clone(),
        actor: who.clone(),
        created_at: now(),
        updated_at: now(),
        deleted: false,
    };
    store::write(
        &mut tx,
        p,
        "selections",
        &new_id,
        None,
        Some(&component_id),
        None,
        &new,
    )
    .await?;
    store::audit(
        &mut tx,
        p,
        "selections",
        &new_id,
        "REPLACE",
        &who,
        &rationale,
        &new,
    )
    .await?;
    write_decision(&mut tx,p,DecisionInput{selection_id:new_id.clone(),decision_type:DecisionType::ChangeComponent,rationale:format!("Replaces {id}: {rationale}"),alternatives_considered:vec![old.input.component_id.clone()],tradeoffs:vec![],known_risks:vec![],unresolved_questions:vec!["Allocations, integration and power impacts require fresh review; prior records retained".into()],evidence_ids},&who,&w.upstream_stamp).await?;
    tx.commit().await?;
    Ok(new_id)
}
pub async fn validate(s: &AppState, p: Uuid) -> Result<Validation, ApiError> {
    let w = workspace(s, p).await?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint).await?;
    let mut v = w.validation;
    v.id = store::next(&mut tx, p, "SVAL").await?;
    v.created_at = now();
    sqlx::query("INSERT INTO component_selection_validations VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&v.id)
        .bind(&v.fingerprint)
        .bind(store::encode(&v))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(v)
}
pub async fn history(s: &AppState, p: Uuid) -> Result<Vec<Value>, ApiError> {
    s.store
        .get(p)
        .await?
        .ok_or_else(|| bad("Unknown project"))?;
    Ok(sqlx::query("SELECT id,entity_id,entity_kind,action,actor,rationale,snapshot,created_at FROM component_selection_audit_events WHERE project_id=? ORDER BY rowid").bind(p.to_string()).fetch_all(&s.store.pool).await?.iter().map(|r|json!({"id":r.get::<String,_>("id"),"entity_id":r.get::<String,_>("entity_id"),"entity_kind":r.get::<String,_>("entity_kind"),"action":r.get::<String,_>("action"),"actor":r.get::<String,_>("actor"),"rationale":r.get::<String,_>("rationale"),"snapshot":serde_json::from_str::<Value>(&r.get::<String,_>("snapshot")).unwrap_or(Value::Null),"created_at":r.get::<String,_>("created_at")})).collect())
}
async fn items<T: DeserializeOwned>(
    s: &AppState,
    p: Uuid,
    id: &str,
    version: i64,
    kind: &str,
) -> Result<Vec<T>, ApiError> {
    sqlx::query_scalar::<_,String>("SELECT snapshot FROM component_baseline_items WHERE project_id=? AND baseline_id=? AND version=? AND entity_kind=? ORDER BY rowid").bind(p.to_string()).bind(id).bind(version).bind(kind).fetch_all(&s.store.pool).await?.iter().map(|v|store::decode(v)).collect()
}
async fn baselines(s: &AppState, p: Uuid) -> Result<Vec<Baseline>, ApiError> {
    let rows = sqlx::query(
        "SELECT * FROM component_baseline_revisions WHERE project_id=? ORDER BY version",
    )
    .bind(p.to_string())
    .fetch_all(&s.store.pool)
    .await?;
    let mut out = vec![];
    for r in rows {
        let id: String = r.get("id");
        let version: i64 = r.get("version");
        out.push(Baseline {
            id: id.clone(),
            project_id: p.to_string(),
            version,
            fingerprint: r.get("fingerprint"),
            architecture_id: r.get("architecture_id"),
            functional_baseline_id: r.get("functional_baseline_id"),
            power_baseline_id: r.get("power_baseline_id"),
            candidate_baseline_id: r.get("candidate_baseline_id"),
            approval_status: r.get("approval_status"),
            approved_by: r.get("actor"),
            approved_at: r.get("approved_at"),
            rationale: r.get("rationale"),
            validation: store::decode(&r.get::<String, _>("validation"))?,
            selections: items(s, p, &id, version, "selections").await?,
            allocations: items(s, p, &id, version, "allocations").await?,
            alternatives: items(s, p, &id, version, "alternatives").await?,
            dependencies: items(s, p, &id, version, "dependencies").await?,
            decisions: items(s, p, &id, version, "decisions").await?,
            exceptions: items(s, p, &id, version, "exceptions").await?,
            components: items(s, p, &id, version, "components").await?,
            parameters: items(s, p, &id, version, "parameters").await?,
            evaluations: items(s, p, &id, version, "evaluations").await?,
            sources: items(s, p, &id, version, "sources").await?,
            identity_evidence: items(s, p, &id, version, "identity_evidence").await?,
        });
    }
    Ok(out)
}
// One explicit field per audit/issue column keeps snapshot writes reviewable.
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
    sqlx::query("INSERT INTO component_baseline_items VALUES (?,?,?,?,?,?)")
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
pub async fn approve(s: &AppState, p: Uuid, m: Approval) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    let who = actor(&m.actor)?;
    check_text(&m.rationale, 4000)?;
    if !m.acknowledged || m.expected_fingerprint != w.fingerprint || !w.validation.can_approve {
        return Err(bad(
            "Approval requires current validated engineering inputs, explicit acknowledgment and all blocking issues resolved or controlled exceptions",
        ));
    }
    let validation = w
        .saved_validations
        .iter()
        .rev()
        .find(|v| v.status == "CURRENT" && v.fingerprint == w.fingerprint && v.can_approve)
        .ok_or_else(|| {
            bad("Run validation on the current component architecture before approval")
        })?;
    if w.baselines.last().is_some_and(|b| {
        b.fingerprint == w.fingerprint && b.approval_status.starts_with("APPROVED")
    }) {
        return Err(bad("These exact inputs are already approved"));
    }
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint).await?;
    let committed_version: Option<i64> = sqlx::query_scalar(
        "SELECT MAX(version) FROM component_baseline_revisions WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_one(&mut *tx)
    .await?;
    if committed_version != w.baselines.last().map(|b| b.version) {
        return Err(ApiError(axum::http::StatusCode::CONFLICT,"BASELINE_CHANGED","A component baseline was approved concurrently; refresh its revision before another approval".into()));
    }
    let id = if let Some(b) = w.baselines.first() {
        b.id.clone()
    } else {
        let id = store::next(&mut tx, p, "COMPBASE").await?;
        sqlx::query("INSERT INTO component_architecture_baselines VALUES (?,?)")
            .bind(p.to_string())
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        id
    };
    let version = w.baselines.last().map_or(1, |b| b.version + 1);
    let status = if validation
        .issues
        .iter()
        .any(|i| i.blocking && i.exception_id.is_some())
    {
        "APPROVED_WITH_EXCEPTIONS"
    } else {
        "APPROVED"
    };
    sqlx::query("INSERT INTO component_baseline_revisions VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(version)
        .bind(&w.fingerprint)
        .bind(
            w.architecture_id
                .as_deref()
                .ok_or_else(|| bad("Missing architecture"))?,
        )
        .bind(w.candidates.functional_baseline_id.as_deref().unwrap())
        .bind(w.candidates.power_baseline_id.as_deref().unwrap())
        .bind(w.candidate_baseline_id.as_deref().unwrap())
        .bind(status)
        .bind(&who)
        .bind(now())
        .bind(&m.rationale)
        .bind(store::encode(validation))
        .execute(&mut *tx)
        .await?;
    macro_rules! save_items {
        ($kind:literal,$records:expr) => {
            for r in $records {
                freeze(&mut tx, p, &id, version, $kind, &r.id, r).await?;
            }
        };
    }
    save_items!(
        "selections",
        w.selections.iter().filter(|s| engine::active(s))
    );
    save_items!(
        "allocations",
        w.allocations.iter().filter(|a| !a.deleted
            && w.selections
                .iter()
                .any(|s| engine::active(s) && s.id == a.input.selection_id))
    );
    save_items!(
        "alternatives",
        w.alternatives.iter().filter(|a| !a.deleted
            && a.input.status == AlternativeStatus::ApprovedAlternative
            && w.selections
                .iter()
                .any(|s| engine::active(s) && s.id == a.input.selection_id))
    );
    save_items!("dependencies", w.dependencies.iter().filter(|d| !d.deleted));
    save_items!("decisions", &w.decisions);
    save_items!(
        "exceptions",
        w.exceptions
            .iter()
            .filter(|e| !e.deleted && e.upstream_stamp == w.technical_stamp)
    );
    save_items!("components", &w.candidates.components);
    save_items!("parameters", &w.candidates.parameters);
    save_items!("evaluations", &w.candidates.evaluations);
    save_items!("sources", &w.candidates.sources);
    save_items!("identity_evidence", &w.candidates.identity_evidence);
    store::audit(
        &mut tx,
        p,
        "baseline",
        &id,
        "APPROVE",
        &who,
        &m.rationale,
        &json!({"version":version,"status":status,"fingerprint":w.fingerprint}),
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
