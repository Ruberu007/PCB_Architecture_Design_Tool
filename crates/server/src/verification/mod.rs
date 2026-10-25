//! Scoped verification orchestration; AI and human report approval do not alter outcomes.
mod ai;
mod runs;
pub mod service;
pub(crate) mod store;
use crate::{AppState, error::ApiError, parse_body};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::verification::{
    self as domain, AiSuggestion, AiSuggestionInput, Assumption, AssumptionInput, Baseline,
    Calculation, Coverage, Issue, Link, LinkInput, ManualEvidence, ManualEvidenceInput, Outcome,
    Plan, PlanInput, Result as VerificationResult, Review, ReviewAction, ReviewInput, ReviewStatus,
    Run, engine,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
fn bad(s: impl Into<String>) -> ApiError {
    ApiError::bad_request(s)
}
fn now() -> String {
    crate::power::service::now()
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    pub input: Value,
    pub expected_revision: Option<i64>,
    pub expected_fingerprint: String,
    pub actor: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateInput {
    pub expected_fingerprint: String,
    pub actor: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunInput {
    pub expected_fingerprint: String,
    pub requirement_ids: Vec<String>,
    pub affected_only: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceReviewInput {
    pub expected_fingerprint: String,
    pub expected_revision: i64,
    pub status: ReviewStatus,
    pub rationale: String,
    pub actor: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalInput {
    pub run_id: String,
    pub expected_fingerprint: String,
    pub expected_review_stamp: String,
    pub actor: String,
    pub rationale: String,
    pub acknowledged: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiInput {
    pub requirement_id: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineRefs {
    pub requirements_baseline: String,
    pub architecture_id: String,
    pub functional_baseline_id: String,
    pub power_baseline_id: String,
    pub component_baseline_id: String,
    pub component_baseline_version: i64,
}
#[derive(Serialize)]
pub struct Workspace {
    pub prerequisite_met: bool,
    pub prerequisite_message: String,
    pub fingerprint: String,
    pub review_stamp: String,
    pub baseline_refs: Option<BaselineRefs>,
    pub requirements: Vec<pcb_domain::requirements::EngineeringRequirement>,
    pub plans: Vec<Plan>,
    pub links: Vec<Link>,
    pub evidence: Vec<ManualEvidence>,
    pub assumptions: Vec<Assumption>,
    pub reviews: Vec<Review>,
    pub runs: Vec<Run>,
    pub results: Vec<VerificationResult>,
    pub calculations: Vec<Calculation>,
    pub issues: Vec<Issue>,
    pub coverage: Coverage,
    pub baselines: Vec<Baseline>,
    pub ai_suggestions: Vec<AiSuggestion>,
    pub selections: Vec<pcb_domain::selection::Selection>,
    pub components: Vec<pcb_domain::components::Component>,
    pub parameters: Vec<pcb_domain::components::Parameter>,
    pub sources: Vec<pcb_domain::research::EngineeringSource>,
    pub blocks: Vec<pcb_domain::functional::FunctionalBlock>,
    pub interfaces: Vec<pcb_domain::functional::Interface>,
    pub implementation_options: Vec<(String, String)>,
}
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/verification/workspace", get(workspace))
        .route(
            "/api/projects/{p}/verification/plans",
            get(plans).post(plan_create),
        )
        .route(
            "/api/projects/{p}/verification/plans/generate",
            post(generate),
        )
        .route(
            "/api/projects/{p}/verification/plans/{id}",
            axum::routing::patch(plan_edit),
        )
        .route(
            "/api/projects/{p}/verification/links",
            get(links).post(link_create),
        )
        .route(
            "/api/projects/{p}/verification/links/{id}",
            axum::routing::patch(link_edit),
        )
        .route("/api/projects/{p}/verification/checks", get(checks))
        .route("/api/projects/{p}/verification/run", post(start))
        .route("/api/projects/{p}/verification/runs", get(run_list))
        .route("/api/projects/{p}/verification/runs/{id}", get(run_get))
        .route(
            "/api/projects/{p}/verification/runs/{id}/cancel",
            post(cancel),
        )
        .route(
            "/api/projects/{p}/verification/runs/{id}/inputs",
            get(run_inputs),
        )
        .route("/api/projects/{p}/verification/results", get(results))
        .route(
            "/api/projects/{p}/verification/results/{id}",
            get(result_get),
        )
        .route("/api/projects/{p}/verification/coverage", get(coverage))
        .route("/api/projects/{p}/verification/issues", get(issues))
        .route(
            "/api/projects/{p}/verification/evidence",
            post(evidence_create),
        )
        .route(
            "/api/projects/{p}/verification/evidence/{id}",
            axum::routing::patch(evidence_edit),
        )
        .route(
            "/api/projects/{p}/verification/evidence/{id}/review",
            post(evidence_review),
        )
        .route(
            "/api/projects/{p}/verification/assumptions",
            post(assumption_create),
        )
        .route(
            "/api/projects/{p}/verification/assumptions/{id}",
            axum::routing::patch(assumption_edit),
        )
        .route("/api/projects/{p}/verification/review", post(review))
        .route("/api/projects/{p}/verification/approve", post(approve))
        .route("/api/projects/{p}/verification/baseline", get(baseline))
        .route("/api/projects/{p}/verification/history", get(history))
        .route("/api/projects/{p}/verification/analyze-ai", post(ai_review))
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Workspace>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?))
}
async fn plans(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Plan>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.plans))
}
async fn plan_create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::plan(&s,p,None,parse_body(b)?).await?}),
    ))
}
async fn plan_edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::plan(&s,p,Some(&id),parse_body(b)?).await?}),
    ))
}
async fn generate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<GenerateInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"ids":service::generate(&s,p,parse_body(b)?).await?}),
    ))
}
async fn links(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Link>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.links))
}
async fn link_create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::link(&s,p,None,parse_body(b)?).await?}),
    ))
}
async fn link_edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::link(&s,p,Some(&id),parse_body(b)?).await?}),
    ))
}
async fn checks(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<domain::Check>>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .results
            .into_iter()
            .flat_map(|r| r.checks)
            .collect(),
    ))
}
async fn start(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<RunInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({"id":runs::start(&s,p,parse_body(b)?).await?})))
}
async fn run_list(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Run>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.runs))
}
async fn run_get(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .runs
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| bad("Verification run not found in this project"))?,
    ))
}
async fn run_inputs(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<Value>>, ApiError> {
    store::run(&s, p, &id).await?;
    use sqlx::Row;
    let rows=sqlx::query("SELECT entity_kind,entity_id,snapshot FROM verification_run_inputs WHERE project_id=? AND run_id=? ORDER BY rowid").bind(p.to_string()).bind(id).fetch_all(&s.store.pool).await?;
    Ok(Json(rows.iter().map(|r|json!({"kind":r.get::<String,_>("entity_kind"),"id":r.get::<String,_>("entity_id"),"input":serde_json::from_str::<Value>(&r.get::<String,_>("snapshot")).unwrap_or(Value::Null)})).collect()))
}
async fn cancel(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    runs::cancel(&s, p, &id).await?;
    Ok(Json(json!({"id":id})))
}
async fn results(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<VerificationResult>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.results))
}
async fn result_get(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<VerificationResult>, ApiError> {
    Ok(Json(service::result(&s, p, &id).await?))
}
async fn coverage(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Coverage>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.coverage))
}
async fn issues(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Issue>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.issues))
}
async fn evidence_create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::evidence(&s,p,None,parse_body(b)?).await?}),
    ))
}
async fn evidence_edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::evidence(&s,p,Some(&id),parse_body(b)?).await?}),
    ))
}
async fn evidence_review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<EvidenceReviewInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    service::review_evidence(&s, p, &id, parse_body(b)?).await?;
    Ok(Json(json!({"id":id})))
}
async fn assumption_create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::assumption(&s,p,None,parse_body(b)?).await?}),
    ))
}
async fn assumption_edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::assumption(&s,p,Some(&id),parse_body(b)?).await?}),
    ))
}
async fn review(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::review(&s,p,parse_body(b)?).await?}),
    ))
}
async fn approve(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<ApprovalInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::approve(&s,p,parse_body(b)?).await?}),
    ))
}
async fn baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Baseline>>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .baselines
            .into_iter()
            .last(),
    ))
}
async fn history(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Value>>, ApiError> {
    Ok(Json(service::history(&s, p).await?))
}
async fn ai_review(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<AiInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":ai::analyze(&s,p,&parse_body(b)?.requirement_id).await?}),
    ))
}
