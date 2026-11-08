use super::*;
use pcb_domain::{completeness::engine, components as cmp, research};
use sha2::{Digest, Sha256};
use sqlx::SqliteConnection;
fn digest<T: Serialize>(x: &T) -> String {
    format!("{:x}", Sha256::digest(encode(x)))
}
fn text(v: &str, max: usize) -> Result<(), ApiError> {
    crate::verification::service::text(v, max)
}
fn parse<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| bad("Invalid closed completeness input"))
}
struct Inputs {
    v: crate::verification::service::Inputs,
    w: crate::verification::Workspace,
    dependencies: Vec<Dependency>,
    fingerprint: String,
    upstream: String,
    research: research::ResearchWorkspace,
    ready: bool,
    raw_stamp: String,
}
async fn inputs(s: &AppState, p: Uuid) -> Result<Inputs, ApiError> {
    if s.store.get(p).await?.is_none() {
        return Err(bad("Project not found"));
    }
    let v = crate::verification::service::inputs(s, p).await?;
    let w = crate::verification::service::workspace(s, p).await?;
    let research = crate::research::scope::workspace(&s.store, p).await?;
    let raw_stamp = engineering_stamp(&mut *s.store.pool.acquire().await?, p).await?;
    let upstream = digest(
        &json!({"verification_fingerprint":w.fingerprint,"baselines":w.baselines,"results":w.results,"version":VERSION,"stamp":raw_stamp}),
    );
    let mut dependencies = all::<Dependency>(&s.store, p, "completeness_dependencies").await?;
    for d in &mut dependencies {
        d.evidence_valid =
            d.fingerprint == upstream && valid_manufacturer(&v, &research, s, &d.input);
    }
    let fingerprint = digest(&json!({"upstream":upstream,"dependencies":dependencies}));
    let ready = v.ready
        && w.baselines
            .last()
            .is_some_and(|b| b.approval_status.starts_with("APPROVED"));
    Ok(Inputs {
        v,
        w,
        dependencies,
        fingerprint,
        upstream,
        research,
        ready,
        raw_stamp,
    })
}
fn valid_manufacturer(
    v: &crate::verification::service::Inputs,
    r: &research::ResearchWorkspace,
    s: &AppState,
    i: &DependencyInput,
) -> bool {
    let Some(cb) = &v.component else { return false };
    let Some(selection) = cb.selections.iter().find(|q| {
        q.id == i.selection_id
            && q.input.status == pcb_domain::selection::SelectionStatus::Selected
            && !q.deleted
    }) else {
        return false;
    };
    let Some(part) = cb.components.iter().find(|c| {
        c.id == selection.input.component_id
            && c.identity_status == cmp::Identity::IdentityConfirmed
    }) else {
        return false;
    };
    !i.evidence_ids.is_empty()
        && i.evidence_ids.iter().all(|id| {
            if v.parameters.iter().any(|p| {
                p.component_id == part.id
                    && p.evidence.id == *id
                    && p.review_status == cmp::Review::Reviewed
                    && p.evidence.review_status == research::EvidenceReview::Approved
                    && p.source_authority == research::TrustTier::Tier1Manufacturer
            }) {
                return true;
            }

            let e = r.evidence.iter().find(|e| e.id == *id).or_else(|| {
                v.parameters
                    .iter()
                    .find(|p| p.evidence.id == *id && p.review_status == cmp::Review::Reviewed)
                    .map(|p| &p.evidence)
            });
            e.is_some_and(|e| {
                e.review_status == research::EvidenceReview::Approved
                    && !e.evidence_text.trim().is_empty()
                    && r.sources
                        .iter()
                        .find(|source| source.id == e.source_id)
                        .is_some_and(|source| {
                            let (tier, _, maker) = s.research.registry.classify(&source.domain);
                            source.id == e.source_id
                                && part.source_ids.contains(&source.id)
                                && source.content_hash.as_deref() == Some(e.source_hash.as_str())
                                && !matches!(
                                    source.status,
                                    research::SourceStatus::Stale
                                        | research::SourceStatus::Rejected
                                        | research::SourceStatus::Unavailable
                                        | research::SourceStatus::Error
                                )
                                && tier == research::TrustTier::Tier1Manufacturer
                                && maker.is_some_and(|m| {
                                    cmp::normalized_manufacturer(&m)
                                        == cmp::normalized_manufacturer(&part.input.manufacturer)
                                })
                        })
            })
        })
}
async fn stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut values = vec![];
    for t in ["completeness_reviews", "completeness_resolutions"] {
        values.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT snapshot FROM {t} WHERE project_id=? ORDER BY rowid"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    Ok(digest(&values))
}
async fn guard(
    c: &mut SqliteConnection,
    s: &AppState,
    p: Uuid,
    i: &Inputs,
    m: &str,
) -> Result<(), ApiError> {
    // Check shared engineering inputs and local dependency records under the write transaction.
    let vf = crate::verification::store::fingerprint(c, p, s).await?;
    let current_stamp = engineering_stamp(c, p).await?;
    let raw: Vec<String> = sqlx::query_scalar(
        "SELECT snapshot FROM completeness_dependencies WHERE project_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .fetch_all(&mut *c)
    .await?;
    let expected: Vec<Dependency> = raw.iter().map(|x| decode(x)).collect::<Result<_, _>>()?;
    if current_stamp != i.raw_stamp
        || vf != i.w.fingerprint
        || m != i.fingerprint
        || expected.len() != i.dependencies.len()
        || expected
            .iter()
            .zip(&i.dependencies)
            .any(|(a, b)| a.id != b.id || a.revision != b.revision)
    {
        return Err(bad(
            "Completeness inputs changed; refresh before continuing",
        ));
    }
    Ok(())
}
fn apply(run: &mut Run, reviews: &[Review], plans: &[ResolutionPlan]) {
    for f in &mut run.analysis.findings {
        if let Some(r) = reviews.iter().rev().find(|r| {
            r.run_id == run.id
                && r.finding_id == f.id
                && r.fingerprint == run.fingerprint
                && !r.input.comment_only
        }) {
            f.review_status = r.input.decision;
            if r.input.decision == ReviewStatus::RejectedByEngineer {
                f.resolution_status = ResolutionStatus::Resolved;
            } else if r.input.accept_risk {
                f.resolution_status = ResolutionStatus::AcceptedRisk;
            }
        }
        if f.resolution_status == ResolutionStatus::Open
            && plans
                .iter()
                .any(|r| r.run_id == run.id && r.finding_id == f.id)
        {
            f.resolution_status = ResolutionStatus::ResolutionProposed;
        }
    }
    run.analysis.metrics = engine::metrics(&run.analysis);
}
pub async fn workspace(s: &AppState, p: Uuid) -> Result<Workspace, ApiError> {
    let i = inputs(s, p).await?;
    let reviews = all::<Review>(&s.store, p, "completeness_reviews").await?;
    let resolutions = all::<ResolutionPlan>(&s.store, p, "completeness_resolutions").await?;
    let mut runs = all::<Run>(&s.store, p, "completeness_runs").await?;
    for r in &mut runs {
        apply(r, &reviews, &resolutions);
        if !i.ready || r.fingerprint != i.fingerprint {
            r.status = "STALE".into();
            r.analysis.metrics.status = "STALE".into();
            for f in &mut r.analysis.findings {
                f.state = "STALE".into();
            }
        }
    }
    let latest = runs.last();
    let mut metrics = latest
        .map(|r| r.analysis.metrics.clone())
        .unwrap_or_default();
    if latest.is_none() {
        metrics.status = "INSUFFICIENT_EVIDENCE".into();
    }
    let mut baselines = all::<Baseline>(&s.store, p, "completeness_baselines").await?;
    let last = baselines.last().map(|b| b.version);
    for b in &mut baselines {
        if Some(b.version) != last {
            b.approval_status = "SUPERSEDED".into();
        } else if !i.ready
            || b.run.fingerprint != i.fingerprint
            || reviews.iter().any(|r| {
                r.run_id == b.run.id
                    && !r.input.comment_only
                    && !b.reviews.iter().any(|old| old.id == r.id)
            })
            || resolutions
                .iter()
                .any(|r| r.run_id == b.run.id && !b.resolutions.iter().any(|old| old.id == r.id))
        {
            b.approval_status = "STALE".into();
        }
    }
    let mut ai_suggestions =
        all::<AiSuggestion>(&s.store, p, "completeness_ai_suggestions").await?;
    for a in &mut ai_suggestions {
        if a.fingerprint != i.fingerprint {
            a.status = "STALE".into();
        }
    }
    let cb = i.v.component.as_ref();
    let mut dependencies = i.dependencies.clone();
    dependencies.extend(
        super::manufacturer::candidates(cb, &i.v.parameters, &i.upstream)
            .into_iter()
            .filter(|d| {
                !i.dependencies.iter().any(|existing| {
                    existing.input.selection_id == d.input.selection_id
                        && existing.input.evidence_ids == d.input.evidence_ids
                })
            }),
    );
    let fb = i.v.functional.as_ref();
    let sources = i
        .research
        .sources
        .iter()
        .chain(cb.into_iter().flat_map(|b| b.sources.iter()))
        .cloned()
        .collect();
    let evidence = i
        .research
        .evidence
        .iter()
        .chain(i.v.parameters.iter().map(|p| &p.evidence))
        .cloned()
        .collect();
    Ok(Workspace {
        rules:pcb_domain::completeness::rules(),
        prerequisite_met:i.ready,
        prerequisite_message:"Requires current approved M2–M8 inputs and an approved M9 verification report; exceptions remain visible".into(),
        fingerprint:i.fingerprint,
        review_stamp:stamp(&mut *s.store.pool.acquire().await?,p).await?,
        findings:latest.map(|r|r.analysis.findings.clone()).unwrap_or_default(),
        functions:latest.map(|r|r.analysis.functions.clone()).unwrap_or_default(),
        groups:latest.map(|r|r.analysis.groups.clone()).unwrap_or_default(),
        metrics,runs,reviews,resolutions,baselines,dependencies:i.dependencies,ai_suggestions,
        selections:cb.map(|b|b.selections.clone()).unwrap_or_default(),
        components:cb.map(|b|b.components.clone()).unwrap_or_default(),
        sources,evidence,
        power_records:i.v.power.as_ref().map(|b|b.records.clone()).unwrap_or_default(),
        interfaces:fb.map(|b|b.interfaces.clone()).unwrap_or_default(),
    })
}
pub async fn analyze(s: &AppState, p: Uuid, m: AnalyzeInput) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    if !i.ready {
        return Err(bad(
            "Approve current component, power, functional and verification baselines first",
        ));
    }
    let mut analysis_dependencies = i.dependencies.clone();
    analysis_dependencies.extend(
        super::manufacturer::candidates(i.v.component.as_ref(), &i.v.parameters, &i.upstream)
            .into_iter()
            .filter(|d| {
                !i.dependencies.iter().any(|existing| {
                    existing.input.selection_id == d.input.selection_id
                        && existing.input.evidence_ids == d.input.evidence_ids
                })
            }),
    );
    let context = engine::Context {
        functional: i.v.functional.as_ref().unwrap(),
        component: i.v.component.as_ref().unwrap(),
        requirements: &i.v.requirements,
        verification: &i.w.baselines.last().unwrap().run.results,
        dependencies: &analysis_dependencies,
        power: i.v.power.as_ref().unwrap(),
    };
    let previous = all::<Run>(&s.store, p, "completeness_runs").await?;
    let cached = previous.last().filter(|r| {
        m.affected_only && r.fingerprint == i.fingerprint && r.analysis.groups.is_empty()
    });
    let mut analysis = engine::analyze_incremental(&context, cached.map(|r| &r.analysis));
    let reused_function_ids = if cached.is_some() {
        analysis
            .functions
            .iter()
            .filter(|f| {
                previous.last().is_some_and(|r| {
                    r.analysis
                        .functions
                        .iter()
                        .any(|old| old.id == f.id && encode(old) == encode(*f))
                })
            })
            .map(|f| f.id.clone())
            .collect()
    } else {
        vec![]
    };
    if let Some(old) = previous.last() {
        engine::reconcile_previous(&mut analysis, &old.analysis, context.verification);
    }
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, &m.expected_fingerprint).await?;
    for f in &mut analysis.findings {
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT id FROM completeness_findings WHERE project_id=? AND finding_key=?",
        )
        .bind(p.to_string())
        .bind(&f.key)
        .fetch_optional(&mut *tx)
        .await?;
        f.id = if let Some(id) = existing {
            id
        } else {
            let id = next(&mut tx, p, "GAP").await?;
            sqlx::query("INSERT INTO completeness_findings VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(&f.key)
                .execute(&mut *tx)
                .await?;
            id
        };
    }
    engine::group_findings(&mut analysis);
    for group in &mut analysis.groups {
        group.id = next(&mut tx, p, "HCGROUP").await?;
    }
    let id = next(&mut tx, p, "HCRUN").await?;
    let vb = i.w.baselines.last().unwrap();
    let run = Run {
        id: id.clone(),
        project_id: p.to_string(),
        fingerprint: i.fingerprint,
        baseline_refs: json!(i.v.refs),
        verification_baseline_id: vb.id.clone(),
        verification_baseline_version: vb.version,
        rule_set_version: VERSION.into(),
        status: "COMPLETED".into(),
        started_at: now(),
        completed_at: now(),
        input_snapshot: json!({"requirements":i.v.requirements,"component":i.v.component,"functional":i.v.functional,"power":i.v.power,"effective_parameters":i.v.parameters,"verification":vb,"dependencies":i.dependencies,"sources":i.research.sources,"evidence":i.research.evidence,"registry":s.research.registry}),
        affected_only: m.affected_only,
        reused_function_ids,
        analysis,
    };
    sqlx::query("INSERT INTO completeness_runs VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(&run.fingerprint)
        .bind(encode(&run))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn dependency(
    s: &AppState,
    p: Uuid,
    edit: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    if !i.ready {
        return Err(bad("Current approved baselines required"));
    }
    let input: DependencyInput = parse(m.input)?;
    text(&input.name, 300)?;
    text(&input.category, 80)?;
    text(&input.condition, 2000)?;
    text(&input.rationale, 4000)?;
    if input.evidence_ids.len() > 64
        || input.implementation_selection_ids.len() > 64
        || !valid_manufacturer(&i.v, &i.research, s, &input)
    {
        return Err(bad(
            "Dependency requires reviewed current exact-part manufacturer evidence; select existing M3/M7 evidence",
        ));
    }
    if input.target_function_id.as_ref().is_some_and(|id| {
        !engine::inventory(&engine::Context {
            functional: i.v.functional.as_ref().unwrap(),
            component: i.v.component.as_ref().unwrap(),
            power: i.v.power.as_ref().unwrap(),
            requirements: &i.v.requirements,
            verification: &i.w.results,
            dependencies: &[],
        })
        .iter()
        .any(|f| f.id == *id)
    }) {
        return Err(bad("Unknown target function in current approved inventory"));
    }
    let cb =
        i.v.component
            .as_ref()
            .ok_or_else(|| bad("Component baseline required"))?;
    if input.implementation_selection_ids.iter().any(|id| {
        !cb.selections.iter().any(|q| {
            q.id == *id
                && !q.deleted
                && q.input.status == pcb_domain::selection::SelectionStatus::Selected
        })
    }) || input
        .requirement_ids
        .iter()
        .any(|id| !i.v.requirements.iter().any(|r| r.id == *id))
        || input.block_ids.iter().any(|id| {
            !i.v.functional
                .as_ref()
                .is_some_and(|b| b.blocks.iter().any(|r| r.id == *id))
        })
        || input.interface_ids.iter().any(|id| {
            !i.v.functional
                .as_ref()
                .is_some_and(|b| b.interfaces.iter().any(|r| r.id == *id))
        })
        || input.power_rail_ids.iter().any(|id| {
            !i.v.power.as_ref().is_some_and(|b| {
                b.records
                    .iter()
                    .any(|r| r.id == *id && r.entity.kind() == "RAIL")
            })
        })
    {
        return Err(bad("Unknown or unapproved dependency reference"));
    }
    if input.implementation_status == ImplementationStatus::Implemented
        && input.implementation_selection_ids.is_empty()
        && !matches!(
            input.implementation_type,
            ImplementationType::IntegratedFunction
                | ImplementationType::ExternalSystem
                | ImplementationType::ArchitecturalFunction
        )
    {
        return Err(bad(
            "Implemented component function requires selected implementation references",
        ));
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, &m.expected_fingerprint).await?;
    let previous = edit.and_then(|id| i.dependencies.iter().find(|d| d.id == id));
    if edit.is_some() && previous.is_none_or(|d| Some(d.revision) != m.expected_revision) {
        return Err(bad("Dependency revision changed or is not in this project"));
    }
    let revision = previous.map(|d| d.revision + 1).unwrap_or(1);
    let id = if let Some(old) = previous {
        old.id.clone()
    } else {
        next(&mut tx, p, "HDEP").await?
    };
    let d = Dependency {
        id: id.clone(),
        input,
        revision,
        fingerprint: i.upstream,
        actor,
        created_at: now(),
        evidence_valid: true,
    };
    sqlx::query("INSERT INTO completeness_dependencies VALUES (?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&d))
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO completeness_dependency_revisions VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(revision)
        .bind(encode(&d))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
async fn current(s: &AppState, p: Uuid, id: &str) -> Result<(Workspace, Run, Finding), ApiError> {
    let w = workspace(s, p).await?;
    let r = w
        .runs
        .last()
        .filter(|r| r.status == "COMPLETED")
        .cloned()
        .ok_or_else(|| bad("Run a current completeness analysis first"))?;
    let f = r
        .analysis
        .findings
        .iter()
        .find(|f| f.id == id)
        .cloned()
        .ok_or_else(|| bad("Finding not found in current project run"))?;
    Ok((w, r, f))
}
pub async fn review(s: &AppState, p: Uuid, id: &str, m: Mutation) -> Result<String, ApiError> {
    let (_w, r, f) = current(s, p, id).await?;
    let i = inputs(s, p).await?;
    let input: ReviewInput = parse(m.input)?;
    text(&input.rationale, 4000)?;
    if input.evidence_ids.len() > 64
        || input.evidence_ids.iter().any(|id| {
            !i.research
                .evidence
                .iter()
                .any(|e| e.id == *id && e.review_status == research::EvidenceReview::Approved)
                && !i
                    .v
                    .parameters
                    .iter()
                    .any(|p| p.evidence.id == *id && p.review_status == cmp::Review::Reviewed)
        })
    {
        return Err(bad("Unknown or unreviewed evidence reference"));
    }
    if input.comment_only && input.accept_risk {
        return Err(bad("A comment cannot accept risk"));
    }
    if input.accept_risk {
        text(input.known_risk.as_deref().unwrap_or(""), 4000)?;
        text(input.corrective_action.as_deref().unwrap_or(""), 4000)?;
        if input.decision != ReviewStatus::ConfirmedByEngineer {
            return Err(bad("Accepted risk requires explicit confirmed review"));
        }
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, &m.expected_fingerprint).await?;
    ensure_current_run(&mut tx, p, &r.id).await?;
    let rid = next(&mut tx, p, "HREVIEW").await?;
    let review = Review {
        id: rid.clone(),
        finding_id: f.id,
        run_id: r.id.clone(),
        fingerprint: r.fingerprint,
        input,
        actor,
        created_at: now(),
    };
    sqlx::query("INSERT INTO completeness_reviews VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&rid)
        .bind(id)
        .bind(r.id)
        .bind(encode(&review))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rid)
}
pub async fn resolution(s: &AppState, p: Uuid, id: &str, m: Mutation) -> Result<String, ApiError> {
    let (_, r, f) = current(s, p, id).await?;
    let i = inputs(s, p).await?;
    let input: ResolutionInput = parse(m.input)?;
    text(&input.required_function, 1000)?;
    text(&input.proposed_action, 4000)?;
    if input.verification_requirements.is_empty()
        || input.verification_requirements.len() > 32
        || input.implementation_options.len() > 32
    {
        return Err(bad(
            "Specify bounded implementation options and required verification",
        ));
    }
    for x in input
        .verification_requirements
        .iter()
        .chain(&input.implementation_options)
    {
        text(x, 2000)?;
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, &m.expected_fingerprint).await?;
    ensure_current_run(&mut tx, p, &r.id).await?;
    let id = next(&mut tx, p, "HPLAN").await?;
    let plan = ResolutionPlan {
        id: id.clone(),
        finding_id: f.id.clone(),
        run_id: r.id.clone(),
        fingerprint: r.fingerprint,
        input,
        actor,
        created_at: now(),
        status: ResolutionStatus::ResolutionProposed,
    };
    sqlx::query("INSERT INTO completeness_resolutions VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(f.id)
        .bind(r.id)
        .bind(encode(&plan))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Approval {
    run_id: String,
    rationale: String,
    acknowledged: bool,
}
pub async fn approve(s: &AppState, p: Uuid, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let i = inputs(s, p).await?;
    let input: Approval = parse(m.input)?;
    text(&input.rationale, 4000)?;
    let run = w
        .runs
        .last()
        .filter(|r| r.id == input.run_id && r.status == "COMPLETED")
        .ok_or_else(|| bad("Only the current completed run can be approved"))?;
    if !input.acknowledged || !w.prerequisite_met {
        return Err(bad("Acknowledge assessment scope and current baselines"));
    }
    if run.analysis.findings.iter().any(|f| {
        !matches!(
            f.review_status,
            ReviewStatus::ConfirmedByEngineer | ReviewStatus::RejectedByEngineer
        ) || (!matches!(
            f.resolution_status,
            ResolutionStatus::Resolved
                | ResolutionStatus::NotApplicable
                | ResolutionStatus::AcceptedRisk
        ))
    }) {
        return Err(bad(
            "Review every finding and explicitly reject with rationale or accept each unresolved risk with corrective action",
        ));
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, &m.expected_fingerprint).await?;
    if m.expected_review_stamp.as_deref() != Some(stamp(&mut tx, p).await?.as_str()) {
        return Err(bad("Review history changed; refresh approval"));
    }
    ensure_current_run(&mut tx, p, &run.id).await?;
    let version: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version),0)+1 FROM completeness_baselines WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_one(&mut *tx)
    .await?;
    let id = w
        .baselines
        .first()
        .map(|b| b.id.clone())
        .unwrap_or(next(&mut tx, p, "HCBASE").await?);
    let baseline = Baseline {
        id: id.clone(),
        version,
        run: run.clone(),
        reviews: w
            .reviews
            .iter()
            .filter(|r| r.run_id == run.id)
            .cloned()
            .collect(),
        resolutions: w
            .resolutions
            .iter()
            .filter(|r| r.run_id == run.id)
            .cloned()
            .collect(),
        approval_status: if run
            .analysis
            .findings
            .iter()
            .any(|f| f.resolution_status == ResolutionStatus::AcceptedRisk)
        {
            "APPROVED_WITH_EXCEPTIONS"
        } else {
            "APPROVED"
        }
        .into(),
        actor,
        rationale: input.rationale,
        approved_at: now(),
    };
    sqlx::query("INSERT INTO completeness_baselines VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(version)
        .bind(&run.id)
        .bind(encode(&baseline))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}

async fn engineering_stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut values = vec![];
    for table in ["verification_review_records", "verification_baseline_items"] {
        values.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    values.extend(sqlx::query_scalar::<_,String>("SELECT id||':'||version||':'||fingerprint||':'||review_stamp FROM verification_baseline_revisions WHERE project_id=? ORDER BY rowid").bind(p.to_string()).fetch_all(&mut *c).await?);
    Ok(digest(&values))
}

async fn ensure_current_run(c: &mut SqliteConnection, p: Uuid, id: &str) -> Result<(), ApiError> {
    let latest: Option<String> = sqlx::query_scalar(
        "SELECT id FROM completeness_runs WHERE project_id=? ORDER BY rowid DESC LIMIT 1",
    )
    .bind(p.to_string())
    .fetch_optional(c)
    .await?;
    if latest.as_deref() != Some(id) {
        return Err(bad("A newer analysis exists; refresh the current finding"));
    }
    Ok(())
}

pub async fn save_advice(
    s: &AppState,
    p: Uuid,
    expected: &str,
    input: AiSuggestionInput,
) -> Result<String, ApiError> {
    let i = inputs(s, p).await?;
    if !input.evidence_ids.is_empty()
        && (input.related_selection_ids.is_empty()
            || input.evidence_ids.iter().any(|id| {
                !input.related_selection_ids.iter().any(|sel| {
                    valid_manufacturer(
                        &i.v,
                        &i.research,
                        s,
                        &DependencyInput {
                            name: "AI evidence applicability".into(),
                            target_function_id: None,
                            category: input.category.clone(),
                            selection_id: sel.clone(),
                            classification: Classification::Unknown,
                            applicability: Applicability::Unknown,
                            condition: "Advisory only".into(),
                            implementation_status: ImplementationStatus::NotVerified,
                            implementation_type: ImplementationType::Unknown,
                            implementation_selection_ids: vec![],
                            requirement_ids: vec![],
                            block_ids: vec![],
                            interface_ids: vec![],
                            power_rail_ids: vec![],
                            evidence_ids: vec![id.clone()],
                            rationale: "Review evidence".into(),
                        },
                    )
                })
            }))
    {
        return Err(bad(
            "AI evidence is stale or unrelated to the selected component",
        ));
    }
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &i, expected).await?;
    let id = next(&mut tx, p, "HCADVICE").await?;
    let a = AiSuggestion {
        id: id.clone(),
        fingerprint: i.fingerprint,
        input,
        status: "AI_ADVISORY_UNVERIFIED".into(),
        created_at: now(),
    };
    sqlx::query("INSERT INTO completeness_ai_suggestions VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&a))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
