use super::*;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use tower::ServiceExt;
async fn dw(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "diagrams", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn dm(f: &Fixture, path: &str, input: Value, revision: Option<i64>) -> (StatusCode, Value) {
    let w = dw(f).await;
    call(f,"POST",path,json!({"actor":"Synthetic architecture engineer","expected_fingerprint":w["fingerprint"],"expected_revision":revision,"input":input})).await
}
async fn ready_diagrams() -> Fixture {
    ready_diagrams_at("sqlite::memory:").await
}
async fn ready_diagrams_at(url: &str) -> Fixture {
    let f = traceability_ready_at(url).await;
    let w = tw(&f).await;
    for issue in w["assessment"]["issues"].as_array().unwrap() {
        let(s,v)=tm(&f,"issues/review",json!({"issue_id":issue["id"],"status":"ACCEPTED_RISK","rationale":"Synthetic architecture fixture; incomplete evidence remains explicit","known_risk":"No production or electrical validation","corrective_action":"Validate before schematic development"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let(s,v)=tm(&f,"approve",json!({"rationale":"Synthetic approved traceability with retained risks","acknowledged":true}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    f
}
async fn binary(f: &Fixture, path: &str) -> (StatusCode, Vec<u8>) {
    let r = f
        .app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/projects/{}/{path}", f.p))
                .header("host", "127.0.0.1")
                .header("X-PCB-Client", "desktop-v1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    (
        r.status(),
        to_bytes(r.into_body(), 64 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
}
#[tokio::test]
async fn diagrams_generate_layout_review_freeze_and_inspect_exports() {
    let f = ready_diagrams().await;
    assert_eq!(dw(&f).await["prerequisite_met"], true);
    let mut ids = vec![];
    for kind in [
        "SYSTEM_OVERVIEW",
        "FUNCTIONAL_ARCHITECTURE",
        "COMPONENT_ARCHITECTURE",
        "POWER_DISTRIBUTION",
        "INTERFACE_ARCHITECTURE",
    ] {
        let (s, d) = dm(
            &f,
            "diagrams/generate",
            json!({"diagram_type":kind,"diagram_id":null}),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{d}");
        let id = d["id"].as_str().unwrap().to_owned();
        assert!(!d["nodes"].as_array().unwrap().is_empty());
        let (s, v) = call(&f, "POST", &format!("diagrams/{id}/validate"), Value::Null).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["status"], "VALID", "{v}");
        let input = json!({"decision":"ACCEPT_WITH_EXCEPTIONS","rationale":"Reviewed synthetic architecture and explicit unverified findings","acknowledge_boundaries":true});
        assert_eq!(
            dm(
                &f,
                &format!("diagrams/{id}/approve"),
                input.clone(),
                Some(1)
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            dm(&f, &format!("diagrams/{id}/review"), input.clone(), Some(1))
                .await
                .0,
            StatusCode::OK
        );
        let (s, v) = dm(&f, &format!("diagrams/{id}/approve"), input, Some(1)).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        ids.push(id);
    }
    let input = json!({"decision":"ACCEPT_WITH_EXCEPTIONS","rationale":"Synthetic final architecture; not verified hardware","acknowledge_boundaries":true});
    let first = &ids[0];
    let rejected = json!({"decision":"REQUEST_CHANGES","rationale":"Later presentation review invalidates this approval for finalization","acknowledge_boundaries":true});
    assert_eq!(
        dm(&f, &format!("diagrams/{first}/review"), rejected, Some(1))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(
        dm(&f, "architecture/finalize", input.clone(), None).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        dm(
            &f,
            &format!("diagrams/{first}/review"),
            input.clone(),
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        dm(
            &f,
            &format!("diagrams/{first}/approve"),
            input.clone(),
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    let (s, b) = dm(&f, "architecture/finalize", input, None).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(b["approval_status"], "APPROVED_WITH_EXCEPTIONS");
    let (s, p) = dm(&f, "engineering-package/generate", json!({}), None).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    let pid = p["id"].as_str().unwrap();
    for _ in 0..200 {
        let (_, state) = call(
            &f,
            "GET",
            &format!("engineering-package/{pid}"),
            Value::Null,
        )
        .await;
        if state["generation_status"] == "COMPLETED" {
            break;
        }
        assert_ne!(state["generation_status"], "FAILED", "{state}");
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let (s, zip) = binary(
        &f,
        &format!("engineering-package/{pid}/download?format=zip"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&zip)).unwrap();
    let manifest: Value = serde_json::from_reader(
        archive
            .by_name("PCB_Architect_AI_Project/manifest.json")
            .unwrap(),
    )
    .unwrap();
    use sha2::{Digest, Sha256};
    use std::io::Read;
    for file in manifest["files"].as_array().unwrap() {
        let mut bytes = vec![];
        archive
            .by_name(&format!(
                "PCB_Architect_AI_Project/{}",
                file["path"].as_str().unwrap()
            ))
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        assert_eq!(file["sha256"], format!("{:x}", Sha256::digest(&bytes)));
        assert!(!bytes.is_empty());
    }
    let (s, pdf) = binary(
        &f,
        &format!("engineering-package/{pid}/download?format=pdf"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(pdf.starts_with(b"%PDF-"));
    let text = pdf_extract::extract_text_from_mem(&pdf).unwrap();
    assert!(text.contains("ENGINEERING APPROVAL"));
    assert!(text.contains("NOT_VERIFIED"));
    let id = &ids[0];
    for (format, signature) in [
        ("svg", b"<svg".as_slice()),
        ("png", b"\x89PNG\r\n\x1a\n".as_slice()),
        ("json", b"{".as_slice()),
        ("csv", b"node_id".as_slice()),
    ] {
        let (s, bytes) = binary(&f, &format!("diagrams/{id}/export?format={format}")).await;
        assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&bytes));
        assert!(bytes.starts_with(signature));
        if format == "svg" {
            assert!(!String::from_utf8_lossy(&bytes).contains("<script"));
        }
        if std::env::var("PCB_M12_PROOF").is_ok() {
            std::fs::create_dir_all("/private/tmp/pcb-m12-proof").unwrap();
            std::fs::write(
                format!("/private/tmp/pcb-m12-proof/system_overview.{format}"),
                bytes,
            )
            .unwrap();
        }
    }
    if std::env::var("PCB_M12_PROOF").is_ok() {
        std::fs::write(
            "/private/tmp/pcb-m12-proof/engineering_architecture.pdf",
            pdf,
        )
        .unwrap();
        std::fs::write("/private/tmp/pcb-m12-proof/package.zip", zip).unwrap();
    }
    // Saving layout appends a revision; frozen baseline remains unchanged.
    let (_, d) = call(&f, "GET", &format!("diagrams/{id}"), Value::Null).await;
    let mut l = d["diagram"]["layout"].clone();
    let first = l["positions"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    l["positions"][&first]["x"] = json!(-90.0);
    let w = dw(&f).await;
    let(s,out)=call(&f,"PATCH",&format!("diagrams/{id}/layout"),json!({"actor":"Test engineer","input":l,"expected_fingerprint":w["fingerprint"],"expected_revision":1})).await;
    assert_eq!(s, StatusCode::OK, "{out}");
    assert_eq!(out["revision"], 2);
    let (s, out) = dm(
        &f,
        "diagrams/generate",
        json!({"diagram_type":"SYSTEM_OVERVIEW","diagram_id":id}),
        Some(2),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    assert_eq!(out["layout"]["positions"][&first]["x"], -90.0);
    let (_, history) = call(&f, "GET", &format!("diagrams/{id}/history"), Value::Null).await;
    assert_eq!(history["revisions"].as_array().unwrap().len(), 3);
    let (s, again) = binary(
        &f,
        &format!("engineering-package/{pid}/download?format=pdf"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(again.starts_with(b"%PDF-"));
    let(s,v)=vm(&f,"assumptions",json!({"requirement_ids":["REQ-001"],"description":"Changed upstream engineering assumption","source":"Synthetic test","impact":"Reassess diagram references","accepted":false}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = dw(&f).await;
    assert!(
        w["diagrams"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["lifecycle_status"] == "STALE")
    );
    assert_eq!(w["final_baselines"][0]["approval_status"], "STALE");
}
#[tokio::test]
async fn diagram_isolation_revision_guards_and_bad_exports() {
    let f = ready_diagrams().await;
    let (s, d) = dm(
        &f,
        "diagrams/generate",
        json!({"diagram_type":"SYSTEM_OVERVIEW","diagram_id":null}),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = d["id"].as_str().unwrap();
    let (other, _) = binary(&f, &format!("diagrams/{id}/export?format=exe")).await;
    assert_eq!(other, StatusCode::BAD_REQUEST);
    let req = Request::builder()
        .uri(format!(
            "/api/projects/{}/diagrams/{id}",
            uuid::Uuid::new_v4()
        ))
        .header("host", "127.0.0.1")
        .header("X-PCB-Client", "desktop-v1")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        f.app.clone().oneshot(req).await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
    let(s,_)=call(&f,"POST","diagrams/generate",json!({"actor":"Engineer","expected_fingerprint":"stale","input":{"diagram_type":"POWER_DISTRIBUTION","diagram_id":null}})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(dm(&f,&format!("diagrams/{id}/review"),json!({"decision":"APPROVE","rationale":"Explicit review","acknowledge_boundaries":true}),Some(99)).await.0,StatusCode::BAD_REQUEST);
}

#[tokio::test]
#[ignore = "Runs disposable Milestone 12 API on 3142 for frontend acceptance"]
async fn serve_diagram_fixture() {
    if std::env::var("PCB_DIAGRAM_FIXTURE").is_err() {
        return;
    }
    // A file, because an in-memory database is lost when a browser cancels a request and the
    // only connection closes.
    let file = std::env::temp_dir().join(format!("pcb-m12-fixture-{}.db", uuid::Uuid::new_v4()));
    let f = ready_diagrams_at(&format!("sqlite://{}?mode=rwc", file.display())).await;
    println!(
        "MILESTONE 12 SYNTHETIC PROJECT {} API http://127.0.0.1:3142",
        f.p
    );
    std::fs::write(
        "/private/tmp/pcb-m12-fixture.json",
        json!({"project_id":f.p,"api":"http://127.0.0.1:3142"}).to_string(),
    )
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3142")
        .await
        .unwrap();
    axum::serve(listener, f.app).await.unwrap();
}

#[tokio::test]
async fn presentation_ai_is_schema_checked_and_never_approves() {
    let f = ready_diagrams().await;
    let (_, d) = dm(
        &f,
        "diagrams/generate",
        json!({"diagram_type":"SYSTEM_OVERVIEW","diagram_id":null}),
        None,
    )
    .await;
    let id = d["id"].as_str().unwrap();
    let before = dw(&f).await;
    for mode in 0..=7 {
        f.mode.store(mode, Ordering::SeqCst);
        let (s, v) = dm(
            &f,
            &format!("diagrams/{id}/presentation-ai"),
            json!({}),
            Some(1),
        )
        .await;
        if mode == 0 {
            assert_eq!(s, StatusCode::OK, "{v}");
            assert_eq!(v["status"], "ADVISORY_REQUIRES_HUMAN_REVIEW");
        } else {
            assert_ne!(s, StatusCode::OK, "{v}");
        }
    }
    let after = dw(&f).await;
    assert_eq!(before["diagrams"], after["diagrams"]);
    assert_eq!(before["reviews"], after["reviews"]);
    assert_eq!(before["final_baselines"], after["final_baselines"]);
}
