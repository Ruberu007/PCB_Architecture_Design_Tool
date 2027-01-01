pub mod assistant;
pub mod comparison;
pub mod completeness;
pub mod components;
pub mod config;
pub mod diagrams;
pub mod error;
pub mod functional;
pub mod power;
pub mod release;
mod requirement_store;
pub mod requirements;
pub mod research;
pub mod selection;
pub mod store;
pub mod traceability;
pub mod verification;

use ai_providers::{AiProvider, ApiKey, ProviderConfig, ProviderKind, build_provider};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State, rejection::JsonRejection},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use error::ApiError;
use pcb_domain::{CreateProject, Project};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::ProjectStore;
use tokio::sync::{RwLock, Semaphore};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use uuid::Uuid;

pub const ALLOWED_ORIGINS: [&str; 4] = [
    "http://localhost:5173",
    "http://127.0.0.1:5173",
    "tauri://localhost",
    "http://tauri.localhost",
];

/// Optional desktop-only secure persistence; standalone behavior remains session-only.
pub trait CredentialPersistence: Send + Sync {
    fn save(&self, config: &ProviderConfig, key: &str) -> Result<(), &'static str>;
    fn clear(&self) -> Result<(), &'static str> {
        Err("Credential deletion unavailable")
    }
}

struct ActiveProvider {
    config: ProviderConfig,
    provider: Arc<dyn AiProvider>,
    key: Option<ApiKey>,
}

#[derive(Clone)]
pub struct AppState {
    store: ProjectStore,
    credentials: Option<Arc<dyn CredentialPersistence>>,
    ai: Arc<RwLock<Option<ActiveProvider>>>,
    probe_slots: Arc<Semaphore>,
    analysis_slots: Arc<Semaphore>,
    requirement_analysis_lock: Arc<tokio::sync::Mutex<()>>,
    verification_slots: Arc<Semaphore>,
    diagram_slots: Arc<Semaphore>,
    research: Arc<research::ResearchRuntime>,
}

impl AppState {
    pub fn new(store: ProjectStore) -> Self {
        Self {
            store,
            credentials: None,
            ai: Arc::new(RwLock::new(None)),
            probe_slots: Arc::new(Semaphore::new(1)),
            analysis_slots: Arc::new(Semaphore::new(1)),
            requirement_analysis_lock: Arc::new(tokio::sync::Mutex::new(())),
            verification_slots: Arc::new(Semaphore::new(1)),
            diagram_slots: Arc::new(Semaphore::new(1)),
            research: Arc::new(research::ResearchRuntime::default()),
        }
    }

    pub fn with_credentials(mut self, storage: Arc<dyn CredentialPersistence>) -> Self {
        self.credentials = Some(storage);
        self
    }

    pub fn with_provider(
        store: ProjectStore,
        config: ProviderConfig,
        provider: Arc<dyn AiProvider>,
    ) -> Self {
        let state = Self::new(store);
        *state.ai.try_write().expect("new state is unlocked") = Some(ActiveProvider {
            config,
            provider,
            key: None,
        });
        state
    }

    pub async fn configure(&self, config: ProviderConfig, api_key: String) -> Result<(), ApiError> {
        self.activate(config, ApiKey::new(api_key)?).await
    }

    /// Reuses the stored key, but never sends it to another provider or address.
    async fn configure_with_saved_key(&self, config: ProviderConfig) -> Result<(), ApiError> {
        let saved = self
            .ai
            .read()
            .await
            .as_ref()
            .filter(|v| {
                v.config.provider == config.provider && v.config.base_url == config.base_url
            })
            .and_then(|v| v.key.clone());
        let key = saved.ok_or_else(|| {
            ApiError::bad_request("Enter the API key again for this provider and address")
        })?;
        self.activate(config, key).await
    }

    async fn activate(&self, config: ProviderConfig, key: ApiKey) -> Result<(), ApiError> {
        let provider = build_provider(&config, key.clone())?;
        let mut active = self.ai.write().await;
        if let Some(storage) = &self.credentials {
            key.store_with(|secret| storage.save(&config, secret))
                .map_err(|_| {
                    ApiError(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "CREDENTIAL_STORAGE_FAILED",
                        "Secure credential storage is unavailable; settings were not saved".into(),
                    )
                })?;
        }
        *active = Some(ActiveProvider {
            config,
            provider,
            key: (!key.is_empty()).then_some(key),
        });
        Ok(())
    }
}

pub fn app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(ALLOWED_ORIGINS.map(HeaderValue::from_static))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::HeaderName::from_static("x-pcb-client"),
        ]);
    Router::new()
        .merge(assistant::routes())
        .merge(research::routes())
        .merge(comparison::routes())
        .merge(functional::routes())
        .merge(power::routes())
        .merge(components::routes())
        .merge(selection::routes())
        .merge(verification::routes())
        .merge(completeness::routes())
        .merge(traceability::routes())
        .merge(diagrams::routes())
        .route(
            "/api/health",
            get(|| async { Json(serde_json::json!({"status":"ok", "milestone":12})) }),
        )
        .route("/api/projects", get(list_projects).post(create_project))
        .route("/api/projects/{id}", get(get_project).patch(update_project))
        .route("/api/ai/providers", get(providers))
        .route(
            "/api/ai/config",
            get(get_config).put(set_config).delete(clear_config),
        )
        .route("/api/ai/usage", get(get_usage))
        .route("/api/ai/test", post(test_provider))
        .route(
            "/api/projects/{id}/requirements",
            get(requirements::list).post(requirements::create),
        )
        .route(
            "/api/projects/{id}/requirements/analyze",
            post(requirements::analyze),
        )
        .route(
            "/api/projects/{id}/requirements/baseline",
            get(requirements::baseline),
        )
        .route(
            "/api/projects/{id}/requirements/{rid}",
            axum::routing::patch(requirements::edit).delete(requirements::delete),
        )
        .route(
            "/api/projects/{id}/requirements/{rid}/approve",
            post(requirements::approve),
        )
        .route(
            "/api/projects/{id}/requirements/{rid}/reject",
            post(requirements::reject),
        )
        .route(
            "/api/projects/{id}/requirements/{rid}/review",
            post(requirements::review),
        )
        .route(
            "/api/projects/{id}/requirement-issues/{iid}",
            axum::routing::patch(requirements::issue),
        )
        .route(
            "/api/projects/{id}/requirement-issues/{iid}/accept",
            post(requirements::accept),
        )
        .fallback(|| async {
            ApiError(
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Endpoint not found".into(),
            )
        })
        .method_not_allowed_fallback(|| async {
            ApiError(
                StatusCode::METHOD_NOT_ALLOWED,
                "METHOD_NOT_ALLOWED",
                "Method not allowed".into(),
            )
        })
        .layer(DefaultBodyLimit::max(256 * 1024))
        .layer(middleware::from_fn(local_request_guard))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn local_request_guard(request: axum::extract::Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.parse::<axum::http::uri::Authority>().ok());
    if !host.is_some_and(|h| matches!(h.host(), "localhost" | "127.0.0.1" | "[::1]")) {
        return ApiError(
            StatusCode::FORBIDDEN,
            "LOCAL_ONLY",
            "A loopback Host header is required".into(),
        )
        .into_response();
    }
    if let Some(origin) = request.headers().get(header::ORIGIN)
        && !origin
            .to_str()
            .ok()
            .is_some_and(|s| ALLOWED_ORIGINS.contains(&s))
    {
        return ApiError(
            StatusCode::FORBIDDEN,
            "ORIGIN_REJECTED",
            "Origin is not allowed".into(),
        )
        .into_response();
    }
    if request.uri().path() != "/api/health"
        && request
            .headers()
            .get("x-pcb-client")
            .and_then(|v| v.to_str().ok())
            != Some("desktop-v1")
    {
        return ApiError(
            StatusCode::FORBIDDEN,
            "CLIENT_HEADER_REQUIRED",
            "X-PCB-Client: desktop-v1 is required".into(),
        )
        .into_response();
    }
    next.run(request).await
}

fn parse_body<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    // Do not echo Serde errors: they can contain submitted credentials.
    body.map(|Json(v)| v).map_err(|error| {
        ApiError(
            error.status(),
            "INVALID_JSON",
            "Invalid JSON body or unsupported fields".into(),
        )
    })
}

async fn create_project(
    State(state): State<AppState>,
    body: Result<Json<CreateProject>, JsonRejection>,
) -> Result<(StatusCode, Json<Project>), ApiError> {
    let project =
        Project::new(parse_body(body)?).map_err(|e| ApiError::bad_request(e.to_string()))?;
    state.store.insert(&project).await?;
    Ok((StatusCode::CREATED, Json(project)))
}

async fn list_projects(State(state): State<AppState>) -> Result<Json<Vec<Project>>, ApiError> {
    Ok(Json(state.store.list().await?))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Project>, ApiError> {
    let id = Uuid::parse_str(&id).map_err(|_| ApiError::bad_request("Invalid project ID"))?;
    state.store.get(id).await?.map(Json).ok_or(ApiError(
        StatusCode::NOT_FOUND,
        "PROJECT_NOT_FOUND",
        "Project not found".into(),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdateProject {
    name: String,
    description: String,
    /// Left out by identity-only edits. Saving text never changes reviewed requirements.
    #[serde(default)]
    natural_language_requirements: Option<String>,
    expected_revision: i64,
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Result<Json<UpdateProject>, JsonRejection>,
) -> Result<Json<Project>, ApiError> {
    let id = Uuid::parse_str(&id).map_err(|_| ApiError::bad_request("Invalid project ID"))?;
    let input = parse_body(body)?;
    let current = state.store.get(id).await?.ok_or(ApiError(
        StatusCode::NOT_FOUND,
        "PROJECT_NOT_FOUND",
        "Project not found".into(),
    ))?;
    let validated = Project::new(CreateProject {
        name: input.name,
        description: input.description,
        natural_language_requirements: input
            .natural_language_requirements
            .unwrap_or(current.natural_language_requirements),
    })
    .map_err(|e| ApiError::bad_request(e.to_string()))?;
    if !state
        .store
        .update_identity(
            id,
            &validated.name,
            &validated.description,
            &validated.natural_language_requirements,
            input.expected_revision,
        )
        .await?
    {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "PROJECT_REVISION_CONFLICT",
            "Project changed. Reload it before saving.".into(),
        ));
    }
    Ok(Json(state.store.get(id).await?.ok_or(ApiError(
        StatusCode::NOT_FOUND,
        "PROJECT_NOT_FOUND",
        "Project not found".into(),
    ))?))
}

#[derive(Serialize)]
struct ProviderInfo {
    provider: ProviderKind,
    available: bool,
}

async fn providers() -> Json<Vec<ProviderInfo>> {
    Json(
        [
            ProviderKind::OpenAi,
            ProviderKind::Anthropic,
            ProviderKind::GoogleGemini,
            ProviderKind::OpenRouter,
            ProviderKind::Ollama,
            ProviderKind::OpenAiCompatible,
            ProviderKind::Custom,
        ]
        .into_iter()
        .map(|provider| ProviderInfo {
            provider,
            available: provider.supported(),
        })
        .collect(),
    )
}

#[derive(Serialize)]
struct ConfigView {
    configured: bool,
    config: Option<ProviderConfig>,
    has_api_key: bool,
    persistence: &'static str,
}

async fn get_config(State(state): State<AppState>) -> Json<ConfigView> {
    let ai = state.ai.read().await;
    Json(ConfigView {
        configured: ai.is_some(),
        config: ai.as_ref().map(|v| v.config.clone()),
        has_api_key: ai.as_ref().is_some_and(|v| v.key.is_some()),
        persistence: if state.credentials.is_some() {
            "OS credential store; restored on desktop restart"
        } else {
            "session; restart restores PCB_CONFIG and PCB_AI_API_KEY"
        },
    })
}

// Write-only credential. Intentionally no Debug/Serialize implementation.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigUpdate {
    config: ProviderConfig,
    api_key: String,
    #[serde(default)]
    keep_api_key: bool,
}

async fn set_config(
    State(state): State<AppState>,
    body: Result<Json<ConfigUpdate>, JsonRejection>,
) -> Result<Json<ConfigView>, ApiError> {
    let input = parse_body(body)?;
    // A blank key clears the stored one unless the user asked to keep it.
    if input.keep_api_key && input.api_key.is_empty() {
        state.configure_with_saved_key(input.config).await?;
    } else {
        state.configure(input.config, input.api_key).await?;
    }
    Ok(get_config(State(state)).await)
}

async fn clear_config(State(state): State<AppState>) -> Result<Json<ConfigView>, ApiError> {
    let mut active = state.ai.write().await;
    if let Some(storage) = &state.credentials {
        storage.clear().map_err(|_| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "CREDENTIAL_STORAGE_FAILED",
                "Could not remove saved credentials; unlock your OS credential store".into(),
            )
        })?;
    }
    *active = None;
    drop(active);
    Ok(get_config(State(state)).await)
}

async fn get_usage(State(state): State<AppState>) -> Json<Option<ai_providers::UsageTelemetry>> {
    Json(
        state
            .ai
            .read()
            .await
            .as_ref()
            .and_then(|ai| ai.provider.telemetry()),
    )
}

async fn test_provider(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Result<Json<ai_providers::ProbeResult>, ApiError> {
    let _permit = state.probe_slots.try_acquire().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "TEST_IN_PROGRESS",
            "A connection test is already running".into(),
        )
    })?;
    let provider = state
        .ai
        .read()
        .await
        .as_ref()
        .map(|v| v.provider.clone())
        .ok_or(ApiError(
            StatusCode::CONFLICT,
            "PROVIDER_NOT_CONFIGURED",
            "Configure an AI provider first".into(),
        ))?;
    // No config lock is held across network I/O. Test is for this configuration snapshot.
    #[derive(Default, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ProbeRequest {
        #[serde(default)]
        kind: ai_providers::ProbeKind,
    }
    let input: ProbeRequest = if body.is_empty() {
        ProbeRequest::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|_| ApiError::bad_request("Invalid connection test options"))?
    };
    Ok(Json(provider.diagnose(input.kind).await?))
}
