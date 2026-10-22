//! Transport for versioned power planning. All estimates are computed by the Rust domain engine.
pub mod service;
use crate::{AppState, error::ApiError, parse_body, store::ProjectStore};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::power::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
#[derive(Serialize)]
pub struct Workspace {
    pub functional: pcb_domain::functional::FunctionalWorkspace,
    pub prerequisite_met: bool,
    pub architecture: Option<Architecture>,
    pub architectures: Vec<Architecture>,
    pub records: Vec<Record>,
    pub calculations: Vec<Calculation>,
    pub baselines: Vec<Baseline>,
    pub fingerprint: String,
    pub schema: Value,
    pub templates: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
    pub name: String,
    pub description: String,
    pub warning_margin_percent: f64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    pub entity: Entity,
    pub expected_revision: Option<i64>,
    pub rationale: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub status: Review,
    pub expected_revision: i64,
    pub rationale: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pub expected_fingerprint: String,
    pub rationale: String,
    pub acknowledged: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueReview {
    pub status: IssueStatus,
    pub rationale: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposed {
    pub key: String,
    pub entity: Entity,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    pub records: Vec<Proposed>,
}
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/power-workspace", get(workspace))
        .route(
            "/api/projects/{p}/power-architecture",
            get(workspace).post(create).patch(edit_architecture),
        )
        .route("/api/projects/{p}/power-records", get(records).post(save))
        .route(
            "/api/projects/{p}/power-records/{id}",
            axum::routing::patch(edit).delete(delete),
        )
        .route("/api/projects/{p}/power-records/{id}/review", post(review))
        .route("/api/projects/{p}/power-records/{id}/history", get(history))
        .route(
            "/api/projects/{p}/power-architecture/calculate",
            post(calculate),
        )
        .route(
            "/api/projects/{p}/power-architecture/validate",
            post(validate),
        )
        .route(
            "/api/projects/{p}/power-architecture/approve",
            post(approve),
        )
        .route(
            "/api/projects/{p}/power-architecture/suggest",
            post(suggest),
        )
        .route("/api/projects/{p}/power-architecture/budget", get(budget))
        .route(
            "/api/projects/{p}/power-architecture/battery-runtime",
            get(runtime),
        )
        .route("/api/projects/{p}/power-architecture/issues", get(issues))
        .route(
            "/api/projects/{p}/power-architecture/issues/{id}/review",
            post(issue_review),
        )
        .route(
            "/api/projects/{p}/power-architecture/baseline",
            get(baseline),
        )
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Workspace>, ApiError> {
    Ok(Json(service::workspace(&s.store, p).await?))
}
async fn create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Create>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::create(&s.store,p,parse_body(b)?).await?}),
    ))
}
async fn records(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Record>>, ApiError> {
    Ok(Json(service::workspace(&s.store, p).await?.records))
}
async fn save(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Save>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::save(&s.store,p,parse_body(b)?,None).await?}),
    ))
}
async fn edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Save>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::save(&s.store,p,parse_body(b)?,Some(&id)).await?}),
    ))
}
async fn delete(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    service::delete(&s.store, p, &id).await?;
    Ok(Json(json!({"deleted":true})))
}
async fn review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    service::review(&s.store, p, &id, parse_body(b)?).await?;
    Ok(Json(json!({"reviewed":true})))
}
async fn calculate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Calculation>, ApiError> {
    Ok(Json(service::calculate(&s.store, p, false).await?))
}
async fn validate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Calculation>, ApiError> {
    Ok(Json(service::calculate(&s.store, p, true).await?))
}
async fn approve(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Approval>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::approve(&s.store,p,parse_body(b)?).await?}),
    ))
}
async fn suggest(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({"ids":service::suggest(&s,p).await?})))
}
async fn budget(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Calculation>>, ApiError> {
    Ok(Json(
        service::workspace(&s.store, p)
            .await?
            .calculations
            .into_iter()
            .next(),
    ))
}
async fn runtime(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Runtime>>, ApiError> {
    Ok(Json(
        service::workspace(&s.store, p)
            .await?
            .calculations
            .into_iter()
            .next()
            .map(|c| c.runtimes)
            .unwrap_or_default(),
    ))
}
async fn issues(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Issue>>, ApiError> {
    Ok(Json(
        service::workspace(&s.store, p)
            .await?
            .calculations
            .into_iter()
            .next()
            .map(|c| c.issues)
            .unwrap_or_default(),
    ))
}
async fn baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Baseline>>, ApiError> {
    Ok(Json(
        service::workspace(&s.store, p)
            .await?
            .baselines
            .into_iter()
            .find(|b| b.status == "CURRENT"),
    ))
}
async fn issue_review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<IssueReview>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    service::issue_review(&s.store, p, &id, parse_body(b)?).await?;
    Ok(Json(json!({"reviewed":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditArchitecture {
    pub name: String,
    pub description: String,
    pub warning_margin_percent: f64,
    pub expected_revision: i64,
}
async fn edit_architecture(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<EditArchitecture>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    service::edit_architecture(&s.store, p, parse_body(b)?).await?;
    Ok(Json(json!({"updated":true})))
}
async fn history(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<Value>>, ApiError> {
    Ok(Json(service::history(&s.store, p, &id).await?))
}
