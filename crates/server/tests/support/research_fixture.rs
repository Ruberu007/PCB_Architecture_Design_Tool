#![allow(unused_imports)]
pub(super) use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
pub(super) use async_trait::async_trait;
pub(super) use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
pub(super) use pcb_domain::{
    CreateProject, Project, VerificationState, requirements::Confidence, research::*,
};
pub(super) use pcb_server::{
    AppState, app,
    research::{
        ExtractionContext,
        documents::{FetchedDocument, ParsedDocument},
        policy::TrustedSourceRegistry,
    },
    store::ProjectStore,
};
pub(super) use serde_json::{Value, json};
pub(super) use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
pub(super) use tower::ServiceExt;
struct MockAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for MockAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        panic!("Structured only")
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest {
            connected: true,
            message: "mock",
        })
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        assert!(r.system_prompt.contains("untrusted DATA"));
        assert_eq!(r.schema["additionalProperties"], false);
        let mode = self.0.load(Ordering::SeqCst);
        if mode == 5 {
            return Err(ProviderError::Timeout);
        }
        if mode == 6 {
            return Err(ProviderError::Authentication);
        }
        if mode == 7 {
            return Ok(AiResponse {
                text: "{}".into(),
                verification_state: VerificationState::Unverified,
            });
        }
        if mode == 4 {
            return Ok(AiResponse {
                text: "not JSON".into(),
                verification_state: VerificationState::Unverified,
            });
        }
        let mut v = if r.schema["properties"].get("architecture_type").is_some() {
            let mut v = architecture("AI alternative", json!([]), json!([]));
            v["architecture_type"] = json!("CUSTOM_PROPOSED");
            v
        } else {
            json!({"outcome":"INSUFFICIENT_EVIDENCE","recommended_architecture_ids":[],"rationale":"Battery runtime and integration remain unknown; investigate before ranking","strengths":[],"weaknesses":["Runtime not established"],"risks":["Power-domain integration requires investigation"],"unresolved_questions":["72 hour runtime requires measurement"],"evidence_ids":[],"confidence":"LOW"})
        };
        if mode == 8 {
            v["outcome"] = json!("CANDIDATES");
            v["recommended_architecture_ids"] = json!(["SYSARCH-001"]);
            v["evidence_ids"] = json!(["EVID-001"]);
        }
        if mode == 1 {
            v["evidence_ids"] = json!(["EVID-999"]);
        }
        if mode == 2 {
            v["outcome"] = json!("CANDIDATES");
            v["recommended_architecture_ids"] = json!(["SYSARCH-999"]);
            v["evidence_ids"] = json!(["EVID-001"]);
        }
        if mode == 3 {
            v["weights"] = json!({"COST":100});
        }
        Ok(AiResponse {
            text: v.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
pub(super) async fn request(
    a: &Router,
    method: &str,
    path: &str,
    body: Value,
) -> (StatusCode, Value) {
    let r = a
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
    let status = r.status();
    let b = to_bytes(r.into_body(), 4_000_000).await.unwrap();
    (status, serde_json::from_slice(&b).unwrap())
}
pub(super) fn architecture(name: &str, refs: Value, evidence: Value) -> Value {
    json!({"name":name,"description":"Conceptual system with unverified integration","architecture_type":"ENGINEER_DEFINED","reference_ids":refs,"capabilities":[{"kind":"GNSS","name":"GNSS","description":"Positioning capability under investigation","requirement_ids":["REQ-001"],"evidence_ids":evidence,"assumptions":[],"limitations":[]}],"assumptions":[],"limitations":[]})
}
pub(super) struct Fixture {
    pub(super) app: Router,
    pub(super) store: ProjectStore,
    pub(super) p: String,
    pub(super) mode: Arc<AtomicUsize>,
}
pub(super) async fn fixture() -> Fixture {
    fixture_at("sqlite::memory:").await
}
pub(super) async fn fixture_at(url: &str) -> Fixture {
    let store = ProjectStore::connect(url).await.unwrap();
    let mode = Arc::new(AtomicUsize::new(0));
    let app = app(AppState::with_provider(
        store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "mock".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(MockAi(mode.clone())),
    ));
    let project = Project::new(CreateProject {
        name: "Wearable Panic Button".into(),
        description: "Synthetic M4 fixture".into(),
        natural_language_requirements: "GNSS required; battery runtime unknown".into(),
    })
    .unwrap();
    store.insert(&project).await.unwrap();
    let p = project.id.to_string();
    let(s,w)=request(&app,"POST",&format!("/api/projects/{p}/requirements"),json!({"content":{"category":"GNSS","title":"GNSS positioning","description":"GNSS is required","requirement_type":"BOOLEAN","target":{"kind":"BOOLEAN","value":true},"unit":null,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"}})).await;
    assert_eq!(s, StatusCode::CREATED, "{w}");
    let (s, w) = request(
        &app,
        "POST",
        &format!("/api/projects/{p}/requirements/REQ-001/approve"),
        json!({"expected_revision":w["requirements"][0]["revision"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{w}");
    let requirements = store
        .requirement_workspace(project.id)
        .await
        .unwrap()
        .requirements;
    let sid = store
        .begin_research(project.id, &requirements, "MOCK", None, None)
        .await
        .unwrap();
    let registry = TrustedSourceRegistry::default();
    let found = pcb_server::research::search::SearchResult {
        title: "GNSS reference design".into(),
        url: "https://www.ti.com/reference-design/m4-fixture".into(),
    };
    let (src, _) = store
        .register_source(project.id, &sid, &found, &registry, &requirements)
        .await
        .unwrap();
    let locator = EvidenceLocator {
        page: Some(1),
        ..Default::default()
    };
    let quote = "This reference design describes a GNSS receiver and BLE subsystem. Alternate configuration omits GNSS.";
    let doc = FetchedDocument {
        canonical_url: found.url,
        mime: "text/html".into(),
        bytes: quote.as_bytes().to_vec(),
    };
    let parsed = ParsedDocument {
        title: Some(found.title),
        document_number: Some("SYNTHETIC-M4".into()),
        document_revision: None,
        publication_date: None,
        chunks: vec![DocumentChunk {
            index: 0,
            text: quote.into(),
            locator: locator.clone(),
        }],
    };
    store
        .save_document(project.id, &src, &doc, &parsed, "fixture-hash", &registry)
        .await
        .unwrap();
    let source = store
        .research_workspace(project.id)
        .await
        .unwrap()
        .sources
        .remove(0);
    let candidates = [SupportLevel::Supports, SupportLevel::Contradicts]
        .into_iter()
        .map(|support_level| EvidenceCandidate {
            requirement_ids: vec!["REQ-001".into()],
            chunk_index: 0,
            claim: "GNSS architecture evidence".into(),
            claim_type: ClaimType::Architecture,
            support_level,
            extracted_value: None,
            unit: None,
            evidence_text: quote.into(),
            locator: locator.clone(),
            confidence: Confidence::Medium,
        })
        .collect();
    let extraction = EvidenceExtraction {
        evidence_candidates: candidates,
        architectures: vec![
            ArchitectureCandidate {
                name: "Manufacturer GNSS pattern".into(),
                description: "Synthetic manufacturer pattern for tests".into(),
                architecture_type: ArchitectureType::ManufacturerReferenceDesign,
                evidence_indices: vec![0],
                functional_blocks: vec!["GNSS receiver".into()],
                confidence: Confidence::Medium,
            },
            ArchitectureCandidate {
                name: "Manufacturer BLE pattern".into(),
                description: "Synthetic alternate pattern".into(),
                architecture_type: ArchitectureType::ManufacturerReferenceDesign,
                evidence_indices: vec![0],
                functional_blocks: vec!["BLE subsystem".into()],
                confidence: Confidence::Medium,
            },
        ],
        unsupported: vec![],
        conflicts: vec![],
        notes: String::new(),
    };
    store
        .save_extraction(
            project.id,
            &source,
            &requirements,
            ExtractionContext {
                fingerprint: "fixture",
                provider: "MOCK",
                model: "MOCK",
            },
            &extraction,
        )
        .await
        .unwrap();
    store
        .research_status(project.id, &sid, ResearchStatus::ReviewRequired, None)
        .await
        .unwrap();
    store
        .research_review(
            project.id,
            "source",
            &src,
            source.revision,
            "APPROVED",
            None,
        )
        .await
        .unwrap();
    for id in ["EVID-001", "EVID-002"] {
        store
            .research_review(project.id, "evidence", id, 1, "APPROVED", None)
            .await
            .unwrap();
    }
    for id in ["ARCH-001", "ARCH-002"] {
        store
            .research_review(project.id, "architecture", id, 1, "ENGINEER_APPROVED", None)
            .await
            .unwrap();
    }
    Fixture {
        app,
        store,
        p,
        mode,
    }
}
pub(super) async fn create(f: &Fixture, name: &str, evidence: Value) -> String {
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures", f.p),
        architecture(name, json!([]), evidence),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    b["id"].as_str().unwrap().into()
}
pub(super) async fn workspace(f: &Fixture) -> Value {
    let (s, b) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{}/comparison-workspace", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    b
}
pub(super) async fn comparison(f: &Fixture, ids: &[String]) -> String {
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons", f.p),
        json!({"name":"Tradeoff comparison","architecture_ids":ids}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    b["id"].as_str().unwrap().into()
}
