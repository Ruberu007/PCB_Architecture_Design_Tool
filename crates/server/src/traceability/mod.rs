mod ai;
mod export;
mod projection;
pub(crate) mod service;
use crate::selection::store::{all, decode, encode, next};
use crate::{AppState, error::ApiError, parse_body};
use axum::{
    Json, Router,
    extract::{OriginalUri, Path, Query, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::traceability::engine;
use pcb_domain::traceability::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;
fn digest<T: Serialize>(v: &T) -> String {
    format!("{:x}", Sha256::digest(encode(v)))
}
fn bad(v: impl Into<String>) -> ApiError {
    ApiError::bad_request(v)
}
fn now() -> String {
    crate::power::service::now()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    pub expected_fingerprint: String,
    pub expected_review_stamp: Option<String>,
    pub expected_revision: Option<i64>,
    pub actor: String,
    pub input: Value,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TraversalQuery {
    pub depth: Option<usize>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub include_noncurrent: Option<bool>,
}
#[derive(Serialize)]
pub struct Workspace {
    pub project_id: String,
    pub project_name: String,
    pub fingerprint: String,
    pub review_stamp: String,
    pub prerequisite_met: bool,
    pub prerequisite_message: String,
    pub assessment: Assessment,
    pub relationships: Vec<LinkRecord>,
    pub edge_reviews: Vec<EdgeReview>,
    pub issue_reviews: Vec<IssueReview>,
    pub impacts: Vec<Impact>,
    pub impact_reviews: Vec<ImpactReview>,
    pub baselines: Vec<Baseline>,
    pub exports: Vec<ExportRecord>,
    pub relationship_types: Vec<Relationship>,
}
pub fn routes() -> Router<AppState> {
    let mut r = Router::new()
        .route(
            "/api/projects/{p}/traceability/relationships",
            post(link_create),
        )
        .route(
            "/api/projects/{p}/traceability/relationships/{id}",
            axum::routing::patch(link_edit),
        )
        .route(
            "/api/projects/{p}/traceability/relationships/{id}/review",
            post(link_review),
        )
        .route(
            "/api/projects/{p}/traceability/issues/review",
            post(issue_review),
        )
        .route(
            "/api/projects/{p}/traceability/impact/analyze",
            post(impact),
        )
        .route(
            "/api/projects/{p}/traceability/impact/{id}/review",
            post(impact_review),
        )
        .route(
            "/api/projects/{p}/traceability/artifacts/{kind}/{id}",
            get(artifact),
        )
        .route(
            "/api/projects/{p}/traceability/forward/{kind}/{id}",
            get(traversal),
        )
        .route(
            "/api/projects/{p}/traceability/backward/{kind}/{id}",
            get(traversal),
        )
        .route("/api/projects/{p}/traceability/rebuild", post(rebuild))
        .route(
            "/api/projects/{p}/traceability/analyze-ai",
            post(ai_suggest),
        )
        .route("/api/projects/{p}/traceability/approve", post(approve))
        .route("/api/projects/{p}/traceability/export", get(export_get));
    for name in [
        "workspace",
        "graph",
        "matrix",
        "coverage",
        "issues",
        "baseline",
        "history",
        "impact/history",
    ] {
        r = r.route(
            &format!("/api/projects/{{p}}/traceability/{name}"),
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
    let path = uri.path();
    let key = path.rsplit('/').next().unwrap_or("workspace");
    Ok(Json(match key {
        "graph" => json!(w.assessment.graph),
        "matrix" => json!(w.assessment.matrix),
        "coverage" => json!(w.assessment.coverage),
        "issues" => json!(w.assessment.issues),
        "baseline" => json!(w.baselines.last()),
        "history" if path.contains("/impact/") => {
            json!({"impacts":w.impacts,"reviews":w.impact_reviews})
        }
        "history" => {
            json!({"baselines":w.baselines,"edge_reviews":w.edge_reviews,"issue_reviews":w.issue_reviews,"exports":w.exports})
        }
        _ => json!(w),
    }))
}
fn artifact_type(v: &str) -> Result<ArtifactType, ApiError> {
    serde_json::from_value(json!(v)).map_err(|_| bad("Unknown artifact type"))
}
async fn artifact(
    State(s): State<AppState>,
    Path((p, kind, id)): Path<(Uuid, String, String)>,
) -> Result<Json<Node>, ApiError> {
    let w = service::workspace(&s, p).await?;
    let nid = node_id(artifact_type(&kind)?, &id);
    Ok(Json(
        w.assessment
            .graph
            .nodes
            .into_iter()
            .find(|n| n.id == nid)
            .ok_or_else(|| bad("Artifact not found in this project"))?,
    ))
}
async fn traversal(
    State(s): State<AppState>,
    Path((p, kind, id)): Path<(Uuid, String, String)>,
    OriginalUri(uri): OriginalUri,
    Query(q): Query<TraversalQuery>,
) -> Result<Json<Traversal>, ApiError> {
    let w = service::workspace(&s, p).await?;
    let nid = node_id(artifact_type(&kind)?, &id);
    if !w.assessment.graph.nodes.iter().any(|n| n.id == nid) {
        return Err(bad("Artifact not found in this project"));
    }
    if q.depth.is_some_and(|n| n == 0 || n > 12)
        || q.limit.is_some_and(|n| n == 0 || n > 500)
        || q.offset.is_some_and(|n| n > 5000)
    {
        return Err(bad(
            "Traversal depth 1–12, limit 1–500, offset 0–5000 required",
        ));
    }
    Ok(Json(engine::traverse(
        &w.assessment.graph,
        &nid,
        if uri.path().contains("/backward/") {
            Direction::Backward
        } else {
            Direction::Forward
        },
        q.depth.unwrap_or(6),
        q.limit.unwrap_or(100),
        q.offset.unwrap_or(0),
        q.include_noncurrent.unwrap_or(false),
    )))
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
async fn link_review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::review_link(&s,p,&id,parse_body(b)?).await?}),
    ))
}
async fn issue_review(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::review_issue(&s,p,parse_body(b)?).await?}),
    ))
}
async fn impact(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::impact(&s,p,parse_body(b)?).await?}),
    ))
}
async fn impact_review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::review_impact(&s,p,&id,parse_body(b)?).await?}),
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
async fn rebuild(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"fingerprint":service::workspace(&s,p).await?.fingerprint}),
    ))
}
async fn ai_suggest(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({"id":ai::suggest(&s,p,parse_body(b)?).await?})))
}
async fn export_get(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    Query(q): Query<export::ExportQuery>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(export::generate(&s, p, q).await?))
}
