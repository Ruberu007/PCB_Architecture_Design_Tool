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
                assert!(
                    body["messages"][0]["content"]
                        .as_str()
                        .unwrap()
                        .contains("UNVERIFIED")
                );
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
    let mut value = config("https://example.com/v1".into());
    value.provider = ProviderKind::Custom;
    assert!(matches!(
        build_provider(&value, ApiKey::new(String::new()).unwrap()),
        Err(ProviderError::Unsupported)
    ));
    for provider in [ProviderKind::Anthropic, ProviderKind::GoogleGemini] {
        let mut value = config("https://example.com/v1".into());
        value.provider = provider;
        assert!(provider.supported());
        assert!(matches!(
            build_provider(&value, ApiKey::new(String::new()).unwrap()),
            Err(ProviderError::InvalidConfig(_))
        ));
        assert!(build_provider(&value, ApiKey::new("key".into()).unwrap()).is_ok());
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

type Bodies = std::sync::Arc<std::sync::Mutex<Vec<Value>>>;

/// Records each request body and answers with `reply(body)`.
async fn recording(
    reply: fn(&Value) -> (u16, Value),
) -> (String, Bodies, tokio::task::JoinHandle<()>) {
    let bodies: Bodies = Default::default();
    let seen = bodies.clone();
    let router = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(body): Json<Value>| {
            let seen = seen.clone();
            async move {
                let (status, value) = reply(&body);
                seen.lock().unwrap().push(body);
                (StatusCode::from_u16(status).unwrap(), Json(value))
            }
        }),
    );
    let (base, task) = mock(router).await;
    (base, bodies, task)
}

fn ok_reply(_: &Value) -> (u16, Value) {
    (200, json!({"choices":[{"message":{"content":"OK"}}]}))
}

fn provider_of(kind: ProviderKind, base: &str) -> std::sync::Arc<dyn ai_providers::AiProvider> {
    let mut value = config(base.into());
    value.provider = kind;
    build_provider(&value, ApiKey::new("test-key".into()).unwrap()).unwrap()
}

#[tokio::test]
async fn connection_probe_uses_the_token_field_each_provider_accepts() {
    for (kind, used, unused) in [
        (ProviderKind::OpenAi, "max_completion_tokens", "max_tokens"),
        (
            ProviderKind::Anthropic,
            "max_tokens",
            "max_completion_tokens",
        ),
        (
            ProviderKind::GoogleGemini,
            "max_tokens",
            "max_completion_tokens",
        ),
        (
            ProviderKind::OpenAiCompatible,
            "max_tokens",
            "max_completion_tokens",
        ),
    ] {
        let (base, bodies, task) = recording(ok_reply).await;
        assert!(
            provider_of(kind, &base)
                .test_connection()
                .await
                .unwrap()
                .connected
        );
        let bodies = bodies.lock().unwrap();
        assert_eq!(bodies.len(), 1);
        assert!(bodies[0][used].as_u64().unwrap() > 0, "{kind:?}");
        assert!(bodies[0].get(unused).is_none(), "{kind:?}");
        task.abort();
    }
}

#[tokio::test]
async fn connection_probe_retries_once_when_only_the_token_field_is_refused() {
    let (base, bodies, task) = recording(|body| {
        if body.get("max_tokens").is_some() {
            (400, json!({"error":{"code":"unsupported_parameter","param":"max_tokens","message":"private"}}))
        } else {
            ok_reply(body)
        }
    })
    .await;
    let provider = provider_of(ProviderKind::OpenAiCompatible, &base);
    assert!(provider.test_connection().await.unwrap().connected);
    assert_eq!(bodies.lock().unwrap().len(), 2);
    task.abort();

    let (base, bodies, task) = recording(|_| (400, json!({"error":{"code":"other"}}))).await;
    let provider = provider_of(ProviderKind::OpenAiCompatible, &base);
    assert!(provider.test_connection().await.is_err());
    assert_eq!(
        bodies.lock().unwrap().len(),
        1,
        "other errors never repeat a request"
    );
    task.abort();
}

#[tokio::test]
async fn reasoning_model_that_spends_the_probe_limit_is_connected_but_not_a_valid_answer() {
    let (base, _, task) = recording(|_| {
        (
            200,
            json!({"choices":[{"finish_reason":"length","message":{"content":""}}]}),
        )
    })
    .await;
    let provider = provider_of(ProviderKind::OpenAi, &base);
    assert!(provider.test_connection().await.unwrap().connected);
    assert!(matches!(
        provider.complete("test").await,
        Err(ProviderError::InvalidResponse)
    ));
    task.abort();
}

#[tokio::test]
async fn common_setup_mistakes_get_specific_errors_without_upstream_text() {
    for (status, body, expected) in [
        (
            404,
            json!({"error":{"type":"not_found_error","message":"SECRET"}}),
            "base URL and the model name",
        ),
        // Gemini reports an invalid key as HTTP 400, sometimes inside an array.
        (
            400,
            json!([{"error":{"code":400,"status":"INVALID_ARGUMENT","message":"API key not valid. SECRET"}}]),
            "API key",
        ),
        (
            400,
            json!({"error":{"details":[{"reason":"API_KEY_INVALID"}],"message":"SECRET"}}),
            "API key",
        ),
    ] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move || {
                let body = body.clone();
                async move { (StatusCode::from_u16(status).unwrap(), Json(body)) }
            }),
        );
        let (base, task) = mock(router).await;
        let error = provider_of(ProviderKind::GoogleGemini, &base)
            .test_connection()
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
        assert!(!error.contains("SECRET"));
        task.abort();
    }
}

#[tokio::test]
async fn structured_requests_explain_a_refused_format_and_accept_fenced_json() {
    use ai_providers::StructuredRequest;
    let schema = json!({"type":"object","properties":{"a":{"type":"string","maxLength":9}},"required":["a"],"additionalProperties":false});
    let request = || StructuredRequest {
        system_prompt: "test",
        prompt: "test",
        schema: &schema,
    };
    for status in [400, 422] {
        let router = Router::new().route(
            "/v1/chat/completions",
            post(move || async move { (StatusCode::from_u16(status).unwrap(), "SECRET") }),
        );
        let (base, task) = mock(router).await;
        let error = provider_of(ProviderKind::OpenAiCompatible, &base)
            .structured(request())
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("output mode"), "{error}");
        assert!(!error.contains("SECRET"));
        task.abort();
    }
    let (base, bodies, task) = recording(|_| {
        (
            200,
            json!({"choices":[{"message":{"content":"```json\n{\"a\":\"b\"}\n```"}}]}),
        )
    })
    .await;
    let reply = provider_of(ProviderKind::OpenAiCompatible, &base)
        .structured(request())
        .await
        .unwrap();
    assert_eq!(reply.text, r#"{"a":"b"}"#);
    provider_of(ProviderKind::Anthropic, &base)
        .structured(request())
        .await
        .unwrap();
    let bodies = bodies.lock().unwrap();
    let sent =
        |i: usize| bodies[i]["response_format"]["json_schema"]["schema"]["properties"]["a"].clone();
    assert_eq!(sent(0)["maxLength"], 9);
    assert!(sent(1).get("maxLength").is_none());
    assert!(
        bodies
            .iter()
            .all(|b| b.get("max_tokens").is_none() && b.get("max_completion_tokens").is_none())
    );
    task.abort();
}

#[tokio::test]
async fn a_pasted_full_endpoint_address_is_accepted() {
    let (base, bodies, task) = recording(ok_reply).await;
    for suffix in ["/chat/completions", "/chat/completions/", "/"] {
        let provider = provider_of(ProviderKind::OpenAiCompatible, &format!("{base}{suffix}"));
        assert!(provider.test_connection().await.unwrap().connected);
    }
    assert_eq!(bodies.lock().unwrap().len(), 3);
    task.abort();
}
