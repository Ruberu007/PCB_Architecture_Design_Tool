#[path = "support/temp_database.rs"]
#[allow(dead_code)]
mod temp_database;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use pcb_server::{AppState, app, store::ProjectStore};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn application() -> Router {
    app(AppState::new(
        ProjectStore::connect("sqlite::memory:").await.unwrap(),
    ))
}

async fn request(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:3030")
        .header("x-pcb-client", "desktop-v1")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1_048_576).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn project_round_trip_and_validation() {
    let app = application().await;
    let input = json!({"name":" Tracker ","description":"Prototype","natural_language_requirements":"Battery powered"});
    let (status, created) = request(&app, "POST", "/api/projects", input.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["name"], "Tracker");
    assert_eq!(created["verification_state"], "UNVERIFIED");
    let path = format!("/api/projects/{}", created["id"].as_str().unwrap());
    assert_eq!(request(&app, "GET", &path, Value::Null).await.1, created);
    let (_, list) = request(&app, "GET", "/api/projects", Value::Null).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    let mut forged = input;
    forged["verification_state"] = "VERIFIED".into();
    assert_eq!(
        request(&app, "POST", "/api/projects", forged).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        request(&app, "GET", "/api/projects/invalid", Value::Null)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "GET",
            &format!("/api/projects/{}", uuid::Uuid::new_v4()),
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn configuration_is_write_only_and_failed_updates_are_atomic() {
    let app = application().await;
    assert_eq!(
        request(&app, "POST", "/api/ai/test", json!({})).await.0,
        StatusCode::CONFLICT
    );
    let input = json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"http://127.0.0.1:11434/v1","model":"test-model"},"api_key":"private-test-credential"});
    let (status, response) = request(&app, "PUT", "/api/ai/config", input.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["has_api_key"], true);
    assert!(!response.to_string().contains("private-test-credential"));
    let (_, stored) = request(&app, "GET", "/api/ai/config", Value::Null).await;
    assert_eq!(stored, response);
    let mut invalid = input.clone();
    invalid["config"]["provider"] = "CUSTOM".into();
    assert_eq!(
        request(&app, "PUT", "/api/ai/config", invalid).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(&app, "GET", "/api/ai/config", Value::Null).await.1,
        stored
    );
    let mut clear = input;
    clear["api_key"] = "".into();
    assert_eq!(
        request(&app, "PUT", "/api/ai/config", clear).await.1["has_api_key"],
        false
    );
}

#[tokio::test]
async fn blank_key_cannot_replace_saved_generic_openai_credentials() {
    let app = application().await;
    let mut input = json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"https://api.openai.com/v1","model":"gpt-5.5-pro","api_mode":"RESPONSES"},"api_key":"fixture-key"});
    let (status, saved) = request(&app, "PUT", "/api/ai/config", input.clone()).await;
    assert_eq!(status, StatusCode::OK);
    for blank in ["", "   "] {
        input["api_key"] = blank.into();
        let (status, error) = request(&app, "PUT", "/api/ai/config", input.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(error.to_string().contains("re-enter"));
        assert_eq!(
            request(&app, "GET", "/api/ai/config", Value::Null).await.1,
            saved
        );
    }
}

#[tokio::test]
async fn malformed_config_errors_do_not_echo_credentials() {
    let app = application().await;
    let (status, response) = request(&app, "PUT", "/api/ai/config", json!({
        "config":{"provider":"private-test-credential","model":"test","base_url":"https://example.com"},
        "api_key":"private-test-credential"
    })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!response.to_string().contains("private-test-credential"));
}

#[tokio::test]
async fn rejects_untrusted_origins_hosts_and_simple_browser_requests() {
    let app = application().await;
    for (host, origin, client) in [
        ("evil.example:3030", "http://localhost:5173", "desktop-v1"),
        ("127.0.0.1:3030", "https://evil.example", "desktop-v1"),
        ("127.0.0.1:3030", "http://localhost:5173", ""),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/ai/config")
                    .header("host", host)
                    .header("origin", origin)
                    .header("x-pcb-client", client)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
    let response = app
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/api/projects")
                .header("host", "127.0.0.1:3030")
                .header("origin", "http://localhost:5173")
                .header("access-control-request-method", "POST")
                .header(
                    "access-control-request-headers",
                    "content-type,x-pcb-client",
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://localhost:5173"
    );
}

#[tokio::test]
async fn sqlite_projects_survive_reopening() {
    let path = std::env::temp_dir().join(format!("pcb-test-{}.db", uuid::Uuid::new_v4()));
    let url = format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"));
    let project = pcb_domain::Project::new(pcb_domain::CreateProject {
        name: "Persistence".into(),
        description: String::new(),
        natural_language_requirements: "Keep requirements".into(),
    })
    .unwrap();
    {
        let store = ProjectStore::connect(&url).await.unwrap();
        store.insert(&project).await.unwrap();
    }
    let store = ProjectStore::connect(&url).await.unwrap();
    assert_eq!(
        store
            .get(project.id)
            .await
            .unwrap()
            .unwrap()
            .natural_language_requirements,
        "Keep requirements"
    );
    drop(store);
    temp_database::remove(path).await;
}

#[tokio::test]
async fn project_identity_edit_preserves_artifacts_and_rejects_stale_writes() {
    let app = application().await;
    let input = json!({"name":"Original","description":"Before","natural_language_requirements":"Battery powered"});
    let (_, first) = request(&app, "POST", "/api/projects", input.clone()).await;
    let (_, other) = request(&app, "POST", "/api/projects", input).await;
    let path = format!("/api/projects/{}", first["id"].as_str().unwrap());
    let edit = json!({"name":" Renamed ","description":" After ","expected_revision":0});
    let (status, updated) = request(&app, "PATCH", &path, edit.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["id"], first["id"]);
    assert_eq!(
        updated["natural_language_requirements"],
        first["natural_language_requirements"]
    );
    assert_eq!(updated["verification_state"], first["verification_state"]);
    assert_eq!(updated["name"], "Renamed");
    assert_eq!(updated["identity_revision"], 1);
    assert!(updated["updated_at"].is_string());
    assert_eq!(
        request(&app, "PATCH", &path, edit).await.0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &app,
            "PATCH",
            &path,
            json!({"name":" ","description":"","expected_revision":1})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(request(&app,"PATCH",&path,json!({"name":"x","description":"","expected_revision":1,"verification_state":"VERIFIED"})).await.0,StatusCode::UNPROCESSABLE_ENTITY);
    let other_path = format!("/api/projects/{}", other["id"].as_str().unwrap());
    assert_eq!(
        request(&app, "GET", &other_path, Value::Null).await.1,
        other
    );
    assert_eq!(request(&app, "GET", &path, Value::Null).await.1, updated);
    assert_eq!(
        request(&app, "GET", "/api/ai/usage", Value::Null).await.1,
        Value::Null
    );
}

#[tokio::test]
async fn saved_key_is_kept_only_on_request_for_the_same_provider_and_address() {
    let app = application().await;
    let body = |provider: &str, url: &str, model: &str, key: &str, keep: bool| json!({"config":{"provider":provider,"base_url":url,"model":model},"api_key":key,"keep_api_key":keep});
    let local = "http://127.0.0.1:11434/v1";
    let put = |value: Value| request(&app, "PUT", "/api/ai/config", value);
    // Nothing is stored yet, so there is no key to keep.
    assert_eq!(
        put(body("OPENAI_COMPATIBLE", local, "a", "", true)).await.0,
        StatusCode::BAD_REQUEST
    );
    put(body("OPENAI_COMPATIBLE", local, "a", "private-key", false)).await;
    let (status, view) = put(body("OPENAI_COMPATIBLE", local, "b", "", true)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view["has_api_key"], true);
    assert_eq!(view["config"]["model"], "b");
    assert!(!view.to_string().contains("private-key"));
    for changed in [
        body("OPENAI_COMPATIBLE", "http://127.0.0.1:9/v1", "b", "", true),
        body("OLLAMA", local, "b", "", true),
    ] {
        let (status, error) = put(changed).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(
            error["error"]["message"]
                .as_str()
                .unwrap()
                .contains("API key again")
        );
    }
    let (_, view) = request(&app, "GET", "/api/ai/config", Value::Null).await;
    assert_eq!(view["config"]["model"], "b");
    let (_, view) = put(body("OPENAI_COMPATIBLE", local, "b", "", false)).await;
    assert_eq!(view["has_api_key"], false);
}

#[tokio::test]
async fn project_text_is_saved_in_place_without_touching_requirements() {
    let app = application().await;
    let (_, project) = request(
        &app,
        "POST",
        "/api/projects",
        json!({"name":"P","description":"","natural_language_requirements":"First text"}),
    )
    .await;
    let path = format!("/api/projects/{}", project["id"].as_str().unwrap());
    let before = request(&app, "GET", &format!("{path}/requirements"), Value::Null)
        .await
        .1;
    let edit = json!({"name":"P","description":"","natural_language_requirements":" Second text ","expected_revision":0});
    let (status, updated) = request(&app, "PATCH", &path, edit.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["id"], project["id"]);
    assert_eq!(updated["natural_language_requirements"], "Second text");
    assert_eq!(updated["identity_revision"], 1);
    // A second tab with the old revision cannot overwrite the newer text.
    assert_eq!(
        request(&app, "PATCH", &path, edit).await.0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(&app, "PATCH", &path, json!({"name":"P","description":"","natural_language_requirements":"  ","expected_revision":1})).await.0,
        StatusCode::BAD_REQUEST
    );
    // Leaving the text out keeps it.
    let (_, renamed) = request(
        &app,
        "PATCH",
        &path,
        json!({"name":"Q","description":"","expected_revision":1}),
    )
    .await;
    assert_eq!(renamed["natural_language_requirements"], "Second text");
    assert_eq!(
        request(&app, "GET", "/api/projects", Value::Null)
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        request(&app, "GET", &format!("{path}/requirements"), Value::Null)
            .await
            .1,
        before
    );
}

#[tokio::test]
async fn desktop_persistence_failure_leaves_provider_unconfigured_and_hides_secrets() {
    struct Failing;
    impl pcb_server::CredentialPersistence for Failing {
        fn save(&self, _: &ai_providers::ProviderConfig, _: &str) -> Result<(), &'static str> {
            Err("private credential implementation details")
        }
    }
    let state = AppState::new(ProjectStore::connect("sqlite::memory:").await.unwrap())
        .with_credentials(std::sync::Arc::new(Failing));
    let app = app(state);
    let (status, response)=request(&app,"PUT","/api/ai/config",json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"http://127.0.0.1:11434/v1","model":"test-model"},"api_key":"private-test-credential"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!response.to_string().contains("private"));
    let (_, config) = request(&app, "GET", "/api/ai/config", Value::Null).await;
    assert_eq!(config["configured"], false);
    assert_eq!(config["has_api_key"], false);
}

#[tokio::test]
async fn removing_provider_clears_only_configuration_and_keeps_projects() {
    let app = application().await;
    let (_,project)=request(&app,"POST","/api/projects",json!({"name":"Kept project","description":"","natural_language_requirements":"Manual work"})).await;
    assert!(project["id"].is_string());
    let (status,_)=request(&app,"PUT","/api/ai/config",json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"http://127.0.0.1:11434/v1","model":"test-model"},"api_key":"private-test-credential"})).await;
    assert_eq!(status, StatusCode::OK);
    let (status, config) = request(&app, "DELETE", "/api/ai/config", Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(config["configured"], false);
    assert_eq!(config["has_api_key"], false);
    assert_eq!(
        request(&app, "GET", "/api/projects", Value::Null)
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn provider_probe_returns_exact_url_status_and_redacted_body_separately_from_catalog() {
    use axum::{
        Json,
        routing::{get, post},
    };
    let upstream = Router::new()
        .route("/gateway/v1/models", get(|| async { Json(json!({"data":[{"id":"gpt-5.5-pro"}]})) }))
        .route("/gateway/v1/responses", post(|| async { (StatusCode::NOT_FOUND, r#"{"error":{"code":"model_not_found","message":"Use Responses. fixture\u002dprobe-key"}}"#) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/gateway/v1", listener.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let app = application().await;
    let (status, _) = request(&app, "PUT", "/api/ai/config", json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":base,"model":"gpt-5.5-pro","api_mode":"RESPONSES"},"api_key":"fixture-probe-key"})).await;
    assert_eq!(status, StatusCode::OK);
    let (status, catalog) = request(&app, "POST", "/api/ai/test", json!({"kind":"MODELS"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(catalog["model_available"], true);
    assert_eq!(catalog["request_url"], format!("{base}/models"));
    let (status, test) = request(&app, "POST", "/api/ai/test", json!({"kind":"TEXT"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(test["connected"], false);
    assert_eq!(test["status_code"], 404);
    assert_eq!(test["request_url"], format!("{base}/responses"));
    assert_eq!(test["method"], "POST");
    assert!(
        test["response_body"]
            .as_str()
            .unwrap()
            .contains("Use Responses")
    );
    assert!(!test.to_string().contains("fixture-probe-key"));
    assert!(test.to_string().contains("[REDACTED]"));
    assert_eq!(
        request(&app, "POST", "/api/ai/test", json!({"kind":"INVALID"}))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    task.abort();
}
