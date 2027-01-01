use ai_providers::{ApiKey, ApiMode, ProbeKind, ProviderConfig, StructuredRequest, build_provider};
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::Request,
    http::StatusCode,
    routing::{any, get, post},
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

async fn mock(router: Router) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    (
        base,
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() }),
    )
}
fn config(base: String, mode: ApiMode) -> ProviderConfig {
    serde_json::from_value(json!({"provider":"OPENAI_COMPATIBLE","base_url":base,"model":"gpt-5.5-pro","api_mode":mode})).unwrap()
}
fn response(text: &str) -> Value {
    let split = text.len() / 2;
    json!({"status":"completed","output":[{"type":"reasoning","summary":[{"type":"summary_text","text":"Do not use this as the answer"}]},{"type":"message","role":"assistant","content":[{"type":"output_text","text":&text[..split]},{"type":"output_text","text":&text[split..]}]}],"usage":{"input_tokens":2,"output_tokens":3,"total_tokens":5}})
}

#[tokio::test]
async fn preserves_user_base_paths_without_inserting_versions_or_provider_routes() {
    for (prefix, expected) in [
        ("", "/responses"),
        ("/v1", "/v1/responses"),
        ("/v1/", "/v1/responses"),
        ("/gateway/api/v2", "/gateway/api/v2/responses"),
        ("/gateway/team%2Fone/v1", "/gateway/team%2Fone/v1/responses"),
    ] {
        let router = Router::new().fallback(any(move |request: Request| async move {
            assert_eq!(request.uri().path(), expected);
            assert_eq!(request.method(), "POST");
            let body: Value =
                serde_json::from_slice(&to_bytes(request.into_body(), 100_000).await.unwrap())
                    .unwrap();
            assert_eq!(body["model"], "gpt-5.5-pro");
            assert_eq!(body["input"], "Reply OK.");
            assert_eq!(body["store"], false);
            assert_eq!(body["max_output_tokens"], 4096);
            assert!(body.get("messages").is_none());
            assert!(body.get("text").is_none());
            assert!(body.get("response_format").is_none());
            assert!(body.get("max_tokens").is_none());
            Json(response("OK"))
        }));
        let (base, task) = mock(router).await;
        let provider = build_provider(
            &config(format!("{base}{prefix}"), ApiMode::Responses),
            ApiKey::new("fixture-key".into()).unwrap(),
        )
        .unwrap();
        let result = provider.diagnose(ProbeKind::Text).await.unwrap();
        assert!(result.connected);
        assert_eq!(
            result.request_url.as_deref(),
            Some(format!("{base}{expected}").as_str())
        );
        assert_eq!(result.status_code, Some(200));
        assert!(result.response_body.is_none());
        task.abort();
    }
}

#[tokio::test]
async fn model_listing_is_get_only_and_does_not_prove_generation_support() {
    let router = Router::new().route(
        "/proxy/v1/models",
        get(|| async { Json(json!({"data":[{"id":"gpt-5.5-pro"},{"id":"another-model"}]})) }),
    );
    let (base, task) = mock(router).await;
    let provider = build_provider(
        &config(format!("{base}/proxy/v1"), ApiMode::Responses),
        ApiKey::new("fixture-key".into()).unwrap(),
    )
    .unwrap();
    let result = provider.diagnose(ProbeKind::Models).await.unwrap();
    assert!(result.connected);
    assert_eq!(result.method, Some("GET"));
    assert_eq!(result.model_available, Some(true));
    assert_eq!(result.models.len(), 2);
    assert!(result.message.contains("does not prove"));
    let text = provider.diagnose(ProbeKind::Text).await.unwrap();
    assert!(!text.connected);
    assert_eq!(text.status_code, Some(404));
    assert!(text.request_url.unwrap().ends_with("/proxy/v1/responses"));
    task.abort();
}

#[tokio::test]
async fn diagnostics_return_failure_status_and_body_without_raw_or_escaped_credentials() {
    for status in [400, 401, 403, 404, 429, 500] {
        let router=Router::new().route("/v1/responses",post(move || async move {(StatusCode::from_u16(status).unwrap(),r#"{"error":{"code":"model_not_found","message":"Use /responses, not /chat/completions. fixture\u002dkey"}}"#)}));
        let (base, task) = mock(router).await;
        let provider = build_provider(
            &config(format!("{base}/v1"), ApiMode::Responses),
            ApiKey::new("fixture-key".into()).unwrap(),
        )
        .unwrap();
        let diagnostic = provider.diagnose(ProbeKind::Text).await.unwrap();
        assert!(!diagnostic.connected);
        assert_eq!(diagnostic.status_code, Some(status));
        assert!(
            diagnostic
                .response_body
                .as_ref()
                .unwrap()
                .contains("Use /responses")
        );
        let serialized = serde_json::to_string(&diagnostic).unwrap();
        assert!(!serialized.contains("fixture-key"));
        assert!(!serialized.contains("fixture\\\\u002dkey"));
        assert!(serialized.contains("[REDACTED]"));
        assert_eq!(provider.telemetry().unwrap().request_status, "FAILED");
        task.abort();
    }
}

#[tokio::test]
async fn responses_schema_mapping_decoding_and_usage_preserve_engineering_contract() {
    let router = Router::new().route(
        "/v1/responses",
        post(|Json(body): Json<Value>| async move {
            assert!(body.get("response_format").is_none());
            assert_eq!(body["text"]["format"]["type"], "json_schema");
            assert_eq!(body["text"]["format"]["strict"], true);
            assert!(
                body["instructions"]
                    .as_str()
                    .unwrap()
                    .contains("UNVERIFIED")
            );
            Json(response(r#"{"ok":true}"#))
        }),
    );
    let (base, task) = mock(router).await;
    let provider = build_provider(
        &config(format!("{base}/v1"), ApiMode::Responses),
        ApiKey::new(String::new()).unwrap(),
    )
    .unwrap();
    let schema = json!({"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false});
    let output = provider
        .structured(StructuredRequest {
            system_prompt: "All output is UNVERIFIED",
            prompt: "Return JSON",
            schema: &schema,
        })
        .await
        .unwrap();
    assert_eq!(output.text, r#"{"ok":true}"#);
    assert_eq!(
        output.verification_state,
        pcb_domain::VerificationState::Unverified
    );
    let usage = provider.telemetry().unwrap().usage.unwrap();
    assert_eq!(
        (
            usage.prompt_tokens,
            usage.completion_tokens,
            usage.total_tokens
        ),
        (Some(2), Some(3), Some(5))
    );
    task.abort();
}

#[tokio::test]
async fn structured_probe_is_explicit_and_legacy_chat_stays_generic() {
    let seen = Arc::new(Mutex::new(vec![]));
    let captured = seen.clone();
    let router=Router::new().route("/custom/chat/completions",post(move |Json(body):Json<Value>| {captured.lock().unwrap().push(body.clone());async move {Json(json!({"choices":[{"message":{"content":if body.get("response_format").is_some(){r#"{"ok":true}"#}else{"OK"}}}]}))}}));
    let (base, task) = mock(router).await;
    let provider = build_provider(
        &config(format!("{base}/custom"), ApiMode::ChatCompletions),
        ApiKey::new(String::new()).unwrap(),
    )
    .unwrap();
    assert!(provider.diagnose(ProbeKind::Text).await.unwrap().connected);
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert!(
        provider
            .diagnose(ProbeKind::Structured)
            .await
            .unwrap()
            .connected
    );
    let seen = seen.lock().unwrap();
    assert!(seen[0].get("response_format").is_none());
    assert!(seen[0].get("max_tokens").is_none());
    assert!(seen[0].get("max_completion_tokens").is_none());
    assert_eq!(seen[1]["response_format"]["json_schema"]["strict"], true);
    task.abort();
}

#[tokio::test]
async fn incomplete_refusal_malformed_and_oversized_responses_are_diagnostic_failures() {
    for body in [json!({"status":"incomplete","incomplete_details":{"reason":"max_output_tokens"},"output":[]}).to_string(),json!({"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"No"}]}]}).to_string(),"not JSON".into(),"x".repeat(1_048_577)] {
        let router=Router::new().route("/responses",post(move ||{let body=body.clone();async move {body}}));let(base,task)=mock(router).await;let provider=build_provider(&config(base,ApiMode::Responses),ApiKey::new(String::new()).unwrap()).unwrap();let result=provider.diagnose(ProbeKind::Text).await.unwrap();assert!(!result.connected);assert_eq!(result.status_code,Some(200));assert!(result.response_body.is_some());assert!(result.response_body.unwrap().len()<=16_384);task.abort();
    }
}

#[tokio::test]
async fn failed_probe_never_redirects_or_automatically_falls_back() {
    let hits = Arc::new(Mutex::new(0));
    let captured = hits.clone();
    let router = Router::new().fallback(any(move |request: Request| {
        *captured.lock().unwrap() += 1;
        async move {
            assert_eq!(request.uri().path(), "/responses");
            (
                StatusCode::TEMPORARY_REDIRECT,
                [("location", "https://example.invalid/other")],
                Body::empty(),
            )
        }
    }));
    let (base, task) = mock(router).await;
    let provider = build_provider(
        &config(base, ApiMode::Responses),
        ApiKey::new("fixture-key".into()).unwrap(),
    )
    .unwrap();
    let result = provider.diagnose(ProbeKind::Text).await.unwrap();
    assert_eq!(result.status_code, Some(307));
    assert!(!result.connected);
    assert_eq!(*hits.lock().unwrap(), 1);
    task.abort();
}

#[test]
fn legacy_settings_default_to_chat_and_new_request_limits_are_validated() {
    let value:ProviderConfig=serde_json::from_value(json!({"provider":"OPENAI_COMPATIBLE","base_url":"https://provider.invalid/custom/v1","model":"custom"})).unwrap();
    assert_eq!(value.api_mode, ApiMode::ChatCompletions);
    assert_eq!(value.request_timeout_seconds, 180);
    for timeout in [0, 601] {
        let mut c = config("https://provider.invalid/v1".into(), ApiMode::Responses);
        c.request_timeout_seconds = timeout;
        assert!(build_provider(&c, ApiKey::new(String::new()).unwrap()).is_err());
    }
}

#[tokio::test]
async fn preserves_received_http_status_when_the_response_body_connection_breaks() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        loop {
            let mut chunk = [0; 4096];
            let count = socket.read(&mut chunk).await.unwrap();
            assert!(count > 0);
            request.extend_from_slice(&chunk[..count]);
            if let Some(end) = request.windows(4).position(|v| v == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&request[..end]);
                let length = headers
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if request.len() >= end + 4 + length {
                    break;
                }
            }
            assert!(request.len() < 100_000);
        }
        socket.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 1000\r\nConnection: close\r\n\r\npartial error").await.unwrap();
        socket.shutdown().await.unwrap();
    });
    let provider = build_provider(
        &config(base, ApiMode::Responses),
        ApiKey::new(String::new()).unwrap(),
    )
    .unwrap();
    let result = provider.diagnose(ProbeKind::Text).await.unwrap();
    assert!(!result.connected);
    assert_eq!(result.status_code, Some(404));
    assert_eq!(result.error_code.as_deref(), Some("PROVIDER_RESPONSE_READ"));
    assert!(result.body_truncated);
    task.await.unwrap();
}

#[tokio::test]
async fn nested_json_error_echoes_are_redacted_and_unicode_bodies_are_byte_bounded() {
    for body in [
        response(r#"{"ok":"fixture\u002dkey"}"#).to_string(),
        "測".repeat(20_000),
    ] {
        let router = Router::new().route(
            "/responses",
            post(move || {
                let body = body.clone();
                async move { body }
            }),
        );
        let (base, task) = mock(router).await;
        let provider = build_provider(
            &config(base, ApiMode::Responses),
            ApiKey::new("fixture-key".into()).unwrap(),
        )
        .unwrap();
        let report = provider.diagnose(ProbeKind::Structured).await.unwrap();
        assert!(!report.connected);
        let text = report.response_body.unwrap();
        assert!(text.len() <= 16_384);
        assert!(!text.contains("fixture"));
        task.abort();
    }
}

#[test]
fn official_openai_host_requires_key_even_with_generic_provider() {
    for key in ["", "   "] {
        let result = build_provider(
            &config("https://api.openai.com/v1".into(), ApiMode::Responses),
            ApiKey::new(key.into()).unwrap(),
        );
        assert!(
            matches!(result, Err(ai_providers::ProviderError::InvalidConfig(message)) if message.contains("re-enter"))
        );
    }
    // Generic unauthenticated providers remain supported.
    assert!(
        build_provider(
            &config("https://provider.test/v1".into(), ApiMode::Responses),
            ApiKey::new(String::new()).unwrap(),
        )
        .is_ok()
    );
}

#[tokio::test]
async fn all_probes_send_saved_bearer_key_in_both_protocols() {
    for mode in [ApiMode::Responses, ApiMode::ChatCompletions] {
        let router = Router::new().fallback(any(move |request: Request| async move {
            assert_eq!(request.headers()["authorization"], "Bearer fixture-key");
            if request.method() == "GET" {
                Json(json!({"data":[{"id":"gpt-5.5-pro"}]}))
            } else {
                let body: Value =
                    serde_json::from_slice(&to_bytes(request.into_body(), 100_000).await.unwrap())
                        .unwrap();
                let structured =
                    body.get("text").is_some() || body.get("response_format").is_some();
                let text = if structured { r#"{"ok":true}"# } else { "OK" };
                Json(match mode {
                    ApiMode::Responses => response(text),
                    ApiMode::ChatCompletions => json!({"choices":[{"message":{"content":text}}]}),
                })
            }
        }));
        let (base, task) = mock(router).await;
        let mut cfg = config(base, mode);
        cfg.structured_output = ai_providers::StructuredOutputMode::JsonSchema;
        let provider = build_provider(&cfg, ApiKey::new("fixture-key".into()).unwrap()).unwrap();
        for kind in [ProbeKind::Models, ProbeKind::Text, ProbeKind::Structured] {
            assert!(provider.diagnose(kind).await.unwrap().connected);
        }
        task.abort();
    }
}

#[tokio::test]
async fn structured_failures_distinguish_incomplete_refusal_and_non_json_without_echoing_output() {
    use ai_providers::ProviderError;
    let schema = json!({"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false});
    for (body, expected) in [
        (json!({"status":"incomplete","output":[]}), "incomplete"),
        (
            json!({"status":"completed","output":[{"type":"message","content":[{"type":"refusal","refusal":"private text"}]}]}),
            "refusal",
        ),
        (response("private non-JSON output"), "json"),
    ] {
        let router = Router::new().route(
            "/responses",
            post(move || {
                let body = body.clone();
                async move { Json(body) }
            }),
        );
        let (base, task) = mock(router).await;
        let p = build_provider(
            &config(base, ApiMode::Responses),
            ApiKey::new("fixture-key".into()).unwrap(),
        )
        .unwrap();
        let error = p
            .structured(StructuredRequest {
                system_prompt: "test",
                prompt: "test",
                schema: &schema,
            })
            .await
            .unwrap_err();
        assert!(match expected {
            "incomplete" => matches!(error, ProviderError::IncompleteResponse),
            "refusal" => matches!(error, ProviderError::RefusedResponse),
            _ => matches!(error, ProviderError::InvalidStructuredJson),
        });
        assert!(!error.to_string().contains("private"));
        task.abort();
    }
}
