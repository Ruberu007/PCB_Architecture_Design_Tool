#[path = "support/temp_database.rs"]
#[allow(dead_code)]
mod temp_database;
use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
use async_trait::async_trait;
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use pcb_domain::{VerificationState, requirements::*};
use pcb_server::{AppState, app, requirements::RequirementExtractionService, store::ProjectStore};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;
const INPUT: &str = include_str!("fixtures/input.txt");
const OUTPUT: &str = include_str!("fixtures/extraction-v1.json");
struct MockProvider {
    output: String,
    error: bool,
}
#[async_trait]
impl AiProvider for MockProvider {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        panic!("Extraction must use structured output")
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest {
            connected: true,
            message: "mock",
        })
    }
    async fn structured(
        &self,
        request: StructuredRequest<'_>,
    ) -> Result<AiResponse, ProviderError> {
        assert!(
            request
                .system_prompt
                .contains("Do not recommend components")
        );
        assert_eq!(request.schema["additionalProperties"], false);
        assert!(!request.prompt.is_empty());
        if self.error {
            return Err(ProviderError::Authentication);
        }
        Ok(AiResponse {
            text: self.output.clone(),
            verification_state: VerificationState::Unverified,
        })
    }
}
fn provider(output: &str) -> Arc<MockProvider> {
    Arc::new(MockProvider {
        output: output.into(),
        error: false,
    })
}
async fn application() -> Router {
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let config = ProviderConfig {
        provider: ProviderKind::OpenAiCompatible,
        model: "mock-model".into(),
        base_url: "http://127.0.0.1:1/v1".into(),
        structured_output: Default::default(),
        api_mode: Default::default(),
        request_timeout_seconds: 180,
        test_max_output_tokens: 4096,
    };
    app(AppState::with_provider(store, config, provider(OUTPUT)))
}
async fn request(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header("host", "127.0.0.1")
                .header("x-pcb-client", "desktop-v1")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 2_000_000).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn project(app: &Router) -> String {
    let (status, p) = request(
        app,
        "POST",
        "/api/projects",
        json!({"name":"Wearable","description":"test","natural_language_requirements":INPUT}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    p["id"].as_str().unwrap().into()
}
fn manual() -> Value {
    json!({"content":{"category":"MECHANICAL","title":"PCB width","description":"PCB width scalar constraint","requirement_type":"NUMERIC","target":null,"unit":"mm","tolerance":null,"minimum":null,"maximum":30,"priority":"MANDATORY"}})
}
#[tokio::test]
async fn structured_service_handles_valid_gaps_ambiguity_and_inference() {
    let x = RequirementExtractionService::extract(provider(OUTPUT).as_ref(), INPUT)
        .await
        .unwrap();
    assert_eq!(x.requirements.len(), 9);
    assert_eq!(x.missing_information.len(), 2);
    assert_eq!(x.ambiguities.len(), 1);
    assert_eq!(x.assumptions.len(), 1);
    assert_eq!(x.requirements[8].origin, RequirementOrigin::AiInferred);
    assert_eq!(x.requirements[8].content.priority, Priority::Unresolved);
}
#[tokio::test]
async fn malformed_empty_and_forged_output_is_controlled() {
    for output in ["", "not JSON", "{}", "[]", "```json\n{}\n```"] {
        let error = RequirementExtractionService::extract(provider(output).as_ref(), INPUT)
            .await
            .err()
            .unwrap();
        assert_eq!(error.1, "INVALID_EXTRACTION");
    }
    for mutation in [0, 1, 2, 3, 4] {
        let mut value: Value = serde_json::from_str(OUTPUT).unwrap();
        match mutation {
            0 => {
                value["requirements"] = json!([]);
            }
            1 => {
                value["requirements"][0]["id"] = json!("AI-ID");
            }
            2 => {
                value["requirements"][0]["source_text"] = json!("fabricated");
            }
            3 => {
                value["requirements"][0]["origin"] = json!("ENGINEER_ADDED");
            }
            _ => {
                value["requirements"][0]["content"]
                    .as_object_mut()
                    .unwrap()
                    .remove("target");
            }
        }
        let error =
            RequirementExtractionService::extract(provider(&value.to_string()).as_ref(), INPUT)
                .await
                .err()
                .unwrap();
        assert_eq!(error.1, "INVALID_EXTRACTION");
    }
    let error = RequirementExtractionService::extract(
        &MockProvider {
            output: String::new(),
            error: true,
        },
        INPUT,
    )
    .await
    .err()
    .unwrap();
    assert_eq!(error.1, "PROVIDER_AUTHENTICATION");
}
#[tokio::test]
async fn extraction_drafts_review_edit_and_baseline_are_persisted_and_unverified() {
    let app = application().await;
    let pid = project(&app).await;
    let root = format!("/api/projects/{pid}/requirements");
    let (status, result) = request(
        &app,
        "POST",
        &format!("{root}/analyze"),
        json!({"text":INPUT}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(result["requirements"][0]["id"], "REQ-001");
    assert_eq!(result["requirements"][0]["review_status"], "PENDING_REVIEW");
    assert_eq!(
        result["requirements"][0]["verification_status"],
        "UNVERIFIED"
    );
    assert_eq!(result["analyses"][0]["source_text"], INPUT);
    assert_eq!(
        request(&app, "GET", &format!("{root}/baseline"), Value::Null)
            .await
            .1,
        json!([])
    );
    let r = &result["requirements"][0];
    let mut c = r["content"].clone();
    c["description"] = json!("Edited by engineer");
    let (_, edited) = request(
        &app,
        "PATCH",
        &format!("{root}/REQ-001"),
        json!({"content":c,"expected_revision":1}),
    )
    .await;
    assert_eq!(
        edited["requirements"][0]["review_status"],
        "MODIFIED_BY_ENGINEER"
    );
    assert_eq!(edited["requirements"][0]["origin"], "USER_STATED");
    assert_eq!(edited["requirements"][0]["source_text"], r["source_text"]);
    assert_eq!(edited["requirements"][0]["analysis_id"], r["analysis_id"]);
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-001/approve"),
            json!({"expected_revision":1})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let (status, approved) = request(
        &app,
        "POST",
        &format!("{root}/REQ-001/approve"),
        json!({"expected_revision":2}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(approved["requirements"][0]["review_status"], "APPROVED");
    assert_eq!(
        approved["requirements"][0]["verification_status"],
        "UNVERIFIED"
    );
    assert_eq!(
        request(&app, "GET", &format!("{root}/baseline"), Value::Null)
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-009/approve"),
            json!({"expected_revision":1})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-002/reject"),
            json!({"expected_revision":1})
        )
        .await
        .1["requirements"][1]["review_status"],
        "REJECTED"
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-003/review"),
            json!({"expected_revision":1,"status":"NEEDS_CLARIFICATION"})
        )
        .await
        .1["requirements"][2]["review_status"],
        "NEEDS_CLARIFICATION"
    );
    let (_, again) = request(
        &app,
        "POST",
        &format!("{root}/analyze"),
        json!({"text":INPUT}),
    )
    .await;
    assert_eq!(again["requirements"][0]["review_status"], "APPROVED");
    assert_eq!(again["requirements"].as_array().unwrap().len(), 9);
    assert_eq!(again["requirements"][1]["review_status"], "REJECTED");
}
#[tokio::test]
async fn manual_ids_soft_delete_and_project_isolation() {
    let app = application().await;
    let a = project(&app).await;
    let b = project(&app).await;
    let root = format!("/api/projects/{a}/requirements");
    let other = format!("/api/projects/{b}/requirements");
    for expected in ["REQ-001", "REQ-002"] {
        let (status, data) = request(&app, "POST", &root, manual()).await;
        assert_eq!(status, StatusCode::CREATED);
        let r = data["requirements"].as_array().unwrap().last().unwrap();
        assert_eq!(r["id"], expected);
        assert_eq!(r["origin"], "ENGINEER_ADDED");
    }
    assert_eq!(
        request(&app, "GET", &other, Value::Null).await.1["requirements"],
        json!([])
    );
    for (method, suffix, body) in [
        (
            "PATCH",
            "REQ-001",
            json!({"content":manual()["content"],"expected_revision":1}),
        ),
        ("POST", "REQ-001/approve", json!({"expected_revision":1})),
        ("POST", "REQ-001/reject", json!({"expected_revision":1})),
        ("DELETE", "REQ-001", json!({"expected_revision":1})),
    ] {
        assert_eq!(
            request(&app, method, &format!("{other}/{suffix}"), body)
                .await
                .0,
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(
        request(
            &app,
            "DELETE",
            &format!("{root}/REQ-001"),
            json!({"expected_revision":1})
        )
        .await
        .0,
        StatusCode::OK
    );
    let (_, data) = request(&app, "POST", &root, manual()).await;
    assert_eq!(data["requirements"][0]["id"], "REQ-002");
    assert_eq!(data["requirements"][1]["id"], "REQ-003");
    assert_eq!(
        request(
            &app,
            "GET",
            "/api/projects/invalid/requirements",
            Value::Null
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "GET",
            &format!("/api/projects/{}/requirements", uuid::Uuid::new_v4()),
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let mut forged = manual();
    forged["origin"] = json!("USER_STATED");
    assert_eq!(
        request(&app, "POST", &root, forged).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
#[tokio::test]
async fn detects_conflicts_and_blocks_approval_until_engineer_resolves() {
    let app = application().await;
    let pid = project(&app).await;
    let root = format!("/api/projects/{pid}/requirements");
    request(&app, "POST", &root, manual()).await;
    let mut minimum = manual();
    minimum["content"]["minimum"] = json!(40);
    minimum["content"]["maximum"] = Value::Null;
    let (_, data) = request(&app, "POST", &root, minimum).await;
    assert_eq!(data["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(data["conflicts"][0]["method"], "RULE_DETECTED");
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-001/approve"),
            json!({"expected_revision":1})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    request(
        &app,
        "POST",
        &format!("{root}/REQ-002/reject"),
        json!({"expected_revision":1}),
    )
    .await;
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/REQ-001/approve"),
            json!({"expected_revision":1})
        )
        .await
        .0,
        StatusCode::OK
    );
}
#[tokio::test]
async fn issues_answers_and_assumption_acceptance_preserve_provenance() {
    let app = application().await;
    let pid = project(&app).await;
    let root = format!("/api/projects/{pid}");
    let (_, data) = request(
        &app,
        "POST",
        &format!("{root}/requirements/analyze"),
        json!({"text":INPUT}),
    )
    .await;
    let issue = data["missing_information"][0]["id"].as_str().unwrap();
    let (_, data) = request(
        &app,
        "PATCH",
        &format!("{root}/requirement-issues/{issue}"),
        json!({"status":"ANSWERED","answer":"−20 to +60 °C"}),
    )
    .await;
    assert_eq!(data["missing_information"][0]["status"], "ANSWERED");
    let iid = data["assumptions"][0]["id"].as_str().unwrap();
    let (_, data) = request(
        &app,
        "POST",
        &format!("{root}/requirement-issues/{iid}/accept"),
        manual(),
    )
    .await;
    assert_eq!(data["assumptions"][0]["status"], "ACCEPTED");
    let r = data["requirements"].as_array().unwrap().last().unwrap();
    assert_eq!(r["origin"], "AI_INFERRED");
    assert_eq!(r["review_status"], "PENDING_REVIEW");
    assert_eq!(r["verification_status"], "UNVERIFIED");
    assert!(r["analysis_id"].is_string());
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/requirement-issues/{iid}/accept"),
            manual()
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
}
#[tokio::test]
async fn missing_configuration_and_invalid_analysis_do_not_save() {
    let app = app(AppState::new(
        ProjectStore::connect("sqlite::memory:").await.unwrap(),
    ));
    let pid = project(&app).await;
    let root = format!("/api/projects/{pid}/requirements");
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/analyze"),
            json!({"text":INPUT})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("{root}/analyze"),
            json!({"text":" "})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(&app, "GET", &root, Value::Null).await.1["analyses"],
        json!([])
    );
}
#[tokio::test]
async fn requirements_and_counters_survive_database_reopening() {
    let path = std::env::temp_dir().join(format!("pcb-m2-{}.db", uuid::Uuid::new_v4()));
    let url = format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"));
    let pid;
    {
        let store = ProjectStore::connect(&url).await.unwrap();
        let p = pcb_domain::Project::new(pcb_domain::CreateProject {
            name: "Persist".into(),
            description: String::new(),
            natural_language_requirements: INPUT.into(),
        })
        .unwrap();
        pid = p.id;
        store.insert(&p).await.unwrap();
        let content: RequirementContent =
            serde_json::from_value(manual()["content"].clone()).unwrap();
        let id = store.create_requirement(pid, content).await.unwrap();
        store
            .review_requirement(pid, &id, 1, ReviewStatus::Approved)
            .await
            .unwrap();
        store
            .persist_analysis(
                pid,
                INPUT,
                "mock",
                "model",
                serde_json::from_str(OUTPUT).unwrap(),
            )
            .await
            .unwrap();
    }
    {
        let store = ProjectStore::connect(&url).await.unwrap();
        let workspace = store.requirement_workspace(pid).await.unwrap();
        assert_eq!(workspace.requirements.len(), 10);
        assert_eq!(
            workspace.requirements[0].review_status,
            ReviewStatus::Approved
        );
        assert_eq!(workspace.missing_information.len(), 2);
        let content: RequirementContent =
            serde_json::from_value(manual()["content"].clone()).unwrap();
        assert_eq!(
            store.create_requirement(pid, content).await.unwrap(),
            "REQ-011"
        );
    }
    temp_database::remove(path).await;
}

#[tokio::test]
async fn invalid_extraction_rolls_back_every_record_and_does_not_consume_ids() {
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let project = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Atomic".into(),
        description: String::new(),
        natural_language_requirements: INPUT.into(),
    })
    .unwrap();
    store.insert(&project).await.unwrap();
    let mut extraction: RequirementExtractionResult = serde_json::from_str(OUTPUT).unwrap();
    extraction.requirements[1].content.title = String::new();
    assert!(
        store
            .persist_analysis(project.id, INPUT, "mock", "model", extraction)
            .await
            .is_err()
    );
    let workspace = store.requirement_workspace(project.id).await.unwrap();
    assert!(workspace.requirements.is_empty());
    assert!(workspace.analyses.is_empty());
    assert!(workspace.missing_information.is_empty());
    assert_eq!(
        store
            .create_requirement(
                project.id,
                serde_json::from_value(manual()["content"].clone()).unwrap()
            )
            .await
            .unwrap(),
        "REQ-001"
    );
}

#[tokio::test]
async fn dependencies_and_ai_conflict_suggestions_are_scoped_to_original_content() {
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let project = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Relationships".into(),
        description: String::new(),
        natural_language_requirements: INPUT.into(),
    })
    .unwrap();
    store.insert(&project).await.unwrap();
    let mut extraction: RequirementExtractionResult = serde_json::from_str(OUTPUT).unwrap();
    extraction.requirements[0].dependencies = vec![1];
    extraction.conflicts = vec![DraftConflict {
        requirement_indices: vec![0, 1],
        reason: "AI suggestion requiring review".into(),
    }];
    store
        .persist_analysis(project.id, INPUT, "mock", "model", extraction)
        .await
        .unwrap();
    let workspace = store.requirement_workspace(project.id).await.unwrap();
    assert_eq!(workspace.requirements[0].dependencies, vec!["REQ-002"]);
    assert_eq!(workspace.conflicts[0].method, ConflictMethod::AiSuggested);
    store
        .review_requirement(project.id, "REQ-001", 1, ReviewStatus::Approved)
        .await
        .unwrap();
    assert_eq!(
        store
            .requirement_workspace(project.id)
            .await
            .unwrap()
            .conflicts
            .len(),
        1
    );
    let mut content = workspace.requirements[0].content.clone();
    content.description = "Engineer changed the constraint".into();
    store
        .edit_requirement(project.id, "REQ-001", 2, content)
        .await
        .unwrap();
    assert!(
        store
            .requirement_workspace(project.id)
            .await
            .unwrap()
            .conflicts
            .is_empty()
    );
}

#[tokio::test]
async fn simultaneous_manual_creations_reserve_unique_monotonic_ids() {
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let project = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Concurrent".into(),
        description: String::new(),
        natural_language_requirements: INPUT.into(),
    })
    .unwrap();
    store.insert(&project).await.unwrap();
    let content: RequirementContent = serde_json::from_value(manual()["content"].clone()).unwrap();
    let (a, b) = tokio::join!(
        store.create_requirement(project.id, content.clone()),
        store.create_requirement(project.id, content)
    );
    let mut ids = vec![a.unwrap(), b.unwrap()];
    ids.sort();
    assert_eq!(ids, vec!["REQ-001", "REQ-002"]);
}

struct FailingProvider(u8);
#[async_trait]
impl AiProvider for FailingProvider {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        unreachable!()
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        unreachable!()
    }
    async fn structured(&self, _: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        Err(match self.0 {
            0 => ProviderError::Timeout,
            1 => ProviderError::RateLimited,
            2 => ProviderError::Connection,
            3 => ProviderError::StructuredUnsupported,
            _ => ProviderError::InvalidResponse,
        })
    }
}
#[tokio::test]
async fn provider_failure_classes_are_controlled_without_raw_output() {
    for (kind, code, status) in [
        (0, "PROVIDER_TIMEOUT", 504),
        (1, "PROVIDER_RATE_LIMITED", 503),
        (2, "PROVIDER_CONNECTION", 502),
        (3, "STRUCTURED_OUTPUT_UNSUPPORTED", 422),
        (4, "INVALID_EXTRACTION", 502),
    ] {
        let error = RequirementExtractionService::extract(&FailingProvider(kind), INPUT)
            .await
            .err()
            .unwrap();
        assert_eq!(error.1, code);
        assert_eq!(error.0.as_u16(), status);
    }
}

#[tokio::test]
async fn invented_numeric_inference_is_rejected_without_persistence() {
    let mut output: Value = serde_json::from_str(OUTPUT).unwrap();
    output["requirements"][8]["content"] = json!({"category":"BATTERY","title":"Battery capacity","description":"Invented 500 mAh","requirement_type":"NUMERIC","target":{"kind":"NUMBER","value":500},"unit":"mAh","minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"});
    output["requirements"][8]["source_text"] = json!("");
    assert!(
        RequirementExtractionService::extract(provider(&output.to_string()).as_ref(), INPUT)
            .await
            .is_err()
    );
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let p = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Numeric probe".into(),
        description: "test".into(),
        natural_language_requirements: INPUT.into(),
    })
    .unwrap();
    store.insert(&p).await.unwrap();
    let result: RequirementExtractionResult = serde_json::from_value(output).unwrap();
    assert!(
        store
            .persist_analysis(p.id, INPUT, "MOCK", "test", result)
            .await
            .is_err()
    );
    assert!(
        store
            .requirement_workspace(p.id)
            .await
            .unwrap()
            .requirements
            .is_empty()
    );
}

#[tokio::test]
async fn identical_pending_analysis_is_idempotent_but_reviewed_history_is_retained() {
    let app = application().await;
    let p = project(&app).await;
    let root = format!("/api/projects/{p}/requirements");
    let path = format!("{root}/analyze");
    let (s, first) = request(&app, "POST", &path, json!({"text":INPUT})).await;
    assert_eq!(s, StatusCode::OK, "{first}");
    let (s, second) = request(&app, "POST", &path, json!({"text":INPUT})).await;
    assert_eq!(s, StatusCode::OK, "{second}");
    assert_eq!(first["requirements"], second["requirements"]);
    assert_eq!(first["issues"], second["issues"]);
    assert_eq!(first["analyses"], second["analyses"]);
}

#[tokio::test]
async fn pending_analysis_from_before_dedup_migration_is_reused_even_if_model_output_varies() {
    let path = std::env::temp_dir().join(format!("pcb-qa2-analysis-{}.db", uuid::Uuid::new_v4()));
    let url = format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"));
    let store = ProjectStore::connect(&url).await.unwrap();
    let p = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Legacy pending analysis".into(),
        description: "Test".into(),
        natural_language_requirements: INPUT.into(),
    })
    .unwrap();
    store.insert(&p).await.unwrap();
    let result: RequirementExtractionResult = serde_json::from_str(OUTPUT).unwrap();
    let first = store
        .persist_analysis(p.id, INPUT, "MOCK", "test", result.clone())
        .await
        .unwrap();
    let pool = sqlx::SqlitePool::connect(&url).await.unwrap();
    sqlx::query("DELETE FROM requirement_analysis_fingerprints")
        .execute(&pool)
        .await
        .unwrap();
    let mut variant = result;
    variant.summary = "A nondeterministic model returned a different summary".into();
    let second = store
        .persist_analysis(p.id, INPUT, "MOCK", "test", variant)
        .await
        .unwrap();
    assert_ne!(first, second); // Missing policy key requires revalidation, not blind reuse.
    let w = store.requirement_workspace(p.id).await.unwrap();
    assert_eq!(w.requirements.len(), 9);
    assert_eq!(w.analyses.len(), 2);
    pool.close().await;
    drop(store);
    temp_database::remove(path).await;
}

struct CountingExtraction(std::sync::Arc<std::sync::atomic::AtomicUsize>);
#[async_trait]
impl AiProvider for CountingExtraction {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, _: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(AiResponse {
            text: OUTPUT.into(),
            verification_state: VerificationState::Unverified,
        })
    }
}
#[tokio::test]
async fn analysis_cache_prevents_provider_calls_after_review_and_concurrent_retries() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let router = |model: &str| {
        app(AppState::with_provider(
            store.clone(),
            ProviderConfig {
                provider: ProviderKind::OpenAiCompatible,
                model: model.into(),
                base_url: "http://127.0.0.1:1/v1".into(),
                structured_output: Default::default(),
                api_mode: Default::default(),
                request_timeout_seconds: 180,
                test_max_output_tokens: 4096,
            },
            Arc::new(CountingExtraction(calls.clone())),
        ))
    };
    let a = router("first");
    let p = project(&a).await;
    let root = format!("/api/projects/{p}/requirements");
    let path = format!("{root}/analyze");
    let (status, first) = request(&a, "POST", &path, json!({"text":INPUT})).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    request(
        &a,
        "POST",
        &format!("{root}/REQ-001/approve"),
        json!({"expected_revision":1}),
    )
    .await;
    request(
        &a,
        "POST",
        &format!("{root}/REQ-002/reject"),
        json!({"expected_revision":1}),
    )
    .await;
    let mut edited = first["requirements"][2]["content"].clone();
    edited["description"] = json!("Engineer preserved clarification");
    request(
        &a,
        "PATCH",
        &format!("{root}/REQ-003"),
        json!({"expected_revision":1,"content":edited}),
    )
    .await;
    let body = json!({"text":INPUT});
    let (x, y) = tokio::join!(
        request(&a, "POST", &path, body.clone()),
        request(&a, "POST", &path, body)
    );
    assert_eq!(x.0, StatusCode::OK, "{}", x.1);
    assert_eq!(y.0, StatusCode::OK, "{}", y.1);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(x.1["requirements"].as_array().unwrap().len(), 9);
    assert_eq!(x.1["requirements"][0]["review_status"], "APPROVED");
    assert_eq!(x.1["requirements"][1]["review_status"], "REJECTED");
    assert_eq!(
        x.1["requirements"][2]["content"]["description"],
        "Engineer preserved clarification"
    );
    let changed = format!("{INPUT} Additional user context.");
    let (status, out) = request(&a, "POST", &path, json!({"text":changed})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(out["requirements"].as_array().unwrap().len(), 9);
    let b = router("second");
    let (status, out) = request(&b, "POST", &path, json!({"text":INPUT})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert_eq!(out["requirements"].as_array().unwrap().len(), 9);
}

#[tokio::test]
async fn natural_number_formats_are_accepted_without_relaxing_numeric_provenance() {
    for (title, value, units, excerpt) in [
        (
            "Retained measurements",
            1000.,
            "measurements",
            "Retain the most recent 1,000 measurements.",
        ),
        (
            "Communication range",
            10.,
            "m",
            "Support at least 10 metres of communication range indoors.",
        ),
        (
            "Measurement count",
            1.,
            "measurement",
            "Take one measurement every second.",
        ),
        (
            "Sampling interval",
            1.,
            "s",
            "Take one measurement every second.",
        ),
        (
            "Humidity accuracy",
            3.,
            "% RH",
            "Humidity accuracy shall be 3% RH.",
        ),
    ] {
        let text = format!("{INPUT}\n{excerpt}");
        let mut value_json: Value = serde_json::from_str(OUTPUT).unwrap();
        value_json["requirements"][0]["source_text"] = excerpt.into();
        value_json["requirements"][0]["content"] = json!({"category":"SENSOR","title":title,"description":title,"requirement_type":"NUMERIC","target":{"kind":"NUMBER","value":value},"unit":units,"minimum":null,"maximum":null,"tolerance":null,"priority":"UNRESOLVED"});
        let result = RequirementExtractionService::extract(
            provider(&value_json.to_string()).as_ref(),
            &text,
        )
        .await;
        assert!(result.is_ok(), "{title}: {result:?}");
        value_json["requirements"][0]["content"]["target"]["value"] = (value + 0.123).into();
        let error = RequirementExtractionService::extract(
            provider(&value_json.to_string()).as_ref(),
            &text,
        )
        .await
        .unwrap_err();
        assert_eq!(error.1, "INVALID_EXTRACTION");
        assert!(error.2.contains("Requirement 1:"));
        assert!(error.2.contains("exact source excerpt and unit"));
    }
}

#[tokio::test]
async fn rejection_diagnostics_use_safe_schema_paths_and_preserve_atomic_persistence() {
    let mut value: Value = serde_json::from_str(OUTPUT).unwrap();
    value["requirements"][0]["content"]
        .as_object_mut()
        .unwrap()
        .remove("title");
    let error = RequirementExtractionService::extract(provider(&value.to_string()).as_ref(), INPUT)
        .await
        .unwrap_err();
    assert!(error.2.contains("extraction.requirements[0].content.title"));
    assert!(error.2.contains("required field is missing"));
    value["requirements"][0]["content"]["title"] =
        "private-provider-text-not-for-diagnostics".into();
    value["private-provider-key-not-for-diagnostics"] =
        "private-provider-value-not-for-diagnostics".into();
    let error = RequirementExtractionService::extract(provider(&value.to_string()).as_ref(), INPUT)
        .await
        .unwrap_err();
    assert!(error.2.contains("unexpected fields"));
    assert!(!error.2.contains("private-provider"));
    let store = ProjectStore::connect("sqlite::memory:").await.unwrap();
    let config = ProviderConfig {
        provider: ProviderKind::OpenAiCompatible,
        model: "mock".into(),
        base_url: "http://127.0.0.1:1/v1".into(),
        structured_output: Default::default(),
        api_mode: Default::default(),
        request_timeout_seconds: 180,
        test_max_output_tokens: 4096,
    };
    let app = app(AppState::with_provider(
        store,
        config,
        provider(&value.to_string()),
    ));
    let id = project(&app).await;
    let path = format!("/api/projects/{id}/requirements");
    let before = request(&app, "GET", &path, Value::Null).await.1;
    let (status, failure) = request(
        &app,
        "POST",
        &format!("{path}/analyze"),
        json!({"text":INPUT}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(
        failure["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Nothing was saved")
    );
    assert_eq!(request(&app, "GET", &path, Value::Null).await.1, before);
}

#[tokio::test]
async fn responses_adapter_and_extraction_service_accept_full_schema_and_classify_failures() {
    use ai_providers::{ApiKey, ApiMode, StructuredOutputMode, build_provider};
    use axum::{extract::State, routing::post};
    use std::sync::Mutex;
    let mut output: Value = serde_json::from_str(OUTPUT).unwrap();
    let excerpt = "Retain the most recent 1,000 measurements.";
    output["requirements"][0]["source_text"] = excerpt.into();
    output["requirements"][0]["content"] = json!({"category":"STORAGE","title":"Retained measurements","description":"Retained measurements","requirement_type":"QUANTITY","target":{"kind":"NUMBER","value":1000},"unit":"measurements","minimum":null,"maximum":null,"tolerance":null,"priority":"UNRESOLVED"});
    let envelope = |text: String| json!({"status":"completed","output":[{"type":"message","content":[{"type":"output_text","text":text}]}]});
    let response = Arc::new(Mutex::new(envelope(output.to_string())));
    let router = Router::new()
        .route(
            "/v1/responses",
            post(
                |State(response): State<Arc<Mutex<Value>>>,
                 headers: axum::http::HeaderMap,
                 Json(body): Json<Value>| async move {
                    assert_eq!(headers["authorization"], "Bearer fixture-key");
                    assert_eq!(body["text"]["format"]["strict"], true);
                    assert_eq!(
                        body["text"]["format"]["schema"],
                        serde_json::from_str::<Value>(pcb_server::requirements::EXTRACTION_SCHEMA)
                            .unwrap()
                    );
                    Json(response.lock().unwrap().clone())
                },
            ),
        )
        .with_state(response.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let config = ProviderConfig {
        provider: ProviderKind::OpenAiCompatible,
        base_url: format!("http://{address}/v1"),
        model: "fixture-model".into(),
        structured_output: StructuredOutputMode::JsonSchema,
        api_mode: ApiMode::Responses,
        request_timeout_seconds: 180,
        test_max_output_tokens: 4096,
    };
    let provider = build_provider(&config, ApiKey::new("fixture-key".into()).unwrap()).unwrap();
    let text = format!("{INPUT}\n{excerpt}");
    assert_eq!(
        RequirementExtractionService::extract(provider.as_ref(), &text)
            .await
            .unwrap()
            .requirements
            .len(),
        9
    );
    for (body, expected) in [
        (
            envelope("private malformed result".into()),
            "not valid JSON",
        ),
        (
            json!({"status":"incomplete","output":[]}),
            "response was incomplete",
        ),
        (
            json!({"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"private refusal"}]}]}),
            "declined",
        ),
    ] {
        *response.lock().unwrap() = body;
        let error = RequirementExtractionService::extract(provider.as_ref(), &text)
            .await
            .unwrap_err();
        assert_eq!(error.1, "INVALID_EXTRACTION");
        assert!(error.2.contains(expected), "{}", error.2);
        assert!(error.2.contains("Nothing was saved"));
        assert!(!error.2.contains("private"));
        assert!(!error.2.contains("fixture-key"));
    }
    task.abort();
}

#[tokio::test]
async fn wristband_days_and_typed_contract_are_supported_without_accepting_mismatched_targets() {
    let excerpt = "Target 5–7 days of normal operation, subject to power-budget verification.";
    let text = format!("{INPUT}\n{excerpt}");
    let mut output: Value = serde_json::from_str(OUTPUT).unwrap();
    output["requirements"][0]["source_text"] = excerpt.into();
    output["requirements"][0]["content"] = json!({"category":"BATTERY","title":"Normal operation runtime","description":"Normal operation runtime target","requirement_type":"RANGE","target":{"kind":"RANGE","value":{"minimum":5,"maximum":7}},"unit":"days","minimum":null,"maximum":null,"tolerance":null,"priority":"UNRESOLVED"});
    assert!(
        RequirementExtractionService::extract(provider(&output.to_string()).as_ref(), &text)
            .await
            .is_ok()
    );
    for kind in [
        "NUMERIC",
        "DURATION",
        "QUANTITY",
        "BOOLEAN",
        "TEXT",
        "INTERFACE",
        "DIMENSION",
        "ENUM",
    ] {
        output["requirements"][0]["content"]["requirement_type"] = kind.into();
        let error =
            RequirementExtractionService::extract(provider(&output.to_string()).as_ref(), &text)
                .await
                .unwrap_err();
        assert_eq!(error.1, "INVALID_EXTRACTION");
        assert!(
            error
                .2
                .contains("extraction.requirements[0].content.target"),
            "{}",
            error.2
        );
    }
    output["requirements"][0]["content"]["requirement_type"] = "RANGE".into();
    output["requirements"][0]["content"]["maximum"] = 7.into();
    let error =
        RequirementExtractionService::extract(provider(&output.to_string()).as_ref(), &text)
            .await
            .unwrap_err();
    assert!(error.2.contains(".content.maximum"));
    output["requirements"][0]["content"]["maximum"] = Value::Null;
    output["requirements"][0]["content"]["target"]["value"]["maximum"] = 8.into();
    let error =
        RequirementExtractionService::extract(provider(&output.to_string()).as_ref(), &text)
            .await
            .unwrap_err();
    assert!(error.2.contains("Requirement 1:"));
}
