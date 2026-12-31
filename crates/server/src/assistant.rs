//! Drafts for the guided AI assistant. Nothing here is saved, selected or approved:
//! the frontend sends an accepted draft through the normal, validated project routes.
use crate::{AppState, error::ApiError, parse_body};
use ai_providers::StructuredRequest;
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    routing::post,
};
use pcb_domain::{comparison::check_text, components::ComponentInput, research::TrustTier};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::HashSet;
use uuid::Uuid;

const MAX_PROMPT: usize = 96_000;
const MAX_PARTS: usize = 3;
const MAX_NOTES: usize = 25;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/assistant/parts", post(parts))
        .route(
            "/api/projects/{p}/assistant/review-notes",
            post(review_notes),
        )
}

fn invalid(what: &str) -> ApiError {
    ApiError(
        StatusCode::BAD_GATEWAY,
        "INVALID_ASSISTANT_DRAFT",
        format!("The AI answer was not usable: {what}. Nothing was saved. Please try again"),
    )
}

async fn draft<T: DeserializeOwned>(
    s: &AppState,
    system_prompt: &str,
    prompt: Value,
    schema: &str,
) -> Result<T, ApiError> {
    let _permit = s.analysis_slots.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "AI_BUSY",
            "An analysis is already running".into(),
        )
    })?;
    let provider =
        s.ai.read()
            .await
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("Connect an AI model first"))?
            .provider
            .clone();
    let prompt = prompt.to_string();
    if prompt.len() > MAX_PROMPT {
        return Err(ApiError::bad_request(
            "This project is too large for one AI request; continue on the stage page",
        ));
    }
    let schema: Value = serde_json::from_str(schema).expect("checked schema");
    let response = tokio::time::timeout(
        ai_providers::STRUCTURED_TIMEOUT,
        provider.structured(StructuredRequest {
            system_prompt,
            prompt: &prompt,
            schema: &schema,
        }),
    )
    .await
    .map_err(|_| {
        ApiError(
            StatusCode::GATEWAY_TIMEOUT,
            "ASSISTANT_AI_TIMEOUT",
            "The AI did not answer in time. Nothing was saved".into(),
        )
    })??;
    let value: Value =
        serde_json::from_str(&response.text).map_err(|_| invalid("it is not valid JSON"))?;
    if !crate::requirements::schema::valid(&value, &schema) {
        return Err(invalid("it does not follow the required format"));
    }
    serde_json::from_value(value).map_err(|_| invalid("it does not follow the required format"))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PartsInput {
    functional_block_id: String,
}
#[derive(Deserialize)]
struct SuggestedPart {
    manufacturer: String,
    manufacturer_part_number: String,
    description: String,
    category: String,
    package: Option<String>,
    product_url: Option<String>,
    datasheet_url: Option<String>,
    reason: String,
}
#[derive(Deserialize)]
struct SuggestedParts {
    parts: Vec<SuggestedPart>,
}
#[derive(Serialize)]
struct PartDraft {
    component: ComponentInput,
    reason: String,
}
#[derive(Serialize)]
struct RefusedPart {
    part: String,
    why: String,
}
#[derive(Serialize)]
struct PartsOutput {
    parts: Vec<PartDraft>,
    refused: Vec<RefusedPart>,
}

/// Part numbers from the model are only search leads. The import route must still find the exact
/// number in a document from the manufacturer before the part counts as a real one.
async fn parts(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<PartsInput>, JsonRejection>,
) -> Result<Json<PartsOutput>, ApiError> {
    let input = parse_body(body)?;
    let w = crate::components::service::workspace(&s, p).await?;
    let block = crate::components::service::block(&w, &input.functional_block_id)?;
    let registry = &s.research.registry;
    let allowed = registry
        .sources
        .iter()
        .filter(|r| r.tier == TrustTier::Tier1Manufacturer)
        .map(|r| json!({"manufacturer":r.manufacturer,"domains":r.domains}))
        .collect::<Vec<_>>();
    let requirements = w
        .requirements
        .iter()
        .filter(|r| block.input.requirement_ids.contains(&r.id))
        .map(|r| json!({"id":r.id,"content":r.content}))
        .collect::<Vec<_>>();
    let constraints = w
        .plans
        .iter()
        .rev()
        .find(|v| v.functional_block_id == block.id)
        .map(|v| json!(v.constraints));
    let already = w
        .candidates
        .iter()
        .filter(|c| c.functional_block_id == block.id)
        .filter_map(|c| w.components.iter().find(|v| v.id == c.component_id))
        .map(|c| c.input.manufacturer_part_number.clone())
        .collect::<Vec<_>>();
    let result: SuggestedParts = draft(
        &s,
        include_str!("prompts/parts-v1.txt"),
        json!({"task":"Propose parts for this block","block":block.input,"requirements":requirements,"search_criteria":constraints,"do_not_repeat":already,"allowed_manufacturers":allowed}),
        include_str!("../../domain/schema/part-suggestion-v1.json"),
    )
    .await?;
    let mut output = PartsOutput {
        parts: vec![],
        refused: vec![],
    };
    let mut seen = HashSet::new();
    for part in result.parts {
        let label = format!("{} {}", part.manufacturer, part.manufacturer_part_number);
        let official = |url: Option<String>| {
            url.filter(|u| {
                crate::research::policy::canonicalize(u).is_ok_and(|u| {
                    registry.classify(u.host_str().unwrap_or("")).0 == TrustTier::Tier1Manufacturer
                })
            })
        };
        let component = ComponentInput {
            manufacturer: part.manufacturer,
            manufacturer_part_number: part.manufacturer_part_number,
            description: part.description,
            category: part.category,
            package: part.package.filter(|v| !v.trim().is_empty()),
            mounting_type: None,
            product_url: official(part.product_url),
            datasheet_url: official(part.datasheet_url),
        };
        let why = if output.parts.len() == MAX_PARTS {
            Some("only three parts are checked for each block")
        } else if component.validate().is_err() || check_text(&part.reason, 2000).is_err() {
            Some("the part data is incomplete")
        } else if component.product_url.is_none() && component.datasheet_url.is_none() {
            Some("the AI gave no address on an official manufacturer website")
        } else if already
            .iter()
            .any(|v| v.eq_ignore_ascii_case(component.manufacturer_part_number.trim()))
            || !seen.insert(
                component
                    .manufacturer_part_number
                    .trim()
                    .to_ascii_uppercase(),
            )
        {
            Some("this part is already in the list")
        } else {
            None
        };
        match why {
            Some(why) => output.refused.push(RefusedPart {
                part: label.chars().take(200).collect(),
                why: why.into(),
            }),
            None => output.parts.push(PartDraft {
                component,
                reason: part.reason,
            }),
        }
    }
    Ok(Json(output))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NotesInput {
    stage: String,
    items: Vec<NoteItem>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NoteItem {
    key: String,
    title: String,
    detail: String,
}
#[derive(Deserialize, Serialize)]
struct Notes {
    notes: Vec<Note>,
}
#[derive(Deserialize, Serialize)]
struct Note {
    key: String,
    justification: String,
    known_risk: String,
    corrective_action: String,
}
async fn review_notes(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<NotesInput>, JsonRejection>,
) -> Result<Json<Notes>, ApiError> {
    let input = parse_body(body)?;
    let project = s.store.get(p).await?.ok_or_else(|| {
        ApiError(
            StatusCode::NOT_FOUND,
            "PROJECT_NOT_FOUND",
            "Project not found".into(),
        )
    })?;
    let bad = |e: pcb_domain::DomainError| ApiError::bad_request(e.0);
    check_text(&input.stage, 80).map_err(bad)?;
    if input.items.is_empty() || input.items.len() > MAX_NOTES {
        return Err(ApiError::bad_request("Send 1 to 25 open points"));
    }
    let mut keys = HashSet::new();
    for item in &input.items {
        check_text(&item.key, 400).map_err(bad)?;
        check_text(&item.title, 1000).map_err(bad)?;
        if item.detail.len() > 4000 || !keys.insert(item.key.as_str()) {
            return Err(ApiError::bad_request("Invalid or repeated open point"));
        }
    }
    let output: Notes = draft(
        &s,
        include_str!("prompts/review-notes-v1.txt"),
        json!({"stage":input.stage,"product":{"name":project.name,"requirements":project.natural_language_requirements},"items":input.items}),
        include_str!("../../domain/schema/review-notes-v1.json"),
    )
    .await?;
    let answered = output
        .notes
        .iter()
        .map(|n| n.key.as_str())
        .collect::<HashSet<_>>();
    if answered != keys || output.notes.len() != keys.len() {
        return Err(invalid("some open points have no note"));
    }
    for n in &output.notes {
        for text in [&n.justification, &n.known_risk, &n.corrective_action] {
            check_text(text, 4000).map_err(|_| invalid("a note is empty or too long"))?;
        }
    }
    Ok(Json(output))
}
