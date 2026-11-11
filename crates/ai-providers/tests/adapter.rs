use ai_providers::{ApiKey, ProviderConfig, ProviderError, ProviderKind, build_provider};
use axum::{Json, Router, http::StatusCode, routing::post};
use pcb_domain::VerificationState;
use serde_json::{Value, json};

fn config(base_url: String) -> ProviderConfig {
    ProviderConfig {
        provider: ProviderKind::OpenAiCompatible,
        base_url,
        model: "test-model".into(),
        structured_output: Default::default(),
        api_mode: Default::default(),
        request_timeout_seconds: 180,
        test_max_output_tokens: 4096,
    }
}

async fn mock(router: Router) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (base, task)
}

#[tokio::test]
async fn compatible_adapter_preserves_model_and_marks_response_unverified() {
    let router = Router::new().route(
        "/v1/chat/completions",
        post(
            |headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>| async move {
                assert_eq!(headers["authorization"], "Bearer test-secret-value");
                assert_eq!(body["model"], "test-model");
                assert_eq!(body["stream"], false);
                if body["messages"][1]["content"] == "Draft a response" {
                    assert!(
                        body["messages"][0]["content"]
                            .as_str()
                            .unwrap()
                            .contains("UNVERIFIED")
                    );
                } else {
                    assert!(body.get("response_format").is_none());
                }
                Json(json!({"choices":[{"message":{"content":"A suggestion test-secret-value"}}]}))
            },
        ),
    );
    let (base, task) = mock(router).await;
    let provider = build_provider(
        &config(base),
        ApiKey::new("test-secret-value".into()).unwrap(),
    )
    .unwrap();
    let reply = provider.complete("Draft a response").await.unwrap();
    assert_eq!(reply.verification_state, VerificationState::Unverified);
    assert_eq!(reply.text, "A suggestion [REDACTED]");
    let probe = provider.test_connection().await.unwrap();
    assert!(probe.connected);
    assert!(
        !serde_json::to_string(&probe)
            .unwrap()
            .contains("test-secret-value")
    );
    task.abort();
}

#[tokio::test]
async fn upstream_error_bodies_are_never_exposed() {
    for (status, expected) in [(401, "API key"), (429, "rate limit"), (500, "500")] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move || async move {
                (
                    StatusCode::from_u16(status).unwrap(),
                    "sensitive-upstream-body",
                )
            }),
        );
        let (base, task) = mock(router).await;
        let provider = build_provider(&config(base), ApiKey::new(String::new()).unwrap()).unwrap();
        let error = provider.test_connection().await.unwrap_err().to_string();
        assert!(error.contains(expected));
        assert!(!error.contains("sensitive-upstream-body"));
        task.abort();
    }
}

#[tokio::test]
async fn rejects_empty_malformed_and_oversized_success_responses() {
    for body in [
        r#"{"choices":[]}"#.to_owned(),
        "not-json".into(),
        "x".repeat(1_048_577),
    ] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move || {
                let body = body.clone();
                async move { body }
            }),
        );
        let (base, task) = mock(router).await;
        let provider = build_provider(&config(base), ApiKey::new(String::new()).unwrap()).unwrap();
        assert!(matches!(
            provider.test_connection().await,
            Err(ProviderError::InvalidResponse)
        ));
        task.abort();
    }
}

#[tokio::test]
async fn refuses_redirects_to_protect_credentials() {
    let router = Router::new().route(
        "/v1/chat/completions",
        post(|| async {
            (
                StatusCode::TEMPORARY_REDIRECT,
                [("location", "https://example.invalid/steal")],
            )
        }),
    );
    let (base, task) = mock(router).await;
    let provider = build_provider(&config(base), ApiKey::new("test-key".into()).unwrap()).unwrap();
    assert!(matches!(
        provider.test_connection().await,
        Err(ProviderError::Http(307))
    ));
    task.abort();
}

#[test]
fn validates_endpoint_and_provider_without_network() {
    for url in [
        "http://example.com/v1",
        "https://user:password@example.com/v1",
        "https://example.com/v1?key=secret",
        "https://example.com/v1#secret",
        "file:///tmp/test",
    ] {
        assert!(build_provider(&config(url.into()), ApiKey::new(String::new()).unwrap()).is_err());
    }
    for provider in [
        ProviderKind::Anthropic,
        ProviderKind::GoogleGemini,
        ProviderKind::Custom,
    ] {
        let mut value = config("https://example.com/v1".into());
        value.provider = provider;
        assert!(matches!(
            build_provider(&value, ApiKey::new(String::new()).unwrap()),
            Err(ProviderError::Unsupported)
        ));
    }
    assert!(ApiKey::new("key\nheader".into()).is_err());
    let mut value = config("https://example.com/v1".into());
    value.provider = ProviderKind::OpenAi;
    assert!(build_provider(&value, ApiKey::new(String::new()).unwrap()).is_err());
}

#[tokio::test]
async fn structured_modes_send_schema_or_json_object_and_keep_results_unverified() {
    use ai_providers::{StructuredOutputMode, StructuredRequest};
    for mode in [
        StructuredOutputMode::JsonSchema,
        StructuredOutputMode::JsonObject,
    ] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move |Json(body): Json<serde_json::Value>| async move {
                assert_eq!(body["model"], "test-model");
                assert!(
                    body["messages"][0]["content"]
                        .as_str()
                        .unwrap()
                        .contains("JSON schema:")
                );
                match mode {
                    StructuredOutputMode::JsonSchema => {
                        assert_eq!(body["response_format"]["type"], "json_schema");
                        assert_eq!(body["response_format"]["json_schema"]["strict"], true);
                    }
                    _ => assert_eq!(body["response_format"]["type"], "json_object"),
                }
                Json(json!({"choices":[{"message":{"content":"{\"summary\":\"test-value\"}"}}]}))
            }),
        );
        let (url, task) = mock(router).await;
        let mut config = config(url);
        config.structured_output = mode;
        let provider = build_provider(&config, ApiKey::new("test-secret".into()).unwrap()).unwrap();
        let schema =
            json!({"type":"object","properties":{},"required":[],"additionalProperties":false});
        let result = provider
            .structured(StructuredRequest {
                system_prompt: "Requirements only",
                prompt: "Battery powered",
                schema: &schema,
            })
            .await
            .unwrap();
        assert_eq!(result.verification_state, VerificationState::Unverified);
        assert!(!result.text.contains("test-secret"));
        task.abort();
    }
    let mut config = config("http://127.0.0.1:1/v1".into());
    config.structured_output = StructuredOutputMode::Unsupported;
    let provider = build_provider(&config, ApiKey::new(String::new()).unwrap()).unwrap();
    let schema = json!({});
    assert!(matches!(
        provider
            .structured(StructuredRequest {
                system_prompt: "test",
                prompt: "test",
                schema: &schema
            })
            .await,
        Err(ProviderError::StructuredUnsupported)
    ));
}

#[tokio::test]
async fn escaped_structured_credential_echoes_are_rejected() {
    use ai_providers::StructuredRequest;
    let router = Router::new().route(
        "/v1/chat/completions",
        post(|| async {
            Json(json!({"choices":[{"message":{"content":"{\"summary\":\"test\\u002dsecret\"}"}}]}))
        }),
    );
    let (url, task) = mock(router).await;
    let provider =
        build_provider(&config(url), ApiKey::new("test-secret".into()).unwrap()).unwrap();
    let schema = json!({});
    assert!(matches!(
        provider
            .structured(StructuredRequest {
                system_prompt: "test",
                prompt: "test",
                schema: &schema
            })
            .await,
        Err(ProviderError::InvalidResponse)
    ));
    task.abort();
}

#[tokio::test]
async fn quota_model_and_rate_errors_are_allowlisted_and_sanitized() {
    for (status, code, kind, expected) in [
        (
            429,
            "credit_balance_exhausted",
            "insufficient_quota",
            "credit is exhausted",
        ),
        (429, "insufficient_quota", "x", "credit is exhausted"),
        (429, "rate_limit_exceeded", "tokens", "rate limit"),
        (
            404,
            "model_not_found",
            "invalid_request_error",
            "configured model",
        ),
    ] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move || async move {
                (
                    StatusCode::from_u16(status).unwrap(),
                    Json(json!({"error":{"code":code,"type":kind,"message":"SECRET-ERROR-TEXT"}})),
                )
            }),
        );
        let (base, task) = mock(router).await;
        let provider = build_provider(&config(base), ApiKey::new(String::new()).unwrap()).unwrap();
        let error = provider.complete("test").await.unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
        assert!(!error.contains("SECRET-ERROR-TEXT"));
        assert_eq!(provider.telemetry().unwrap().request_status, "FAILED");
        task.abort();
    }
}

#[tokio::test]
async fn token_telemetry_preserves_unknowns_and_never_content_or_credentials() {
    for usage in [
        json!({"prompt_tokens":12,"completion_tokens":7,"total_tokens":19}),
        Value::Null,
    ] {
        let router=Router::new().route("/v1/chat/completions",post(move || {let usage=usage.clone();async move {Json(json!({"model":"upstream-secret","choices":[{"message":{"content":"private content"}}],"usage":usage}))}}));
        let (base, task) = mock(router).await;
        let provider =
            build_provider(&config(base), ApiKey::new("private-key".into()).unwrap()).unwrap();
        assert!(provider.telemetry().is_none());
        provider.complete("test").await.unwrap();
        let snapshot = provider.telemetry().unwrap();
        assert_eq!(snapshot.request_status, "SUCCEEDED");
        assert_eq!(snapshot.model, "test-model");
        if let Some(usage) = &snapshot.usage {
            assert_eq!(usage.total_tokens, Some(19));
        }
        let text = serde_json::to_string(&snapshot).unwrap();
        assert!(!text.contains("private"));
        assert!(!text.contains("upstream-secret"));
        task.abort();
    }
}
