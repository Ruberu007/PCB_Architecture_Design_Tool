use super::*;
use std::collections::{HashMap, HashSet};
pub async fn start(s: &AppState, p: Uuid, m: RunInput) -> Result<String, ApiError> {
    let i = service::inputs(s, p).await?;
    if !i.ready {
        return Err(bad(
            "Approve a current component architecture and matching upstream baselines before verification",
        ));
    }
    if m.requirement_ids.len() > 1000
        || m.requirement_ids.iter().collect::<HashSet<_>>().len() != m.requirement_ids.len()
        || m.requirement_ids
            .iter()
            .any(|id| !i.requirements.iter().any(|r| r.id == *id))
    {
        return Err(bad("Invalid approved requirement run scope"));
    }
    if i.requirements.is_empty()
        || i.requirements.iter().any(|r| {
            !i.plans.iter().any(|p| {
                p.input.requirement_id == r.id && p.requirement_revision == r.content_revision
            })
        })
    {
        return Err(bad(
            "Generate plans for every current approved requirement before running verification",
        ));
    }
    for plan in &i.plans {
        service::validate_plan(&i, &plan.input)?;
    }
    let permit = s
        .verification_slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            ApiError(
                axum::http::StatusCode::TOO_MANY_REQUESTS,
                "VERIFICATION_BUSY",
                "A verification computation is already running".into(),
            )
        })?;
    let mut previous = store::runs(s, p)
        .await?
        .into_iter()
        .rev()
        .find(|r| !r.results.is_empty());
    if let Some(prior) = &mut previous {
        let reviews = store::all::<Review>(&s.store, p, "verification_review_records").await?;
        for result in &mut prior.results {
            if reviews
                .iter()
                .rev()
                .find(|r| {
                    r.input.verification_id.as_deref() == Some(result.id.as_str())
                        && r.input.action != ReviewAction::Comment
                })
                .is_some_and(|r| r.input.action == ReviewAction::RequestReverification)
            {
                result.execution_state = "STALE".into();
            }
        }
    }
    let refs = i
        .refs
        .as_ref()
        .ok_or_else(|| bad("Missing approved baseline references"))?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &m.expected_fingerprint, s).await?;
    let active:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM verification_runs WHERE project_id=? AND status IN ('QUEUED','RUNNING'))").bind(p.to_string()).fetch_one(&mut *tx).await?;
    if active {
        return Err(bad("A verification run is already active for this project"));
    }
    let id = store::next(&mut tx, p, "VRUN").await?;
    let run = Run {
        id: id.clone(),
        project_id: p.to_string(),
        fingerprint: m.expected_fingerprint.clone(),
        requirements_baseline: refs.requirements_baseline.clone(),
        architecture_id: refs.architecture_id.clone(),
        functional_baseline_id: refs.functional_baseline_id.clone(),
        power_baseline_id: refs.power_baseline_id.clone(),
        component_baseline_id: refs.component_baseline_id.clone(),
        component_baseline_version: refs.component_baseline_version,
        status: "QUEUED".into(),
        requested_requirement_ids: m.requirement_ids.clone(),
        results: vec![],
        calculations: vec![],
        issues: vec![],
        coverage: engine::coverage(&i.requirements, &i.plans, &[]),
        started_at: now(),
        completed_at: None,
        error_summary: None,
        engine_version: engine::VERSION.into(),
    };
    sqlx::query("INSERT INTO verification_runs VALUES (?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(&run.fingerprint)
        .bind(&run.component_baseline_id)
        .bind(run.component_baseline_version)
        .bind(&run.status)
        .bind(store::encode(&run))
        .execute(&mut *tx)
        .await?;
    store::snapshot(
        &mut tx,
        p,
        &id,
        "trust_policy",
        "registry",
        &s.research.registry,
    )
    .await?;
    store::snapshot(
        &mut tx,
        p,
        &id,
        "component_baseline",
        "approved",
        &i.component,
    )
    .await?;
    store::snapshot(
        &mut tx,
        p,
        &id,
        "functional_baseline",
        "approved",
        &i.functional,
    )
    .await?;
    store::snapshot(&mut tx, p, &id, "power_baseline", "approved", &i.power).await?;
    store::snapshot(
        &mut tx,
        p,
        &id,
        "power_calculation",
        "recomputed",
        &i.calculation,
    )
    .await?;
    for evidence in &i.power_evidence {
        store::snapshot(
            &mut tx,
            p,
            &id,
            "power_evidence",
            &evidence.reference,
            evidence,
        )
        .await?;
    }
    for parameter in &i.parameters {
        store::snapshot(
            &mut tx,
            p,
            &id,
            "effective_parameter",
            &parameter.id,
            parameter,
        )
        .await?;
    }
    for req in &i.requirements {
        store::snapshot(&mut tx, p, &id, "requirement", &req.id, req).await?;
    }
    for plan in &i.plans {
        store::snapshot(&mut tx, p, &id, "plan", &plan.id, plan).await?;
    }
    for link in &i.links {
        store::snapshot(&mut tx, p, &id, "link", &link.id, link).await?;
    }
    for evidence in &i.manual {
        store::snapshot(&mut tx, p, &id, "manual_evidence", &evidence.id, evidence).await?;
    }
    for assumption in &i.assumptions {
        store::snapshot(&mut tx, p, &id, "assumption", &assumption.id, assumption).await?;
    }
    store::audit(
        &mut tx,
        p,
        "RUN",
        &id,
        "QUEUE",
        "DETERMINISTIC_ENGINE",
        "Frozen approved baseline revisions and verification inputs",
        &run,
    )
    .await?;
    tx.commit().await?;
    let state = s.clone();
    tokio::spawn(async move {
        let _permit = permit;
        let run_id = run.id.clone();
        if let Err(error) = execute(&state, p, run, i, m, previous).await {
            let _ = fail(&state, p, &run_id, &error.2).await;
        }
    });
    Ok(id)
}
async fn cancelled(s: &AppState, p: Uuid, id: &str) -> Result<bool, ApiError> {
    Ok(sqlx::query_scalar::<_, String>(
        "SELECT status FROM verification_runs WHERE project_id=? AND id=?",
    )
    .bind(p.to_string())
    .bind(id)
    .fetch_one(&s.store.pool)
    .await?
        == "CANCELLED")
}
pub async fn cancel(s: &AppState, p: Uuid, id: &str) -> Result<(), ApiError> {
    let result=sqlx::query("UPDATE verification_runs SET status='CANCELLED' WHERE project_id=? AND id=? AND status IN ('QUEUED','RUNNING')").bind(p.to_string()).bind(id).execute(&s.store.pool).await?;
    if result.rows_affected() != 1 {
        return Err(bad("No active project verification run to cancel"));
    }
    Ok(())
}
async fn fail(s: &AppState, p: Uuid, id: &str, reason: &str) -> Result<(), ApiError> {
    let mut run = store::run(s, p, id).await?;
    if run.status == "CANCELLED" {
        return Ok(());
    }
    run.status = "FAILED".into();
    run.error_summary = Some(reason.chars().take(500).collect());
    run.completed_at = Some(now());
    let mut tx = s.store.pool.begin().await?;
    let current: String =
        sqlx::query_scalar("SELECT status FROM verification_runs WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    if current == "CANCELLED" {
        return Ok(());
    }
    store::header(&mut tx, p, &run).await?;
    tx.commit().await?;
    Ok(())
}
fn compute(
    i: &service::Inputs,
    m: &RunInput,
    previous: Option<&Run>,
) -> Result<Vec<engine::Assessment>, ApiError> {
    let ctx = service::context(i)?;
    let mut out = vec![];
    for req in &i.requirements {
        let plan = i
            .plans
            .iter()
            .find(|p| p.input.requirement_id == req.id)
            .ok_or_else(|| bad("Plan disappeared from frozen inputs"))?;
        let fingerprint = service::dependency(req, Some(plan), i);
        let prior = previous.and_then(|r| {
            r.results.iter().find(|v| {
                v.requirement_id == req.id
                    && v.dependency_fingerprint == fingerprint
                    && v.execution_state == "COMPLETED"
            })
        });
        let requested = m.requirement_ids.is_empty() || m.requirement_ids.contains(&req.id);
        let mut assessment = if let Some(prior) = prior.filter(|_| !requested || m.affected_only) {
            let mut result = prior.clone();
            result.id.clear();
            result.reviewed_status = ReviewStatus::PendingReview;
            result.limitations.push(format!("Deterministic calculation reused from {} because complete dependency fingerprint is unchanged; current run freezes a consistent new baseline revision set",prior.id));
            engine::Assessment {
                calculations: previous
                    .unwrap()
                    .calculations
                    .iter()
                    .filter(|c| prior.calculation_ids.contains(&c.id))
                    .cloned()
                    .collect(),
                issues: previous
                    .unwrap()
                    .issues
                    .iter()
                    .filter(|issue| issue.verification_id == prior.id)
                    .cloned()
                    .collect(),
                result,
            }
        } else if requested || m.affected_only {
            engine::evaluate(req, plan, &ctx)
        } else {
            let mut assessment = engine::evaluate(req, plan, &ctx);
            assessment.result.execution_state = "NOT_RUN".into();
            assessment.result.outcome = Outcome::NotVerified;
            assessment.result.summary="Changed requirement was not requested; old results were not mixed into the current run".into();
            assessment.result.checks.clear();
            assessment.result.evidence_ids.clear();
            assessment.result.calculation_ids.clear();
            assessment.calculations.clear();
            assessment.issues.clear();
            assessment
        };
        assessment.result.dependency_fingerprint = fingerprint;
        out.push(assessment);
    }
    Ok(out)
}
async fn execute(
    s: &AppState,
    p: Uuid,
    mut run: Run,
    i: service::Inputs,
    m: RunInput,
    previous: Option<Run>,
) -> Result<(), ApiError> {
    if cancelled(s, p, &run.id).await? {
        return Ok(());
    }
    run.status = "RUNNING".into();
    let mut tx = s.store.pool.begin().await?;
    let state: String =
        sqlx::query_scalar("SELECT status FROM verification_runs WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(&run.id)
            .fetch_one(&mut *tx)
            .await?;
    if state == "CANCELLED" {
        return Ok(());
    }
    store::header(&mut tx, p, &run).await?;
    tx.commit().await?;
    let frozen = i.clone();
    let mut output = tokio::time::timeout(
        std::time::Duration::from_secs(45),
        tokio::task::spawn_blocking(move || compute(&frozen, &m, previous.as_ref())),
    )
    .await
    .map_err(|_| bad("Verification computation exceeded its bounded run time"))?
    .map_err(|_| bad("Verification worker failed; frozen run inputs retained"))??;
    if cancelled(s, p, &run.id).await? {
        return Ok(());
    }
    let mut tx = s.store.pool.begin().await?;
    let status: String =
        sqlx::query_scalar("SELECT status FROM verification_runs WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(&run.id)
            .fetch_one(&mut *tx)
            .await?;
    if status == "CANCELLED" {
        return Ok(());
    }
    let stale = store::fingerprint(&mut tx, p, s).await? != run.fingerprint;
    for assessment in &mut output {
        let result = &mut assessment.result;
        result.id = store::next(&mut tx, p, "VER").await?;
        result.created_at = now();
        if stale {
            result.execution_state = "STALE".into();
        }
        let mut check_map = HashMap::new();
        let mut calculation_map = HashMap::new();
        for check in &mut result.checks {
            let id = store::next(&mut tx, p, "VCHK").await?;
            check_map.insert(check.id.clone(), id.clone());
            check.id = id;
            check.calculated_at = now();
        }
        for calculation in &mut assessment.calculations {
            let id = store::next(&mut tx, p, "VCALC").await?;
            calculation_map.insert(calculation.id.clone(), id.clone());
            calculation.id = id;
            calculation.check_id = check_map
                .get(&calculation.check_id)
                .cloned()
                .ok_or_else(|| bad("Invalid internal calculation/check link"))?;
            calculation.calculated_at = now();
        }
        for check in &mut result.checks {
            check.calculation_ids = check
                .calculation_ids
                .iter()
                .filter_map(|id| calculation_map.get(id).cloned())
                .collect();
        }
        result.calculation_ids = assessment
            .calculations
            .iter()
            .map(|c| c.id.clone())
            .collect();
        sqlx::query("INSERT INTO verification_results VALUES (?,?,?,?,?,?,?)")
            .bind(p.to_string())
            .bind(&result.id)
            .bind(&run.id)
            .bind(&result.requirement_id)
            .bind(&result.plan_id)
            .bind(&result.dependency_fingerprint)
            .bind(store::encode(result))
            .execute(&mut *tx)
            .await?;
        for check in &result.checks {
            sqlx::query("INSERT INTO verification_checks VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&check.id)
                .bind(&result.id)
                .bind(&run.id)
                .bind(store::encode(check))
                .execute(&mut *tx)
                .await?;
            for req in &check.spec.requirement_ids {
                sqlx::query("INSERT INTO verification_check_requirements VALUES (?,?,?)")
                    .bind(p.to_string())
                    .bind(&check.id)
                    .bind(req)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        for calc in &assessment.calculations {
            sqlx::query("INSERT INTO verification_calculations VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&calc.id)
                .bind(&calc.check_id)
                .bind(&run.id)
                .bind(store::encode(calc))
                .execute(&mut *tx)
                .await?;
        }
        for issue in &mut assessment.issues {
            issue.id = store::next(&mut tx, p, "VISSUE").await?;
            issue.verification_id = result.id.clone();
            sqlx::query("INSERT INTO verification_issues VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&issue.id)
                .bind(&result.id)
                .bind(&run.id)
                .bind(store::encode(issue))
                .execute(&mut *tx)
                .await?;
        }
    }
    run.results = output.iter().map(|a| a.result.clone()).collect();
    run.calculations = output.iter().flat_map(|a| a.calculations.clone()).collect();
    run.issues = output.iter().flat_map(|a| a.issues.clone()).collect();
    run.status = if stale { "PARTIAL" } else { "COMPLETED" }.into();
    run.error_summary = stale.then(|| {
        "Inputs changed while the run was executing; historical results preserved as STALE".into()
    });
    run.coverage = engine::coverage(&i.requirements, &i.plans, &run.results);
    run.completed_at = Some(now());
    store::header(&mut tx, p, &run).await?;
    store::audit(
        &mut tx,
        p,
        "RUN",
        &run.id,
        "COMPLETE",
        "DETERMINISTIC_ENGINE",
        "Calculated outcomes preserved independently of human approval",
        &run.coverage,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
