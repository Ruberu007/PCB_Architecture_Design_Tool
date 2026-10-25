//! Project-scoped immutable completeness reports. No writes to M2–M9 baselines.
mod ai;
mod manufacturer;
pub(crate) mod service;
use crate::selection::store::{all, decode, encode, next};
use crate::{AppState, error::ApiError, parse_body};
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::completeness::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
fn bad(s: impl Into<String>) -> ApiError {
    ApiError::bad_request(s)
}
fn now() -> String {
    crate::power::service::now()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    pub expected_fingerprint: String,
    pub expected_revision: Option<i64>,
    pub expected_review_stamp: Option<String>,
    pub actor: String,
    pub input: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyzeInput {
    pub expected_fingerprint: String,
    pub affected_only: bool,
}
#[derive(Serialize)]
pub struct Workspace {
    pub prerequisite_met: bool,
    pub prerequisite_message: String,
    pub fingerprint: String,
    pub review_stamp: String,
    pub runs: Vec<Run>,
    pub findings: Vec<Finding>,
    pub functions: Vec<RequiredFunction>,
    pub dependencies: Vec<Dependency>,
    pub metrics: Metrics,
    pub reviews: Vec<Review>,
    pub resolutions: Vec<ResolutionPlan>,
    pub baselines: Vec<Baseline>,
    pub ai_suggestions: Vec<AiSuggestion>,
    pub selections: Vec<pcb_domain::selection::Selection>,
    pub components: Vec<pcb_domain::components::Component>,
    pub sources: Vec<pcb_domain::research::EngineeringSource>,
    pub evidence: Vec<pcb_domain::research::EngineeringEvidence>,
    pub power_records: Vec<pcb_domain::power::Record>,
    pub interfaces: Vec<pcb_domain::functional::Interface>,
    pub groups: Vec<Group>,
    pub rules: Vec<HardwareCompletenessRule>,
}
pub fn routes() -> Router<AppState> {
    let mut r = Router::new()
        .route(
            "/api/projects/{p}/completeness/dependencies/{id}",
            axum::routing::patch(dependency_edit),
        )
        .route("/api/projects/{p}/completeness/analyze", post(analyze))
        .route(
            "/api/projects/{p}/completeness/dependencies",
            get(collection).post(dependency),
        )
        .route(
            "/api/projects/{p}/completeness/findings/{id}/review",
            post(review),
        )
        .route(
            "/api/projects/{p}/completeness/findings/{id}/resolution",
            post(resolution),
        )
        .route("/api/projects/{p}/completeness/approve", post(approve))
        .route("/api/projects/{p}/completeness/analyze-ai", post(ai_review))
        .route("/api/projects/{p}/completeness/runs/{id}", get(item))
        .route("/api/projects/{p}/completeness/findings/{id}", get(item));
    for path in [
        "workspace",
        "runs",
        "findings",
        "functions",
        "metrics",
        "baseline",
        "history",
    ] {
        r = r.route(
            &format!("/api/projects/{{p}}/completeness/{path}"),
            get(collection),
        );
    }
    r
}
async fn collection(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    OriginalUri(uri): OriginalUri,
) -> Result<Json<Value>, ApiError> {
    let w = service::workspace(&s, p).await?;
    let key = uri.path().rsplit('/').next().unwrap_or("workspace");
    Ok(Json(match key {
        "workspace" => json!(w),
        "runs" => json!(w.runs),
        "findings" => json!(w.findings),
        "functions" => json!(w.functions),
        "dependencies" => json!(w.dependencies),
        "metrics" => json!(w.metrics),
        "baseline" => json!(w.baselines.last()),
        "history" => {
            json!({"runs":w.runs,"reviews":w.reviews,"resolutions":w.resolutions,"baselines":w.baselines})
        }
        _ => Value::Null,
    }))
}
async fn item(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    OriginalUri(uri): OriginalUri,
) -> Result<Json<Value>, ApiError> {
    let w = service::workspace(&s, p).await?;
    let v = if uri.path().contains("/runs/") {
        w.runs.iter().find(|x| x.id == id).map(|v| json!(v))
    } else {
        w.findings.iter().find(|x| x.id == id).map(|v| json!(v))
    };
    Ok(Json(
        v.ok_or_else(|| bad("Record not found in this project"))?,
    ))
}
async fn analyze(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<AnalyzeInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::analyze(&s,p,parse_body(b)?).await?}),
    ))
}
async fn dependency(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::dependency(&s,p,None,parse_body(b)?).await?}),
    ))
}
async fn review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::review(&s,p,&id,parse_body(b)?).await?}),
    ))
}
async fn resolution(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::resolution(&s,p,&id,parse_body(b)?).await?}),
    ))
}
async fn approve(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::approve(&s,p,parse_body(b)?).await?}),
    ))
}
async fn ai_review(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({"id":ai::analyze(&s,p).await?})))
}

async fn dependency_edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::dependency(&s,p,Some(&id),parse_body(b)?).await?}),
    ))
}
