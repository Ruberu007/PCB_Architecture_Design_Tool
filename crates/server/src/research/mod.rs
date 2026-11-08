//! Bounded, replaceable discovery and grounded extraction. Research never edits requirements.
pub mod documents;
pub mod evidence;
pub mod policy;
pub(crate) mod scope;
pub mod search;
pub(crate) mod store;
use crate::{AppState, error::ApiError, parse_body};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    routing::{get, post},
};
use documents::{DocumentFetcher, DocumentParser, PublicDocumentFetcher, TechnicalDocumentParser};
use pcb_domain::{
    requirements::{EngineeringRequirement, ReviewStatus},
    research::*,
};
use policy::TrustedSourceRegistry;
use search::{BraveSearchProvider, NoSearchProvider, SearchProvider, SearchResult};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{sync::Arc, time::Duration};
use tokio::sync::Semaphore;
use uuid::Uuid;
#[derive(Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ResearchLimits {
    pub max_queries: usize,
    pub max_sources: usize,
    pub max_document_bytes: usize,
    pub max_extraction_calls: usize,
    pub max_chunks: usize,
    pub overall_seconds: u64,
}
impl Default for ResearchLimits {
    fn default() -> Self {
        Self {
            max_queries: 6,
            max_sources: 8,
            max_document_bytes: 8 * 1024 * 1024,
            max_extraction_calls: 4,
            max_chunks: 6,
            overall_seconds: 180,
        }
    }
}
impl ResearchLimits {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=12).contains(&self.max_queries)
            || !(1..=16).contains(&self.max_sources)
            || !(1024..=16 * 1024 * 1024).contains(&self.max_document_bytes)
            || self.max_extraction_calls > 8
            || !(1..=10).contains(&self.max_chunks)
            || !(10..=300).contains(&self.overall_seconds)
        {
            Err("Research limits exceed allowed bounds")
        } else {
            Ok(())
        }
    }
}
pub struct ResearchRuntime {
    pub search: Arc<dyn SearchProvider>,
    pub fetcher: Arc<dyn DocumentFetcher>,
    pub parser: Arc<dyn DocumentParser>,
    pub registry: TrustedSourceRegistry,
    pub limits: ResearchLimits,
    pub configuration_error: Option<String>,
    pub(crate) jobs: Arc<Semaphore>,
    pub(crate) component_launches: tokio::sync::Mutex<()>,
    pub(crate) parsers: Arc<Semaphore>,
}
impl Default for ResearchRuntime {
    fn default() -> Self {
        let mut runtime = Self::new(
            Arc::new(NoSearchProvider),
            Arc::new(PublicDocumentFetcher),
            Arc::new(TechnicalDocumentParser),
            TrustedSourceRegistry::default(),
            ResearchLimits::default(),
        );
        if let Ok(key) = std::env::var("PCB_SEARCH_API_KEY") {
            match BraveSearchProvider::new(key) {
                Ok(p) => runtime.search = Arc::new(p),
                Err(e) => runtime.configuration_error = Some(e.into()),
            }
        }
        if let Ok(path) = std::env::var("PCB_SOURCE_REGISTRY") {
            match std::fs::read_to_string(path)
                .ok()
                .and_then(|s| TrustedSourceRegistry::from_toml(&s).ok())
            {
                Some(r) => runtime.registry = r,
                None => {
                    runtime.configuration_error =
                        Some("Unable to load configured source registry".into())
                }
            }
        }
        if let Ok(raw) = std::env::var("PCB_RESEARCH_LIMITS") {
            match serde_json::from_str::<ResearchLimits>(&raw) {
                Ok(l) if l.validate().is_ok() => runtime.limits = l,
                _ => {
                    runtime.configuration_error =
                        Some("Invalid research limits configuration".into())
                }
            }
        }
        runtime
    }
}
impl ResearchRuntime {
    pub fn new(
        search: Arc<dyn SearchProvider>,
        fetcher: Arc<dyn DocumentFetcher>,
        parser: Arc<dyn DocumentParser>,
        registry: TrustedSourceRegistry,
        limits: ResearchLimits,
    ) -> Self {
        let configuration_error = limits.validate().err().map(str::to_owned);
        Self {
            search,
            fetcher,
            parser,
            registry,
            limits,
            configuration_error,
            jobs: Arc::new(Semaphore::new(2)),
            component_launches: tokio::sync::Mutex::new(()),
            parsers: Arc::new(Semaphore::new(2)),
        }
    }
}
impl AppState {
    pub fn with_research(mut self, runtime: ResearchRuntime) -> Self {
        self.research = Arc::new(runtime);
        self
    }
}
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/research/config", get(configuration))
        .route("/api/projects/{id}/research", get(workspace).post(start))
        .route("/api/projects/{id}/research/{sid}", get(session))
        .route("/api/projects/{id}/sources", get(sources))
        .route("/api/projects/{id}/sources/import", post(import))
        .route("/api/projects/{id}/sources/{rid}", get(source))
        .route(
            "/api/projects/{id}/sources/{rid}/review",
            post(review_source),
        )
        .route("/api/projects/{id}/evidence", get(evidence))
        .route(
            "/api/projects/{id}/evidence/{rid}",
            get(evidence_detail).patch(edit_evidence),
        )
        .route(
            "/api/projects/{id}/evidence/{rid}/approve",
            post(approve_evidence),
        )
        .route(
            "/api/projects/{id}/evidence/{rid}/reject",
            post(reject_evidence),
        )
        .route("/api/projects/{id}/architectures", get(architectures))
        .route("/api/projects/{id}/architectures/{rid}", get(architecture))
        .route(
            "/api/projects/{id}/architectures/{rid}/approve",
            post(approve_architecture),
        )
        .route(
            "/api/projects/{id}/architectures/{rid}/reject",
            post(reject_architecture),
        )
}
async fn configuration(State(s): State<AppState>) -> Json<Value> {
    Json(
        json!({"search_provider":s.research.search.name(),"automatic_search":s.research.search.name()!="MANUAL_URLS","configuration_error":s.research.configuration_error,"max_queries":s.research.limits.max_queries,"max_sources":s.research.limits.max_sources,"max_extraction_calls":s.research.limits.max_extraction_calls}),
    )
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<ResearchWorkspace>, ApiError> {
    Ok(Json(s.store.research_workspace(p).await?))
}
async fn session(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<ResearchSession>, ApiError> {
    Ok(Json(
        s.store
            .research_workspace(p)
            .await?
            .sessions
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(store::missing)?,
    ))
}
async fn sources(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<EngineeringSource>>, ApiError> {
    Ok(Json(s.store.research_workspace(p).await?.sources))
}
async fn evidence(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<EngineeringEvidence>>, ApiError> {
    Ok(Json(s.store.research_workspace(p).await?.evidence))
}
async fn architectures(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<ReferenceArchitecture>>, ApiError> {
    Ok(Json(s.store.research_workspace(p).await?.architectures))
}
async fn source(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let source = s
        .store
        .research_workspace(p)
        .await?
        .sources
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(store::missing)?;
    Ok(Json(
        json!({"source":source,"chunks":s.store.chunks(p,&id).await?}),
    ))
}
async fn evidence_detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<EngineeringEvidence>, ApiError> {
    Ok(Json(
        s.store
            .research_workspace(p)
            .await?
            .evidence
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(store::missing)?,
    ))
}
async fn architecture(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<ReferenceArchitecture>, ApiError> {
    Ok(Json(
        s.store
            .research_workspace(p)
            .await?
            .architectures
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(store::missing)?,
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartInput {
    requirement_ids: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportInput {
    requirement_ids: Vec<String>,
    urls: Vec<String>,
}
async fn start(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<StartInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let input = parse_body(body)?;
    if s.research.search.name() == "MANUAL_URLS" {
        return Err(ApiError::bad_request(
            "Configure Brave Search using PCB_SEARCH_API_KEY, or import source URLs",
        ));
    }
    launch(s, p, input.requirement_ids, vec![]).await
}
async fn import(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<ImportInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let input = parse_body(body)?;
    if input.urls.is_empty() || input.urls.len() > s.research.limits.max_sources {
        return Err(ApiError::bad_request(
            "Import between one and the configured maximum source URLs",
        ));
    }
    for u in &input.urls {
        policy::canonicalize(u).map_err(ApiError::bad_request)?;
    }
    launch(s, p, input.requirement_ids, input.urls).await
}
async fn launch(
    s: AppState,
    p: Uuid,
    ids: Vec<String>,
    urls: Vec<String>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if let Some(error) = &s.research.configuration_error {
        return Err(ApiError::bad_request(error));
    }
    if ids.is_empty() || ids.len() > 100 {
        return Err(ApiError::bad_request("Select 1–100 approved requirements"));
    }
    let all = s.store.requirement_workspace(p).await?.requirements;
    let mut requirements = vec![];
    for id in ids {
        let r = all
            .iter()
            .find(|r| r.id == id && r.review_status == ReviewStatus::Approved)
            .ok_or_else(|| {
                ApiError::bad_request("Research requires current approved requirements")
            })?;
        if !requirements
            .iter()
            .any(|x: &EngineeringRequirement| x.id == id)
        {
            requirements.push(r.clone());
        }
    }
    let permit = s.research.jobs.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "RESEARCH_BUSY",
            "Research capacity reached; retry after an active session finishes".into(),
        )
    })?;
    let ai = s.ai.read().await;
    let provider = ai.as_ref().map(|a| {
        (
            a.provider.clone(),
            store::token(a.config.provider),
            a.config.model.clone(),
        )
    });
    drop(ai);
    let id = s
        .store
        .begin_research(
            p,
            &requirements,
            if urls.is_empty() {
                s.research.search.name()
            } else {
                "MANUAL_URLS"
            },
            provider.as_ref().map(|v| v.1.as_str()),
            provider.as_ref().map(|v| v.2.as_str()),
        )
        .await?;
    let sid = id.clone();
    tokio::spawn(async move {
        let _permit = permit;
        let outcome = tokio::time::timeout(
            Duration::from_secs(s.research.limits.overall_seconds),
            run(&s, p, &sid, &requirements, urls, provider),
        )
        .await;
        let (status, error) = match outcome {
            Ok(Ok(partial)) => {
                if partial {
                    (
                        ResearchStatus::Partial,
                        Some(
                            "Some sources or extraction steps were unavailable. Review individual records; source import remains usable without AI.",
                        ),
                    )
                } else {
                    (ResearchStatus::ReviewRequired, None)
                }
            }
            Ok(Err(_)) => (
                ResearchStatus::Failed,
                Some("Research failed; previously saved sources and evidence remain available"),
            ),
            Err(_) => (
                ResearchStatus::Partial,
                Some("Research time budget reached; saved results remain available"),
            ),
        };
        let _ = s.store.research_status(p, &sid, status, error).await;
    });
    Ok((StatusCode::ACCEPTED, Json(json!({"session_id":id}))))
}
type ProviderSnapshot = (Arc<dyn ai_providers::AiProvider>, String, String);
async fn run(
    s: &AppState,
    p: Uuid,
    sid: &str,
    requirements: &[EngineeringRequirement],
    urls: Vec<String>,
    provider: Option<ProviderSnapshot>,
) -> Result<bool, ApiError> {
    let limits = &s.research.limits;
    let mut partial = false;
    let mut results = vec![];
    let mut queries = 0;
    let mut accepted = 0;
    let mut calls = 0;
    s.store
        .research_status(p, sid, ResearchStatus::Planning, None)
        .await?;
    if urls.is_empty() {
        for r in requirements.iter().take(limits.max_queries) {
            let query = plan(r);
            let q = s
                .store
                .save_query(
                    p,
                    sid,
                    r,
                    &query,
                    &preferred_domains(r, &s.research.registry),
                )
                .await?;
            queries += 1;
            s.store
                .research_status(p, sid, ResearchStatus::Searching, None)
                .await?;
            match s.research.search.search(&q, limits.max_sources).await {
                Ok(found) => {
                    s.store.finish_query(p, &q.id, found.len(), None).await?;
                    results.extend(found);
                }
                Err(_) => {
                    partial = true;
                    s.store
                        .finish_query(
                            p,
                            &q.id,
                            0,
                            Some("Search unavailable; retry or import a document URL"),
                        )
                        .await?;
                }
            }
        }
        if requirements.len() > limits.max_queries {
            partial = true;
        }
    } else {
        results = urls
            .into_iter()
            .map(|url| SearchResult {
                title: "Manually imported source".into(),
                url,
            })
            .collect();
    }
    s.store
        .research_status(p, sid, ResearchStatus::Processing, None)
        .await?;
    let mut unique = std::collections::HashSet::new();
    results.retain(|r| policy::canonicalize(&r.url).is_ok_and(|u| unique.insert(u.to_string())));
    if results.len() > limits.max_sources {
        partial = true;
    }
    results.truncate(limits.max_sources);
    let discovered = results.len();
    if discovered == 0 {
        partial = true;
    }
    let requirements_fingerprint = format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(
                &requirements
                    .iter()
                    .map(|r| (&r.id, r.content_revision))
                    .collect::<Vec<_>>()
            )
            .expect("snapshot")
        )
    );
    for found in results {
        let url = policy::canonicalize(&found.url).map_err(ApiError::bad_request)?;
        let (mut id, new) = s
            .store
            .register_source(p, sid, &found, &s.research.registry, requirements)
            .await?;
        if new {
            let document = match s
                .research
                .fetcher
                .fetch(url.as_str(), limits.max_document_bytes)
                .await
            {
                Ok(d) => d,
                Err(error) => {
                    partial = true;
                    s.store
                        .source_failure(p, &id, safe_fetch_error(&error))
                        .await?;
                    continue;
                }
            };
            policy::canonicalize(&document.canonical_url).map_err(ApiError::bad_request)?;
            let parser = s.research.parser.clone();
            let guard = s
                .research
                .parsers
                .clone()
                .acquire_owned()
                .await
                .map_err(|_| ApiError::bad_request("Parser unavailable"))?;
            let input = document.clone();
            let parsed = tokio::time::timeout(
                Duration::from_secs(20),
                tokio::task::spawn_blocking(move || {
                    let _guard = guard;
                    parser.parse(&input)
                }),
            )
            .await;
            let mut parsed = match parsed {
                Ok(Ok(Ok(d))) => d,
                _ => {
                    partial = true;
                    s.store.source_failure(p,&id,"Document text unavailable, unsupported, or parsing budget exceeded; scanned PDFs require manual review").await?;
                    continue;
                }
            };
            parsed.chunks = relevant_chunks(parsed.chunks, requirements, limits.max_chunks);
            let hash = format!("{:x}", Sha256::digest(&document.bytes));
            id = s
                .store
                .save_document(p, &id, &document, &parsed, &hash, &s.research.registry)
                .await?;
        }
        let source = s
            .store
            .research_workspace(p)
            .await?
            .sources
            .into_iter()
            .find(|x| x.id == id)
            .ok_or_else(store::missing)?;
        if source.content_hash.is_none()
            || matches!(
                source.status,
                SourceStatus::Rejected | SourceStatus::Stale | SourceStatus::Unavailable
            )
        {
            partial = true;
            continue;
        }
        accepted += 1;
        let fingerprint = format!(
            "{:x}",
            Sha256::digest(format!(
                "{requirements_fingerprint}:{}:evidence-v1",
                source.content_hash.as_deref().unwrap_or("")
            ))
        );
        if !s.store.extraction_exists(p, &id, &fingerprint).await? {
            if let Some((ai, name, model)) = &provider {
                if calls >= limits.max_extraction_calls {
                    partial = true;
                    continue;
                }
                let chunks = relevant_chunks(
                    s.store.chunks(p, &id).await?,
                    requirements,
                    limits.max_chunks,
                );

                let prompt=json!({"source":source,"requirements":requirements.iter().map(|r|json!({"id":r.id,"title":r.content.title,"description":r.content.description.chars().take(600).collect::<String>(),"target":r.content.target,"unit":r.content.unit,"minimum":r.content.minimum,"maximum":r.content.maximum})).collect::<Vec<_>>(),"chunks":chunks}).to_string();
                if prompt.len() > 64_000 {
                    partial = true;
                    continue;
                }
                calls += 1;
                s.store
                    .research_counts(p, sid, queries, discovered, accepted, calls)
                    .await?;
                let extraction = evidence::EvidenceExtractionService::extract(
                    ai.as_ref(),
                    &prompt,
                    &requirements
                        .iter()
                        .map(|r| r.id.clone())
                        .collect::<Vec<_>>(),
                    &chunks,
                )
                .await;
                if let Ok(e) = extraction {
                    s.store
                        .save_extraction(
                            p,
                            &source,
                            requirements,
                            ExtractionContext {
                                fingerprint: &fingerprint,
                                provider: name,
                                model,
                            },
                            &e,
                        )
                        .await?;
                } else {
                    partial = true;
                    let error = extraction.expect_err("failed extraction");
                    s.store
                        .save_extraction_failure(
                            p,
                            &id,
                            ExtractionContext {
                                fingerprint: &fingerprint,
                                provider: name,
                                model,
                            },
                            &error.2,
                        )
                        .await?;
                }
            } else {
                partial = true;
            }
        }
        s.store
            .research_counts(p, sid, queries, discovered, accepted, calls)
            .await?;
    }
    s.store
        .research_counts(p, sid, queries, discovered, accepted, calls)
        .await?;
    Ok(partial)
}
pub fn plan(r: &EngineeringRequirement) -> String {
    let text = format!("{} {}", r.content.title, r.content.description);
    let lower = text.to_lowercase();
    let concepts = if lower.contains("gnss") || lower.contains("gps") {
        "GNSS GPS time to first fix TTFF cold warm hot start antenna RF hardware design guide reference design"
    } else if lower.contains("cellular") || lower.contains("lte") {
        "LTE cellular modem power supply peak current antenna reference design hardware guide"
    } else if lower.contains("bluetooth") || lower.contains("ble") {
        "Bluetooth Low Energy BLE SoC antenna matching reference design"
    } else if lower.contains("power") || lower.contains("battery") {
        "battery power supply regulator current consumption reference design datasheet"
    } else {
        "reference design hardware design guide datasheet"
    };
    format!(
        "{} {concepts}",
        r.content.title.chars().take(120).collect::<String>()
    )
}
fn relevant_chunks(
    mut chunks: Vec<DocumentChunk>,
    requirements: &[EngineeringRequirement],
    limit: usize,
) -> Vec<DocumentChunk> {
    let words = requirements
        .iter()
        .flat_map(|r| {
            plan(r)
                .split_whitespace()
                .filter(|w| w.len() > 3)
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    chunks.sort_by_cached_key(|c| {
        std::cmp::Reverse(
            words
                .iter()
                .filter(|w| c.text.to_lowercase().contains(w.as_str()))
                .count(),
        )
    });
    chunks.truncate(limit);
    chunks
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewInput {
    expected_revision: i64,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    claim: Option<String>,
}
async fn review_source(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let i = parse_body(body)?;
    s.store
        .research_review(
            p,
            "source",
            &id,
            i.expected_revision,
            i.status
                .as_deref()
                .ok_or_else(|| ApiError::bad_request("Source status is required"))?,
            None,
        )
        .await?;
    Ok(Json(json!({"saved":true})))
}
async fn edit_evidence(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let i = parse_body(body)?;
    s.store
        .research_review(
            p,
            "evidence",
            &id,
            i.expected_revision,
            i.status.as_deref().unwrap_or("PENDING_REVIEW"),
            i.claim.as_deref(),
        )
        .await?;
    Ok(Json(json!({"saved":true})))
}
macro_rules! review_endpoint{($name:ident,$kind:literal,$status:literal)=>{async fn $name(State(s):State<AppState>,Path((p,id)):Path<(Uuid,String)>,body:Result<Json<ReviewInput>,JsonRejection>)->Result<Json<Value>,ApiError>{let i=parse_body(body)?;if i.claim.is_some()||i.status.is_some(){return Err(ApiError::bad_request("Only expected_revision is accepted for this review action"));}s.store.research_review(p,$kind,&id,i.expected_revision,$status,None).await?;Ok(Json(json!({"saved":true})))}}}
review_endpoint!(approve_evidence, "evidence", "APPROVED");
review_endpoint!(reject_evidence, "evidence", "REJECTED");
review_endpoint!(approve_architecture, "architecture", "ENGINEER_APPROVED");
review_endpoint!(reject_architecture, "architecture", "ENGINEER_REJECTED");

fn preferred_domains(r: &EngineeringRequirement, registry: &TrustedSourceRegistry) -> Vec<String> {
    let query = plan(r).to_lowercase();
    let preferred = if query.contains("gnss") {
        vec!["u-blox.com", "quectel.com", "st.com", "ti.com"]
    } else if query.contains("cellular") {
        vec!["quectel.com", "u-blox.com", "nordicsemi.com", "murata.com"]
    } else if query.contains("bluetooth") {
        vec![
            "nordicsemi.com",
            "silabs.com",
            "ti.com",
            "st.com",
            "infineon.com",
        ]
    } else {
        vec![
            "ti.com",
            "analog.com",
            "monolithicpower.com",
            "infineon.com",
            "nxp.com",
        ]
    };
    let all = registry.manufacturer_domains();
    let mut domains = preferred
        .into_iter()
        .filter(|d| all.iter().any(|x| x == d))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for d in all {
        if domains.len() >= 8 {
            break;
        }
        if !domains.contains(&d) {
            domains.push(d);
        }
    }
    domains
}

pub struct ExtractionContext<'a> {
    pub fingerprint: &'a str,
    pub provider: &'a str,
    pub model: &'a str,
}

fn safe_fetch_error(message: &str) -> &str {
    const SAFE: &[&str] = &[
        "Source DNS lookup failed",
        "Source DNS resolves to a forbidden address",
        "Source connection, TLS, or timeout failure",
        "Source exceeds document size limit",
        "Source MIME type is not supported",
        "Source retrieval timed out",
        "Source redirect limit reached",
        "Invalid source redirect",
        "Could not read source document",
    ];
    SAFE.iter()
        .copied()
        .find(|s| *s == message)
        .unwrap_or("Source download unavailable or blocked by retrieval policy")
}
