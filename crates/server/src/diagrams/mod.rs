//! Versioned presentation workspace over the authoritative M11 projection.
mod ai;
mod export;
use crate::{
    AppState,
    error::ApiError,
    parse_body,
    selection::store::{all, decode, encode},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
};
use pcb_domain::diagram::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;
fn bad(s: impl Into<String>) -> ApiError {
    ApiError::bad_request(s)
}
fn now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("UTC timestamp")
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mutation {
    expected_fingerprint: String,
    expected_revision: Option<i64>,
    actor: String,
    input: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Generate {
    diagram_type: DiagramType,
    diagram_id: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    decision: String,
    rationale: String,
    acknowledge_boundaries: bool,
}
#[derive(Deserialize)]
struct ExportQuery {
    format: String,
    revision: Option<i64>,
    scale: Option<f32>,
}
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/diagrams", get(workspace))
        .route("/api/projects/{p}/diagrams/generate", post(generate))
        .route("/api/projects/{p}/diagrams/{id}", get(detail))
        .route("/api/projects/{p}/diagrams/{id}/history", get(history))
        .route("/api/projects/{p}/diagrams/{id}/layout", patch(layout))
        .route("/api/projects/{p}/diagrams/{id}/auto-layout", post(arrange))
        .route(
            "/api/projects/{p}/diagrams/{id}/presentation-ai",
            post(ai::suggest),
        )
        .route(
            "/api/projects/{p}/diagrams/{id}/validate",
            post(validate_diagram),
        )
        .route("/api/projects/{p}/diagrams/{id}/review", post(review))
        .route("/api/projects/{p}/diagrams/{id}/approve", post(approve))
        .route(
            "/api/projects/{p}/diagrams/{id}/export",
            get(export_diagram),
        )
        .route("/api/projects/{p}/architecture/finalize", post(finalize))
        .route(
            "/api/projects/{p}/architecture/final-baseline",
            get(final_baseline),
        )
        .route("/api/projects/{p}/engineering-package", get(packages))
        .route(
            "/api/projects/{p}/engineering-package/generate",
            post(package_generate),
        )
        .route(
            "/api/projects/{p}/engineering-package/{id}",
            get(package_detail),
        )
        .route(
            "/api/projects/{p}/engineering-package/{id}/cancel",
            post(package_cancel),
        )
        .route(
            "/api/projects/{p}/engineering-package/{id}/download",
            get(package_download),
        )
}
async fn source(s: &AppState, p: Uuid) -> Result<crate::traceability::Workspace, ApiError> {
    let mut w = crate::traceability::service::workspace(s, p).await?;
    let mut c = s.store.pool.acquire().await?;
    if crate::traceability::service::fingerprint(&mut c, s, p).await? != w.fingerprint {
        return Err(bad(
            "Engineering sources changed while loading diagram context; retry",
        ));
    }
    let fp = context_fingerprint(&mut c, s, p).await?;
    w.fingerprint = fp.clone();
    w.assessment.graph.fingerprint = fp;
    Ok(w)
}
async fn context_fingerprint(
    c: &mut sqlx::SqliteConnection,
    s: &AppState,
    p: Uuid,
) -> Result<String, ApiError> {
    use sha2::{Digest, Sha256};
    let mut values = vec![crate::traceability::service::fingerprint(c, s, p).await?];
    for table in ["traceability_baselines", "traceability_issue_reviews"] {
        values.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    Ok(format!("{:x}", Sha256::digest(encode(&values))))
}
async fn guard(
    c: &mut sqlx::SqliteConnection,
    s: &AppState,
    p: Uuid,
    expected: &str,
) -> Result<(), ApiError> {
    if context_fingerprint(c, s, p).await? != expected {
        return Err(bad(
            "Engineering baseline context changed; refresh and regenerate",
        ));
    }
    Ok(())
}

async fn diagrams(s: &AppState, p: Uuid) -> Result<Vec<Diagram>, ApiError> {
    all(&s.store, p, "system_diagrams").await
}
async fn latest(s: &AppState, p: Uuid, id: &str) -> Result<Diagram, ApiError> {
    let row:Option<String>=sqlx::query_scalar("SELECT snapshot FROM system_diagrams WHERE project_id=? AND id=? ORDER BY revision DESC LIMIT 1").bind(p.to_string()).bind(id).fetch_optional(&s.store.pool).await?;
    row.as_deref()
        .map(decode)
        .transpose()?
        .ok_or_else(|| bad("Diagram not found in this project"))
}
fn check(m: &Mutation, fp: &str) -> Result<(), ApiError> {
    if m.expected_fingerprint != fp {
        return Err(bad(
            "Engineering sources changed; refresh before continuing",
        ));
    }
    if m.actor.trim().is_empty() || m.actor.len() > 200 {
        return Err(bad(
            "Engineer label required (local unauthenticated identity)",
        ));
    }
    Ok(())
}
async fn save(s: &AppState, p: Uuid, d: &Diagram, m: &Mutation) -> Result<(), ApiError> {
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let rev: Option<i64> =
        sqlx::query_scalar("SELECT MAX(revision) FROM system_diagrams WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(&d.id)
            .fetch_one(&mut *tx)
            .await?;
    if rev != m.expected_revision {
        return Err(bad("Diagram revision changed; refresh before saving"));
    }
    sqlx::query("INSERT INTO system_diagrams VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&d.id)
        .bind(d.revision)
        .bind(encode(d))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let w = source(&s, p).await?;
    let mut current = BTreeMap::new();
    for mut d in diagrams(&s, p).await? {
        if d.source_fingerprint != w.fingerprint {
            d.lifecycle_status = "STALE".into();
        }
        current.insert(d.id.clone(), d);
    }
    let reviews = all::<Value>(&s.store, p, "diagram_review_records").await?;
    for d in current.values_mut() {
        if d.lifecycle_status != "STALE"
            && let Some(r) = reviews
                .iter()
                .rev()
                .find(|r| r["diagram_id"] == d.id && r["diagram_revision"] == d.revision)
        {
            d.lifecycle_status = if r["stage"] == "BASELINE"
                && matches!(
                    r["decision"].as_str(),
                    Some("APPROVE" | "ACCEPT_WITH_EXCEPTIONS")
                ) {
                "APPROVED"
            } else {
                "UNDER_REVIEW"
            }
            .into();
        }
    }
    let ready = w.prerequisite_met
        && w.baselines
            .last()
            .is_some_and(|b| !matches!(b.approval_status.as_str(), "STALE" | "SUPERSEDED"));
    Ok(Json(
        json!({"project_id":p,"project_name":w.project_name,"fingerprint":w.fingerprint,"prerequisite_met":ready,"message":"To approve diagrams, first finish and approve all earlier stages. Partial diagrams stay in review.","diagrams":current.values().collect::<Vec<_>>(),"reviews":all::<Value>(&s.store,p,"diagram_review_records").await?,"final_baselines":baseline_values(&s,p,&w.fingerprint).await?,"packages":all::<Value>(&s.store,p,"engineering_design_packages").await?,"coverage":w.assessment.coverage,"issues":w.assessment.issues}),
    ))
}
async fn generate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Diagram>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let input: Generate =
        serde_json::from_value(m.input.clone()).map_err(|_| bad("Invalid generation input"))?;
    let old = if let Some(id) = input.diagram_id {
        Some(latest(&s, p, &id).await?)
    } else {
        None
    };
    let id = old
        .as_ref()
        .map(|d| d.id.clone())
        .unwrap_or_else(|| format!("DIAG-{}", Uuid::new_v4()));
    let mut d = pcb_domain::diagram::generate(
        &w.assessment,
        input.diagram_type,
        id,
        old.as_ref().map_or(1, |d| d.revision + 1),
        old.as_ref(),
    );
    d.created_at = now();
    d.source_baseline_context["traceability"] = json!(w.baselines.last().map(|b|json!({"id":b.id,"version":b.version,"approval_status":b.approval_status,"fingerprint":b.fingerprint})));
    if d.nodes.len() > 2000 {
        return Err(bad("Diagram exceeds 2000 nodes; use a focused view"));
    }
    save(&s, p, &d, &m).await?;
    Ok(Json(d))
}
async fn detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let w = source(&s, p).await?;
    let mut d = latest(&s, p, &id).await?;
    if d.source_fingerprint != w.fingerprint {
        d.lifecycle_status = "STALE".into();
    }
    Ok(Json(
        json!({"validation":validate(&d,&w.assessment.graph),"diagram":d,"source":w.assessment}),
    ))
}
async fn history(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    latest(&s, p, &id).await?;
    Ok(Json(
        json!({"validations":all::<Value>(&s.store,p,"diagram_validation_results").await?.into_iter().filter(|r|r["diagram_id"]==id).collect::<Vec<_>>(),"revisions":diagrams(&s,p).await?.into_iter().filter(|d|d.id==id).collect::<Vec<_>>(),"reviews":all::<Value>(&s.store,p,"diagram_review_records").await?.into_iter().filter(|r|r["diagram_id"]==id).collect::<Vec<_>>()}),
    ))
}
async fn layout(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Diagram>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let mut d = latest(&s, p, &id).await?;
    if d.source_fingerprint != w.fingerprint {
        return Err(bad("Regenerate stale diagram before editing layout"));
    }
    let l: Layout =
        serde_json::from_value(m.input.clone()).map_err(|_| bad("Invalid closed layout input"))?;
    validate_layout(&l, &d).map_err(bad)?;
    d.layout = l;
    d.revision += 1;
    d.lifecycle_status = "UNDER_REVIEW".into();
    d.created_at = now();
    save(&s, p, &d, &m).await?;
    Ok(Json(d))
}
async fn validate_diagram(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Validation>, ApiError> {
    let w = source(&s, p).await?;
    let d = latest(&s, p, &id).await?;
    let result = validate(&d, &w.assessment.graph);
    let record = json!({"id":format!("DVAL-{}",Uuid::new_v4()),"diagram_id":id,"diagram_revision":d.revision,"result":result,"checked_at":now(),"fingerprint":w.fingerprint});
    sqlx::query("INSERT INTO diagram_validation_results VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(record["id"].as_str())
        .bind(&id)
        .bind(d.revision)
        .bind(encode(&record))
        .execute(&s.store.pool)
        .await?;
    Ok(Json(result))
}
async fn review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    review_impl(s, p, id, parse_body(b)?, false).await
}
async fn approve(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    review_impl(s, p, id, parse_body(b)?, true).await
}
async fn review_impl(
    s: AppState,
    p: Uuid,
    id: String,
    m: Mutation,
    approval: bool,
) -> Result<Json<Value>, ApiError> {
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let d = latest(&s, p, &id).await?;
    let r: Review =
        serde_json::from_value(m.input.clone()).map_err(|_| bad("Invalid review input"))?;
    if ![
        "APPROVE",
        "REJECT",
        "REQUEST_CHANGES",
        "ACCEPT_WITH_EXCEPTIONS",
    ]
    .contains(&r.decision.as_str())
        || r.rationale.trim().len() < 8
        || r.rationale.len() > 12000
    {
        return Err(bad("Explicit decision and meaningful rationale required"));
    }
    let v = validate(&d, &w.assessment.graph);
    if approval {
        if !matches!(r.decision.as_str(), "APPROVE" | "ACCEPT_WITH_EXCEPTIONS")
            || !r.acknowledge_boundaries
            || !w.prerequisite_met
            || w.baselines
                .last()
                .is_none_or(|b| matches!(b.approval_status.as_str(), "STALE" | "SUPERSEDED"))
            || v.status != "VALID"
        {
            return Err(bad(
                "To approve, first finish all earlier stages, fix invalid references and tick the acknowledgment",
            ));
        }
        let prior = all::<Value>(&s.store, p, "diagram_review_records").await?;
        if !prior
            .iter()
            .rev()
            .find(|x| {
                x["diagram_id"] == id
                    && x["diagram_revision"] == d.revision
                    && x["stage"] == "PRESENTATION"
            })
            .is_some_and(|x| {
                matches!(
                    x["decision"].as_str(),
                    Some("APPROVE" | "ACCEPT_WITH_EXCEPTIONS")
                )
            })
        {
            return Err(bad(
                "Approve the latest presentation review for this exact revision first",
            ));
        }
        let exceptions = !w.assessment.issues.is_empty()
            || w.assessment.matrix.iter().any(|r| {
                r.verification_outcomes.is_empty()
                    || r.verification_outcomes
                        .iter()
                        .any(|(_, v)| !matches!(v.as_str(), "PASS" | "NOT_APPLICABLE"))
            });
        if exceptions && r.decision != "ACCEPT_WITH_EXCEPTIONS" {
            return Err(bad(
                "Unresolved findings or verification require explicit approval with exceptions",
            ));
        }
    }
    let record = json!({"id":format!("DREV-{}",Uuid::new_v4()),"project_id":p,"diagram_id":id,"diagram_revision":d.revision,"decision":r.decision,"rationale":r.rationale,"reviewer":format!("LOCAL_UNAUTHENTICATED:{}",m.actor),"reviewed_at":now(),"stage":if approval{"BASELINE"}else{"PRESENTATION"},"validation":v,"fingerprint":w.fingerprint});
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, &s, p, &m.expected_fingerprint).await?;
    let current: i64 =
        sqlx::query_scalar("SELECT MAX(revision) FROM system_diagrams WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(&id)
            .fetch_one(&mut *tx)
            .await?;
    if Some(current) != m.expected_revision || current != d.revision {
        return Err(bad("Diagram changed during review"));
    }
    sqlx::query("INSERT INTO diagram_review_records VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(record["id"].as_str())
        .bind(id)
        .bind(d.revision)
        .bind(encode(&record))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(record))
}
async fn baseline_values(s: &AppState, p: Uuid, fp: &str) -> Result<Vec<Value>, ApiError> {
    let mut rows = all::<Value>(&s.store, p, "final_architecture_baselines").await?;
    let last = rows.len().saturating_sub(1);
    for (i, b) in rows.iter_mut().enumerate() {
        if b["fingerprint"] != fp {
            b["approval_status"] = json!("STALE");
            b["handoff_readiness"] = json!("REVIEW_REQUIRED");
        } else if i != last {
            b["approval_status"] = json!("SUPERSEDED");
            b["handoff_readiness"] = json!("REVIEW_REQUIRED");
        }
    }
    Ok(rows)
}
async fn final_baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let w = source(&s, p).await?;
    Ok(Json(json!(baseline_values(&s, p, &w.fingerprint).await?)))
}
async fn finalize(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let r: Review =
        serde_json::from_value(m.input.clone()).map_err(|_| bad("Invalid final approval input"))?;
    if !r.acknowledge_boundaries
        || r.rationale.trim().len() < 8
        || !matches!(r.decision.as_str(), "APPROVE" | "ACCEPT_WITH_EXCEPTIONS")
    {
        return Err(bad(
            "Final approval requires acknowledgment, rationale and explicit decision",
        ));
    }
    let reviews = all::<Value>(&s.store, p, "diagram_review_records").await?;
    let mut ds = BTreeMap::new();
    for d in diagrams(&s, p).await? {
        ds.insert(d.id.clone(), d);
    }
    let required = [
        DiagramType::SystemOverview,
        DiagramType::FunctionalArchitecture,
        DiagramType::ComponentArchitecture,
        DiagramType::PowerDistribution,
        DiagramType::InterfaceArchitecture,
    ];
    let mut chosen = vec![];
    for kind in required {
        let d = ds
            .values()
            .filter(|d| d.diagram_type == kind && d.source_fingerprint == w.fingerprint)
            .find(|d| {
                reviews
                    .iter()
                    .rev()
                    .find(|r| r["diagram_id"] == d.id && r["diagram_revision"] == d.revision)
                    .is_some_and(|r| {
                        r["stage"] == "BASELINE"
                            && matches!(
                                r["decision"].as_str(),
                                Some("APPROVE" | "ACCEPT_WITH_EXCEPTIONS")
                            )
                    })
            })
            .ok_or_else(|| bad("Approve all five current diagram types before finalization"))?;
        chosen.push(d.clone());
    }
    if !w.prerequisite_met
        || w.baselines
            .last()
            .is_none_or(|b| matches!(b.approval_status.as_str(), "STALE" | "SUPERSEDED"))
    {
        return Err(bad("First finish and approve all earlier stages"));
    }
    if r.decision == "APPROVE"
        && reviews.iter().any(|r| {
            chosen
                .iter()
                .any(|d| r["diagram_id"] == d.id && r["diagram_revision"] == d.revision)
                && r["decision"] == "ACCEPT_WITH_EXCEPTIONS"
        })
    {
        return Err(bad("Final approval must preserve diagram exceptions"));
    }
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, &s, p, &m.expected_fingerprint).await?;
    for d in &chosen {
        let latest: i64 = sqlx::query_scalar(
            "SELECT MAX(revision) FROM system_diagrams WHERE project_id=? AND id=?",
        )
        .bind(p.to_string())
        .bind(&d.id)
        .fetch_one(&mut *tx)
        .await?;
        if latest != d.revision {
            return Err(bad("Diagram changed during finalization; refresh reviews"));
        }
    }
    let review_snapshots: Vec<String> = sqlx::query_scalar(
        "SELECT snapshot FROM diagram_review_records WHERE project_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .fetch_all(&mut *tx)
    .await?;
    let current_reviews: Vec<Value> = review_snapshots
        .iter()
        .map(|s| decode(s))
        .collect::<Result<_, _>>()?;
    if encode(&current_reviews) != encode(&reviews) {
        return Err(bad("Diagram reviews changed during finalization"));
    }
    let version: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version),0)+1 FROM final_architecture_baselines WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_one(&mut *tx)
    .await?;
    let open_items:Vec<Value>=w.assessment.issues.iter().map(|i|json!({"id":i.id,"category":"TRACEABILITY_REVIEW","severity":i.severity,"status":i.status,"description":i.description,"recommended_action":i.recommended_action,"source_record_ids":i.source_record_ids})).chain(w.assessment.graph.nodes.iter().filter(|n|matches!(n.artifact_type,pcb_domain::traceability::ArtifactType::VerificationIssue|pcb_domain::traceability::ArtifactType::CompletenessFinding)&&!matches!(n.lifecycle_status.as_str(),"RESOLVED"|"REJECTED"|"NOT_APPLICABLE")).map(|n|json!({"id":n.artifact_id,"category":n.artifact_type,"status":n.lifecycle_status,"description":n.title,"source_artifact_id":n.id,"source_record":n.data}))).collect();
    let result = json!({"id":format!("FINAL-{}",Uuid::new_v4()),"project_id":p,"project_name":w.project_name,"version":version,"fingerprint":w.fingerprint,"source_baseline_context":chosen[0].source_baseline_context,"diagrams":chosen,"assessment":w.assessment,"reviews":reviews,"unresolved_issues":w.assessment.issues,"open_engineering_items":open_items,"approval_status":if r.decision=="APPROVE"{"APPROVED"}else{"APPROVED_WITH_EXCEPTIONS"},"approved_by":format!("LOCAL_UNAUTHENTICATED:{}",m.actor),"approved_at":now(),"rationale":r.rationale,"handoff_readiness":if r.decision=="APPROVE"{"READY_FOR_SCHEMATIC_DEVELOPMENT"}else{"READY_WITH_EXCEPTIONS"},"limitations":"Architecture complete ≠ schematic complete. Approved design package ≠ production ready."});
    sqlx::query("INSERT INTO final_architecture_baselines VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(result["id"].as_str())
        .bind(version)
        .bind(encode(&result))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(result))
}
async fn export_diagram(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    Query(q): Query<ExportQuery>,
) -> Result<Response, ApiError> {
    source(&s, p).await?;
    let d = if let Some(rev) = q.revision {
        diagrams(&s, p)
            .await?
            .into_iter()
            .find(|d| d.id == id && d.revision == rev)
            .ok_or_else(|| bad("Revision not found"))?
    } else {
        latest(&s, p, &id).await?
    };
    let format = q.format.clone();
    let scale = q.scale.unwrap_or(1.0);
    let permit = s
        .diagram_slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| bad("Another diagram render is running"))?;
    let (mime, bytes) = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            export::diagram(&d, &format, scale)
        }),
    )
    .await
    .map_err(|_| bad("Diagram render timed out"))?
    .map_err(|_| bad("Diagram rendering task failed"))??;
    use sha2::{Digest, Sha256};
    let record = json!({"id":format!("DEXP-{}",Uuid::new_v4()),"project_id":p,"diagram_id":id,"format":q.format,"revision":q.revision,"exported_at":now(),"sha256":format!("{:x}",Sha256::digest(&bytes)),"bytes":bytes.len()});
    sqlx::query("INSERT INTO engineering_export_records VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(record["id"].as_str())
        .bind(encode(&record))
        .execute(&s.store.pool)
        .await?;
    Ok((
        [
            ("content-type", mime),
            (
                "content-disposition",
                format!("attachment; filename=diagram.{}", q.format).as_str(),
            ),
        ],
        bytes,
    )
        .into_response())
}
async fn packages(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    source(&s, p).await?;
    Ok(Json(json!(
        all::<Value>(&s.store, p, "engineering_design_packages").await?
    )))
}
async fn package_detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    source(&s, p).await?;
    let v = all::<Value>(&s.store, p, "engineering_design_packages")
        .await?
        .into_iter()
        .find(|v| v["id"] == id)
        .ok_or_else(|| bad("Package not found in this project"))?;
    Ok(Json(v))
}
async fn package_generate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let baselines = baseline_values(&s, p, &w.fingerprint).await?;
    let baseline = baselines
        .last()
        .filter(|b| {
            matches!(
                b["approval_status"].as_str(),
                Some("APPROVED" | "APPROVED_WITH_EXCEPTIONS")
            )
        })
        .ok_or_else(|| {
            bad("Approve a current final architecture baseline before generating a package")
        })?;
    let id = format!("PKG-{}", Uuid::new_v4());
    let version = all::<Value>(&s.store, p, "engineering_design_packages")
        .await?
        .len()
        + 1;
    let permit = s
        .diagram_slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| bad("Another engineering export is running; retry after completion"))?;
    let record = json!({"id":id,"project_id":p,"final_architecture_baseline_id":baseline["id"],"package_version":version,"generation_status":"QUEUED","generated_at":now(),"generated_by":format!("LOCAL_UNAUTHENTICATED:{}",m.actor),"baseline":baseline,"progress":0});
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, &s, p, &m.expected_fingerprint).await?;
    sqlx::query("INSERT INTO engineering_design_packages VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&record))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    let state = s.clone();
    let work = record.clone();
    tokio::spawn(async move {
        let _permit = permit;
        if let Err(e) = run_package(&state, p, work).await {
            tracing::error!("Engineering package job failed: {}", e.1);
        }
    });
    Ok(Json(record))
}
async fn update_package(s: &AppState, p: Uuid, r: &Value) -> Result<(), ApiError> {
    sqlx::query("UPDATE engineering_design_packages SET snapshot=? WHERE project_id=? AND id=? AND json_extract(snapshot,'$.generation_status') IN ('QUEUED','RUNNING')")
        .bind(encode(r))
        .bind(p.to_string())
        .bind(r["id"].as_str())
        .execute(&s.store.pool)
        .await?;
    Ok(())
}
async fn run_package(s: &AppState, p: Uuid, mut record: Value) -> Result<(), ApiError> {
    record["generation_status"] = json!("RUNNING");
    record["progress"] = json!(15);
    let changed=sqlx::query("UPDATE engineering_design_packages SET snapshot=? WHERE project_id=? AND id=? AND json_extract(snapshot,'$.generation_status')='QUEUED'").bind(encode(&record)).bind(p.to_string()).bind(record["id"].as_str()).execute(&s.store.pool).await?.rows_affected();
    if changed == 0 {
        return Ok(());
    }

    let b = record["baseline"].clone();
    let version = record["package_version"].as_u64().unwrap_or(1) as usize;
    let timestamp = record["generated_at"].clone();
    let task = tokio::task::spawn_blocking(move || -> Result<_, ApiError> {
        let files = export::package_files(&b)?;
        let mut manifest = export::manifest(&b, &files, version);
        manifest["generation_timestamp"] = timestamp;
        let pdf = files
            .get("reports/engineering_architecture.pdf")
            .ok_or_else(|| bad("Missing generated report"))?
            .clone();
        let archive = export::zip_files(files, manifest.clone())?;
        Ok((manifest, pdf, archive, encode(&b).into_bytes()))
    });
    let result = tokio::time::timeout(std::time::Duration::from_secs(45), task).await;
    let built = match result {
        Ok(Ok(Ok(v))) => Ok(v),
        _ => Err("Engineering package generation failed or exceeded 45 seconds"),
    };
    let mut tx = s.store.pool.begin().await?;
    let stored: String = sqlx::query_scalar(
        "SELECT snapshot FROM engineering_design_packages WHERE project_id=? AND id=?",
    )
    .bind(p.to_string())
    .bind(record["id"].as_str())
    .fetch_one(&mut *tx)
    .await?;
    let current: Value = decode(&stored)?;
    if current["generation_status"] == "CANCELLED" {
        return Ok(());
    }
    match built {
        Ok((manifest, pdf, zip, json_bytes)) => {
            use sha2::{Digest, Sha256};
            for (format, mime, bytes) in [
                ("pdf", "application/pdf", pdf),
                ("zip", "application/zip", zip),
                ("json", "application/json", json_bytes),
            ] {
                sqlx::query("INSERT INTO engineering_package_artifacts VALUES (?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(record["id"].as_str())
                    .bind(format)
                    .bind(mime)
                    .bind(format!("{:x}", Sha256::digest(&bytes)))
                    .bind(bytes)
                    .execute(&mut *tx)
                    .await?;
            }
            record["manifest"] = manifest;
            record["generation_status"] = json!("COMPLETED");
            record["progress"] = json!(100);
        }
        Err(message) => {
            record["generation_status"] = json!("FAILED");
            record["error"] = json!(message);
        }
    }
    sqlx::query("UPDATE engineering_design_packages SET snapshot=? WHERE project_id=? AND id=?")
        .bind(encode(&record))
        .bind(p.to_string())
        .bind(record["id"].as_str())
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
async fn package_cancel(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let Json(mut r) = package_detail(State(s.clone()), Path((p, id))).await?;
    if !matches!(r["generation_status"].as_str(), Some("QUEUED" | "RUNNING")) {
        return Err(bad("Only an active job can be cancelled"));
    }
    r["generation_status"] = json!("CANCELLED");
    update_package(&s, p, &r).await?;
    Ok(Json(r))
}
async fn package_download(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    Query(q): Query<ExportQuery>,
) -> Result<Response, ApiError> {
    let Json(record) = package_detail(State(s.clone()), Path((p, id.clone()))).await?;
    if record["generation_status"] != "COMPLETED" {
        return Err(bad("Package is not complete; inspect job status"));
    }
    if !["pdf", "zip", "json"].contains(&q.format.as_str()) {
        return Err(bad("Supported package formats: pdf, zip, json"));
    }
    let row:Option<(String,Vec<u8>)>=sqlx::query_as("SELECT mime,content FROM engineering_package_artifacts WHERE project_id=? AND package_id=? AND format=?").bind(p.to_string()).bind(&id).bind(&q.format).fetch_optional(&s.store.pool).await?;
    let (mime, bytes) = row.ok_or_else(|| bad("Stored package artifact missing"))?;
    Ok(([("content-type", mime)], bytes).into_response())
}

async fn arrange(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Diagram>, ApiError> {
    let m = parse_body(b)?;
    let w = source(&s, p).await?;
    check(&m, &w.fingerprint)?;
    let mut d = latest(&s, p, &id).await?;
    if d.source_fingerprint != w.fingerprint {
        return Err(bad("Regenerate stale diagram first"));
    }
    let mode: LayoutMode =
        serde_json::from_value(m.input.clone()).map_err(|_| bad("Unknown layout mode"))?;
    if mode == LayoutMode::Manual {
        return Err(bad("Save manual layout using the layout endpoint"));
    }
    auto_layout(&mut d, mode);
    d.revision += 1;
    d.lifecycle_status = "UNDER_REVIEW".into();
    save(&s, p, &d, &m).await?;
    Ok(Json(d))
}
