//! Milestone 5 transport boundary. Business rules belong in domain/service modules.
mod ai;
pub mod service;
pub(crate) mod store;
use crate::{AppState, error::ApiError, parse_body, store::ProjectStore};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::functional::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use service::*;
use uuid::Uuid;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/functional-workspace", get(workspace))
        .route(
            "/api/projects/{p}/functional-blocks",
            get(blocks).post(create),
        )
        .route(
            "/api/projects/{p}/functional-blocks/generate",
            post(generate),
        )
        .route("/api/projects/{p}/functional-blocks/derive", post(derive))
        .route(
            "/api/projects/{p}/functional-blocks/{id}",
            get(detail).patch(edit).delete(delete_block),
        )
        .route(
            "/api/projects/{p}/functional-blocks/{id}/approve",
            post(approve_block),
        )
        .route(
            "/api/projects/{p}/functional-blocks/{id}/reject",
            post(reject_block),
        )
        .route(
            "/api/projects/{p}/functional-blocks/{id}/review",
            post(review_block),
        )
        .route(
            "/api/projects/{p}/functional-blocks/{id}/history",
            get(history),
        )
        .route(
            "/api/projects/{p}/functional-dependencies",
            get(dependencies).post(add_dependency),
        )
        .route(
            "/api/projects/{p}/functional-dependencies/{id}",
            axum::routing::patch(edit_dependency),
        )
        .route(
            "/api/projects/{p}/functional-dependencies/{id}/review",
            post(review_dependency),
        )
        .route(
            "/api/projects/{p}/functional-interfaces",
            get(interfaces).post(add_interface),
        )
        .route(
            "/api/projects/{p}/functional-interfaces/{id}",
            axum::routing::patch(edit_interface),
        )
        .route(
            "/api/projects/{p}/functional-interfaces/{id}/review",
            post(review_interface),
        )
        .route(
            "/api/projects/{p}/functional-allocations",
            get(allocations).put(save_allocation),
        )
        .route(
            "/api/projects/{p}/functional-allocations/{id}/review",
            post(review_allocation),
        )
        .route("/api/projects/{p}/functional-issues", get(issues))
        .route(
            "/api/projects/{p}/functional-issues/{id}/review",
            post(review_issue),
        )
        .route(
            "/api/projects/{p}/functional-architecture/validate",
            post(validate),
        )
        .route(
            "/api/projects/{p}/functional-architecture/approve",
            post(approve),
        )
        .route(
            "/api/projects/{p}/functional-architecture/baseline",
            get(baseline),
        )
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<FunctionalWorkspace>, ApiError> {
    Ok(Json(FunctionalBlockService::workspace(&s.store, p).await?))
}
async fn blocks(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<FunctionalBlock>>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p).await?.blocks,
    ))
}
async fn detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<FunctionalBlock>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p)
            .await?
            .blocks
            .into_iter()
            .find(|b| b.id == id)
            .ok_or_else(missing)?,
    ))
}
async fn create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<BlockInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":FunctionalBlockService::save(&s.store,p,&parse_body(body)?,None).await?}),
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit<T> {
    input: T,
    expected_revision: i64,
}
async fn edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Edit<BlockInput>>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    Ok(Json(
        json!({"id":FunctionalBlockService::save(&s.store,p,&b.input,Some((&id,b.expected_revision))).await?}),
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    expected_revision: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewInput {
    expected_revision: i64,
    status: Review,
}
async fn delete_block(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Revision>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    FunctionalBlockService::delete(&s.store, p, &id, parse_body(body)?.expected_revision).await?;
    Ok(Json(json!({"deleted":true})))
}
async fn approve_block(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Revision>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    FunctionalBlockService::review(
        &s.store,
        p,
        &id,
        parse_body(body)?.expected_revision,
        Review::Approved,
    )
    .await?;
    Ok(Json(json!({"saved":true})))
}
async fn reject_block(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Revision>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    FunctionalBlockService::review(
        &s.store,
        p,
        &id,
        parse_body(body)?.expected_revision,
        Review::Rejected,
    )
    .await?;
    Ok(Json(json!({"saved":true})))
}
async fn review_block(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    FunctionalBlockService::review(&s.store, p, &id, b.expected_revision, b.status).await?;
    Ok(Json(json!({"saved":true})))
}
async fn dependencies(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Dependency>>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p)
            .await?
            .dependencies,
    ))
}
async fn interfaces(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Interface>>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p)
            .await?
            .interfaces,
    ))
}
async fn add_dependency(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<DependencyInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":BlockDependencyService::save(&s.store,p,&parse_body(body)?,None).await?}),
    ))
}
async fn edit_dependency(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Edit<DependencyInput>>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    Ok(Json(
        json!({"id":BlockDependencyService::save(&s.store,p,&b.input,Some((&id,b.expected_revision))).await?}),
    ))
}
async fn add_interface(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<InterfaceInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":InterfaceService::save(&s.store,p,&parse_body(body)?,None).await?}),
    ))
}
async fn edit_interface(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Edit<InterfaceInput>>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    Ok(Json(
        json!({"id":InterfaceService::save(&s.store,p,&b.input,Some((&id,b.expected_revision))).await?}),
    ))
}
macro_rules! relation_review {($name:ident,$kind:literal)=>{async fn $name(State(s):State<AppState>,Path((p,id)):Path<(Uuid,String)>,body:Result<Json<ReviewInput>,JsonRejection>)->Result<Json<Value>,ApiError>{let b=parse_body(body)?;review_relation(&s.store,p,$kind,&id,b.expected_revision,b.status).await?;Ok(Json(json!({"saved":true})))}};}
relation_review!(review_dependency, "DEP");
relation_review!(review_interface, "IF");
relation_review!(review_allocation, "ALLOC");
async fn allocations(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let w = FunctionalBlockService::workspace(&s.store, p).await?;
    Ok(Json(
        json!({"allocations":w.allocations,"matrix":w.allocation_matrix}),
    ))
}
async fn save_allocation(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<AllocationInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":RequirementAllocationService::save(&s.store,p,&parse_body(body)?).await?}),
    ))
}
async fn issues(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Issue>>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p).await?.issues,
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueReview {
    status: IssueStatus,
    rationale: String,
}
async fn review_issue(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<IssueReview>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    FunctionalValidationService::review_issue(&s.store, p, &id, b.status, &b.rationale).await?;
    Ok(Json(json!({"saved":true})))
}
async fn validate(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":FunctionalValidationService::validate(&s.store,p).await?}),
    ))
}
async fn approve(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<ApprovalInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":FunctionalBaselineService::approve(&s.store,p,&parse_body(body)?).await?}),
    ))
}
async fn baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Baseline>>, ApiError> {
    Ok(Json(
        FunctionalBlockService::workspace(&s.store, p)
            .await?
            .baselines
            .into_iter()
            .rev()
            .find(|b| b.status == "CURRENT"),
    ))
}
async fn derive(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":FunctionalDecompositionService::derive(&s.store,p).await?}),
    ))
}
async fn generate(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({"id":ai::generate(&s,p).await?})))
}
async fn history(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let w = FunctionalBlockService::workspace(&s.store, p).await?;
    if !w.blocks.iter().any(|b| b.id == id) {
        return Err(missing());
    }
    let rows=sqlx::query_scalar::<_,String>("SELECT snapshot FROM functional_revisions WHERE project_id=? AND entity_id=? ORDER BY revision").bind(p.to_string()).bind(&id).fetch_all(&s.store.pool).await?;
    Ok(Json(json!(
        rows.iter()
            .map(|r| store::decode::<Value>(r))
            .collect::<Result<Vec<_>, _>>()?
    )))
}
