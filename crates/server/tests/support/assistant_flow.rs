use super::*;
use pcb_server::research::documents::TechnicalDocumentParser;

struct AssistantAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for AssistantAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        assert!(r.system_prompt.contains("untrusted"));
        let context: Value = serde_json::from_str(r.prompt).unwrap();
        let mode = self.0.load(Ordering::SeqCst);
        let answer = if r.schema["properties"].get("parts").is_some() {
            assert!(
                context["allowed_manufacturers"]
                    .to_string()
                    .contains("ti.com")
            );
            let part = |number: &str, url: Value| json!({"manufacturer":"Texas Instruments","manufacturer_part_number":number,"description":"Synthetic","category":"OTHER","package":null,"product_url":url,"datasheet_url":null,"reason":"Fits the synthetic block"});
            json!({"parts":[
                part("TEST-7-R1", json!("https://www.ti.com/product/TEST-7-R1")),
                part("TEST-8", json!("https://parts.example.com/TEST-8")),
                part("test-7-r1", json!("https://www.ti.com/product/TEST-7-R1")),
                part("", json!("https://www.ti.com/product/X")),
            ]})
        } else {
            let mut notes = context["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| json!({"key":i["key"],"justification":"Draft reason","known_risk":"Draft risk","corrective_action":"Draft action"}))
                .collect::<Vec<_>>();
            match mode {
                1 => {
                    notes.pop();
                }
                2 => notes[0]["key"] = json!("INVENTED"),
                3 => notes[0]["known_risk"] = json!(" "),
                4 => notes[0]["approved"] = json!(true),
                _ => {}
            }
            json!({"notes":notes})
        };
        Ok(AiResponse {
            text: answer.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
async fn assistant_ready() -> Fixture {
    let (mut f, _) = component_ready(false).await;
    f.mode = Arc::new(AtomicUsize::new(0));
    f.app = app(AppState::with_provider(
        f.store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "ASSISTANT-TEST-MOCK".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(AssistantAi(f.mode.clone())),
    ));
    f
}

#[tokio::test]
async fn assistant_parts_are_search_leads_on_official_sites_and_never_saved() {
    let f = assistant_ready().await;
    let body = json!({"functional_block_id":"BLOCK-001"});
    let (s, v) = call(&f, "POST", "assistant/parts", body.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let parts = v["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 1, "{v}");
    assert_eq!(
        parts[0]["component"]["manufacturer_part_number"],
        "TEST-7-R1"
    );
    let refused = v["refused"].as_array().unwrap();
    assert_eq!(refused.len(), 3, "{v}");
    assert!(refused[0]["why"].as_str().unwrap().contains("official"));
    assert!(refused[1]["why"].as_str().unwrap().contains("already"));
    let w = component_workspace(&f).await;
    assert!(w["candidates"].as_array().unwrap().is_empty());
    let unknown = json!({"functional_block_id":"BLOCK-999"});
    assert_eq!(
        call(&f, "POST", "assistant/parts", unknown).await.0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn assistant_notes_answer_every_open_point_or_nothing() {
    let f = assistant_ready().await;
    let body = json!({"stage":"Part selection","items":[{"key":"A:1","title":"Peak current is unknown","detail":""},{"key":"B:2","title":"Lifecycle is unknown","detail":"Not found"}]});
    let (s, v) = call(&f, "POST", "assistant/review-notes", body.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["notes"][1]["key"], "B:2");
    for mode in 1..=4 {
        f.mode.store(mode, Ordering::SeqCst);
        let (s, v) = call(&f, "POST", "assistant/review-notes", body.clone()).await;
        assert_eq!(s, StatusCode::BAD_GATEWAY, "{mode}: {v}");
        assert_eq!(v["error"]["code"], "INVALID_ASSISTANT_DRAFT");
    }
    for items in [
        json!([]),
        json!([{"key":"A","title":"x","detail":""},{"key":"A","title":"x","detail":""}]),
    ] {
        let (s, _) = call(
            &f,
            "POST",
            "assistant/review-notes",
            json!({"stage":"Part selection","items":items}),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }
}

/// Official pages for the guided browser test: the part number is taken from the address.
struct AssistantDocuments;
#[async_trait]
impl pcb_server::research::documents::DocumentFetcher for AssistantDocuments {
    async fn fetch(&self, url: &str, _: usize) -> Result<FetchedDocument, String> {
        let number = url.rsplit('/').next().unwrap_or_default();
        if !url.contains("/product/") {
            return Err("Synthetic page not found".into());
        }
        Ok(FetchedDocument {
            canonical_url: url.into(),
            mime: "text/html".into(),
            bytes: format!("<html><head><title>SYNTHETIC TEST product page</title></head><body><p>Texas Instruments {number} exact orderable synthetic device.</p><p>Recommended operating supply voltage minimum 2.7 V and maximum 3.6 V.</p></body></html>").into_bytes(),
        })
    }
}
struct NoSearch;
#[async_trait]
impl pcb_server::research::search::SearchProvider for NoSearch {
    fn name(&self) -> &str {
        "NOT_CONFIGURED"
    }
    async fn search(
        &self,
        _: &ResearchQuery,
        _: usize,
    ) -> Result<Vec<pcb_server::research::search::SearchResult>, String> {
        Err("Automatic source search is not configured".into())
    }
}
/// Empty project database with synthetic manufacturer pages. Connect a local mock AI in the app.
#[tokio::test]
#[ignore = "manual server for the guided AI flow in a browser"]
async fn serve_assistant_fixture() {
    let url = format!("sqlite://{}?mode=rwc", temp_database::path("pcb-assistant"));
    let store = ProjectStore::connect(&url).await.unwrap();
    let state = AppState::new(store).with_research(pcb_server::research::ResearchRuntime::new(
        Arc::new(NoSearch),
        Arc::new(AssistantDocuments),
        Arc::new(TechnicalDocumentParser),
        TrustedSourceRegistry::default(),
        Default::default(),
    ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3143")
        .await
        .unwrap();
    println!("Assistant fixture on http://127.0.0.1:3143");
    axum::serve(listener, app(state)).await.unwrap();
}
