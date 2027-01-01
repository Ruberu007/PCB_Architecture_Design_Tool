// Exercise the desktop's pure credential-restoration helper in the normal workspace
// suite, without launching a webview or touching the user's OS credential store.
#[path = "../../../desktop/src/provider_restore.rs"]
mod provider_restore;

use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use pcb_server::{AppState, app, store::ProjectStore};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn read(state: &AppState, path: &str) -> Value {
    let response = app(state.clone())
        .oneshot(
            Request::builder()
                .uri(path)
                .header("host", "127.0.0.1")
                .header("x-pcb-client", "desktop-v1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(response.status().is_success());
    serde_json::from_slice(&to_bytes(response.into_body(), 1_048_576).await.unwrap()).unwrap()
}

#[tokio::test]
async fn invalid_restoration_keeps_projects_accessible_and_valid_settings_intact() {
    let state = AppState::new(ProjectStore::connect("sqlite::memory:").await.unwrap());
    let mut saved = json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"https://api.openai.com/v1","model":"gpt-5.5-pro","api_mode":"RESPONSES"},"api_key":""});
    assert!(!provider_restore::restore(&state, &saved.to_string()).await);
    assert_eq!(read(&state, "/api/projects").await, json!([]));
    assert_eq!(read(&state, "/api/ai/config").await["configured"], false);
    saved["api_key"] = "fixture-key".into();
    assert!(provider_restore::restore(&state, &saved.to_string()).await);
    let before = read(&state, "/api/ai/config").await;
    assert_eq!(before["has_api_key"], true);
    assert!(!before.to_string().contains("fixture-key"));
    assert!(!provider_restore::restore(&state, "malformed JSON").await);
    assert_eq!(read(&state, "/api/ai/config").await, before);
}
