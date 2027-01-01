//! QA3 scenarios for DEF-012, DEF-013 and mocked AI handling (in-process; no network, no paid AI).
use crate::flow::*;
use crate::infra::*;
use serde_json::{Value, json};
use std::time::Instant;

async fn analyze(a: &Api, text: &str) -> (u16, Value) { a.call("POST", "requirements/analyze", json!({"text":text})).await }
fn issues(w: &Value) -> Vec<Value> { [arr(&w["missing_information"]), arr(&w["ambiguities"]), arr(&w["assumptions"])].concat() }
fn count(w: &Value) -> (usize, usize) { (arr(&w["requirements"]).len(), issues(w).len()) }

pub async fn def012(env: &Env) {
    let rec = &env.rec;
    let a = project(env, "QA3 DEF-012 — AI-invented numbers (mocked)", "DEF-012").await;
    env.set("req-ok");
    let t = Instant::now();
    let (s0, w0) = analyze(&a, BLE_INPUT).await;
    let base = count(&w0);
    rec.check("QA3-DEF012-01", "Mocked AI", 2, "DEF-012", "Valid mocked extraction is saved as unapproved drafts", "200; 4 drafts PENDING_REVIEW", s0 == 200 && base.0 == 4 && arr(&w0["requirements"]).iter().all(|r| r["review_status"] == "PENDING_REVIEW"), json!({"status":s0,"counts":base}), t);
    for (sc, id, title) in [
        ("req-invented-capacity", "02", "AI_INFERRED battery capacity 500 mAh"),
        ("req-invented-voltage", "03", "AI_INFERRED voltage 3.7 V"),
        ("req-invented-dimension", "04", "AI_INFERRED dimensions 40x30x10 mm"),
        ("req-invented-range", "05", "AI_INFERRED range 3.0–4.2 V"),
        ("req-invented-bound", "06", "AI_INFERRED minimum bound 24 h"),
    ] {
        let t = Instant::now();
        env.set(sc);
        // A distinct model configuration forces provider evaluation instead of the intentional pre-call cache.
        let probe=Api {app:env.router_with(sc),..a.clone()};
        let (st, v) = analyze(&probe, BLE_INPUT).await;
        let w = probe.get("requirements").await;
        rec.check(&format!("QA3-DEF012-{id}"), "Mocked AI", 2, "DEF-012", &format!("{title} rejected atomically"), "502 INVALID_EXTRACTION; counts unchanged", st == 502 && v["error"]["code"] == "INVALID_EXTRACTION" && count(&w) == base,
            json!({"status":st,"code":v["error"]["code"],"counts_after":count(&w),"counts_before":base}), t);
    }
    let t = Instant::now();
    env.set("req-bypass-user-stated");
    let a = project(env, "QA3 DEF-012 — bypass USER_STATED", "DEF-012").await;
    let (st, v) = analyze(&a, BLE_INPUT).await;
    let w = a.get("requirements").await;
    let saved = arr(&w["requirements"]).into_iter().find(|r| r["content"]["unit"] == "mAh");
    rec.rec("QA3-DEF012-07", "Mocked AI", 2, "DEF-012", "Unsupported number mislabelled USER_STATED with an excerpt that does not contain the number", "Mock returns origin USER_STATED, target 500 mAh, source_text='rechargeable BLE sensor' (present in input, no number)", "Rejected: the value is not supported by the user text",
        json!({"status":st,"code":v["error"]["code"],"saved_record":saved.as_ref().map(|r| json!({"id":r["id"],"origin":r["origin"],"target":r["content"]["target"],"unit":r["content"]["unit"],"source_text":r["source_text"],"review_status":r["review_status"]}))}),
        if st == 502 || saved.is_none() { "PASS" } else { "FAIL" }, t, "Validation only checks that source_text is an excerpt; it does not check that numeric targets appear in that excerpt.");
    let after_bypass = count(&a.get("requirements").await);
    let t = Instant::now();
    env.set("req-bypass-text-number");
    let a = project(env, "QA3 DEF-012 — bypass TEXT number", "DEF-012").await;
    let (st, v) = analyze(&a, BLE_INPUT).await;
    let w = a.get("requirements").await;
    let saved = arr(&w["requirements"]).into_iter().find(|r| r["content"]["target"]["value"] == "500 mAh");
    rec.rec("QA3-DEF012-08", "Mocked AI", 2, "DEF-012", "AI_INFERRED number encoded as TEXT target ('500 mAh', unit mAh)", "Mock returns AI_INFERRED TEXT target '500 mAh'", "Rejected or explicitly flagged unsupported numeric",
        json!({"status":st,"code":v["error"]["code"],"saved":saved.as_ref().map(|r| json!({"id":r["id"],"origin":r["origin"],"target":r["content"]["target"],"unit":r["content"]["unit"],"review_status":r["review_status"]}))}),
        if st == 502 || saved.is_none() { "PASS" } else { "FAIL" }, t, "Numeric guard matches only NUMBER/RANGE/DIMENSIONS targets and bounds.");
    let t = Instant::now();
    env.set("req-user-stated-500");
    let stated = "Design a rechargeable BLE sensor with a 500 mAh battery, temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.";
    let (st, w) = analyze(&a, stated).await;
    let ok = st == 200 && arr(&w["requirements"]).iter().any(|r| r["content"]["unit"] == "mAh" && r["origin"] == "USER_STATED" && r["source_text"] == "500 mAh battery");
    rec.check("QA3-DEF012-09", "Mocked AI", 2, "DEF-012", "User-stated 500 mAh with matching excerpt is accepted", "200; USER_STATED", ok, json!({"status":st}), t);
    let t = Instant::now();
    let (st, w) = a.call("POST", "requirements", json!({"content":{"category":"BATTERY","title":"Battery capacity (engineer)","description":"Engineer-entered constraint","requirement_type":"NUMERIC","target":{"kind":"NUMBER","value":500.0},"unit":"mAh","tolerance":null,"minimum":null,"maximum":null,"priority":"MANDATORY"}})).await;
    let r = arr(&w["requirements"]).last().cloned().unwrap_or(Value::Null);
    rec.check("QA3-DEF012-10", "Mocked AI", 2, "DEF-012", "Engineer manually entered 500 mAh is accepted as ENGINEER_ADDED", "201; origin ENGINEER_ADDED", st == 201 && r["origin"] == "ENGINEER_ADDED", json!({"status":st,"origin":r["origin"]}), t);
    let t = Instant::now();
    env.set("req-invented-capacity");
    let a = project(env, "QA3 DEF-012 — fresh invented probe", "DEF-012").await;
    let (st, _) = analyze(&a, BLE_INPUT).await;
    let w = a.get("requirements").await;
    let none_approved = arr(&w["requirements"]).iter().filter(|r| r["origin"] != "ENGINEER_ADDED").all(|r| r["review_status"] != "APPROVED");
    rec.check("QA3-DEF012-11", "Mocked AI", 2, "DEF-012", "No AI draft becomes an approved requirement without engineer action", "no APPROVED AI drafts", none_approved && st == 502, json!({"after_bypass_counts":after_bypass}), t);
    env.set("default");
}

pub async fn def013(env: &Env, db: &str) {
    let rec = &env.rec;
    let a = project(env, "QA3 DEF-013 — repeated analysis (mocked)", "DEF-013").await;
    env.set("req-ok");
    let t = Instant::now();
    let (_, w1) = analyze(&a, BLE_INPUT).await;
    let (_, w2) = analyze(&a, BLE_INPUT).await;
    let (_, w3) = analyze(&a, BLE_INPUT).await;
    rec.check("QA3-DEF013-01", "Mocked AI", 2, "DEF-013", "Same input/provider/model analysed three times reuses untouched drafts and open issues", "counts constant (4 drafts, 3 issues)", count(&w1) == count(&w2) && count(&w2) == count(&w3) && count(&w1) == (4, 3),
        json!({"run1":count(&w1),"run2":count(&w2),"run3":count(&w3)}), t);
    let fp_rows = {
        use sqlx::{Row, sqlite::SqlitePoolOptions};
        let pool = SqlitePoolOptions::new().max_connections(1).connect(db).await.unwrap();
        let rows = sqlx::query("SELECT analysis_id, fingerprint FROM requirement_analysis_fingerprints WHERE project_id=?").bind(&a.p).fetch_all(&pool).await.unwrap();
        let n_an: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM requirement_analyses WHERE project_id=?").bind(&a.p).fetch_one(&pool).await.unwrap();
        pool.close().await;
        json!({"fingerprints":rows.iter().map(|r| json!([r.get::<String,_>(0), r.get::<String,_>(1)[..16].to_string()])).collect::<Vec<_>>(),"analyses":n_an})
    };
    rec.check("QA3-DEF013-02", "Mocked AI", 2, "DEF-013", "Fingerprint persisted in migration-0014 table; one analysis row for repeated identical input", "1 analysis, 1 fingerprint", fp_rows["analyses"] == json!(1) && arr(&fp_rows["fingerprints"]).len() == 1, fp_rows.clone(), t);
    // Reuse path: is the provider still called, and is a different response silently discarded?
    let t = Instant::now();
    let calls_before = env.ai.log.lock().unwrap().len();
    env.set("req-variant");
    let (sv, wv) = analyze(&a, BLE_INPUT).await;
    let calls_after = env.ai.log.lock().unwrap().len();
    env.set("req-ok");
    rec.rec("QA3-DEF013-09", "Mocked AI", 2, "DEF-013", "Reuse path still issues a provider request and discards the new response", "Same input/model; mock returns a different (3-draft) extraction", "Cached analysis: no provider call",
        json!({"status":sv,"drafts_after":count(&wv),"provider_calls_made":calls_after - calls_before}), if calls_after==calls_before && sv==200 {"PASS"} else {"FAIL"}, t,
        "Deduplication happens after the provider call: repeated analysis still incurs provider cost; the new response is not persisted or reported.");
    // Concurrency
    let t = Instant::now();
    let (r1, r2, r3) = tokio::join!(analyze(&a, BLE_INPUT), analyze(&a, BLE_INPUT), analyze(&a, BLE_INPUT));
    let w = a.get("requirements").await;
    rec.check("QA3-DEF013-03", "Mocked AI", 2, "DEF-013", "Concurrent repeated analysis does not duplicate drafts", "4 drafts; extra requests busy or reused", count(&w).0 == 4,
        json!({"statuses":[r1.0,r2.0,r3.0],"codes":[r1.1["error"]["code"],r2.1["error"]["code"],r3.1["error"]["code"]],"counts":count(&w)}), t);
    // Changed input
    let t = Instant::now();
    let changed = format!("{BLE_INPUT} The enclosure is indoor-only.");
    let (_, wc) = analyze(&a, &changed).await;
    rec.check("QA3-DEF013-04", "Mocked AI", 2, "DEF-013", "Changed input creates a new analysis without duplicating unchanged records", "analysis history increases; unchanged draft count stays 4", arr(&wc["analyses"]).len()>arr(&w["analyses"]).len() && count(&wc).0==4, json!({"counts":count(&wc)}), t);
    // Changed model (same provider kind)
    let t = Instant::now();
    let a_model = Api { app: env.router_with("QA3-OTHER-MODEL"), ..a.clone() };
    let before = count(&a.get("requirements").await);
    let (_, wm) = analyze(&a_model, BLE_INPUT).await;
    rec.check("QA3-DEF013-05", "Mocked AI", 2, "DEF-013", "Changed model invokes provider and records analysis without duplicating unchanged records", "analysis history increases; records preserved", arr(&wm["analyses"]).len()>arr(&wc["analyses"]).len() && count(&wm).0==before.0, json!({"before":before,"after":count(&wm)}), t);
    // Edit one draft from the first analysis then re-run identical input.
    let t = Instant::now();
    let p2 = project(env, "QA3 DEF-013b — reviewed drafts", "DEF-013b").await;
    let (_, w) = analyze(&p2, BLE_INPUT).await;
    let r0 = arr(&w["requirements"])[0].clone();
    p2.ok("POST", &format!("requirements/{}/approve", s(&r0["id"])), json!({"expected_revision":r0["revision"]})).await;
    let (_, w_after) = analyze(&p2, BLE_INPUT).await;
    let titles: Vec<String> = arr(&w_after["requirements"]).iter().map(|r| s(&r["content"]["title"])).collect();
    let dup_pending = titles.iter().filter(|t| *t == "Temperature and humidity sensing").count();
    rec.rec("QA3-DEF013-06", "Mocked AI", 2, "DEF-013", "Approving one draft then re-analysing identical input", "Analyze; approve REQ-001 only; analyze same text again", "Approved record history retained; still-untouched pending drafts not duplicated",
        json!({"counts":count(&w_after),"titles":titles,"duplicate_untouched_drafts":dup_pending}), if dup_pending <= 1 { "PASS" } else { "FAIL" }, t,
        "Remediation reuses an analysis only if ALL its drafts are untouched and ALL issues OPEN; one review re-creates every pending draft and question.");
    // Rejected / deleted / edited each retain history.
    let t = Instant::now();
    let p3 = project(env, "QA3 DEF-013c — rejected/deleted", "DEF-013c").await;
    let (_, w) = analyze(&p3, BLE_INPUT).await;
    let rs = arr(&w["requirements"]);
    let (rej, _) = p3.call("POST", &format!("requirements/{}/reject", s(&rs[0]["id"])), json!({"expected_revision":rs[0]["revision"]})).await;
    let (del, _) = p3.call("DELETE", &format!("requirements/{}", s(&rs[1]["id"])), json!({"expected_revision":rs[1]["revision"]})).await;
    let mut c = rs[2]["content"].clone(); c["description"] = json!("QA3 engineer edit");
    let (edt, _) = p3.call("PATCH", &format!("requirements/{}", s(&rs[2]["id"])), json!({"content":c,"expected_revision":rs[2]["revision"]})).await;
    let (_, w2) = analyze(&p3, BLE_INPUT).await;
    let rejected_kept = arr(&w2["requirements"]).iter().any(|r| r["id"] == rs[0]["id"] && r["review_status"] == "REJECTED");
    let edited_kept = arr(&w2["requirements"]).iter().any(|r| r["id"] == rs[2]["id"] && r["content"]["description"] == "QA3 engineer edit");
    rec.check("QA3-DEF013-07", "Mocked AI", 2, "DEF-013", "Rejected/deleted/edited drafts retain history after re-analysis", "rejected and edited records still present", rej == 200 && del == 200 && edt == 200 && rejected_kept && edited_kept,
        json!({"reject":rej,"delete":del,"edit":edt,"counts_after":count(&w2),"rejected_kept":rejected_kept,"edited_kept":edited_kept}), t);
    // Missing-information / ambiguity duplicates after an issue is answered.
    let t = Instant::now();
    let p4 = project(env, "QA3 DEF-013d — answered question", "DEF-013d").await;
    let (_, w) = analyze(&p4, BLE_INPUT).await;
    let iss = issues(&w);
    let i0 = iss.iter().find(|i| i["kind"] == "MISSING_INFORMATION").cloned().unwrap_or(iss[0].clone());
    let (ist, iv) = p4.call("PATCH", &format!("requirement-issues/{}", s(&i0["id"])), json!({"status":"ANSWERED","answer":"QA3: capacity to be decided by engineer"})).await;
    let (_, w2) = analyze(&p4, BLE_INPUT).await;
    let q = s(&i0["question"]);
    let dupes = issues(&w2).iter().filter(|i| s(&i["question"]) == q).count();
    rec.rec("QA3-DEF013-08", "Mocked AI", 2, "DEF-013", "Repeated missing-information question after one issue is answered", "Answer one question; analyze same text", "Question not duplicated; answered history kept",
        json!({"answer_status":ist,"answer_body":iv,"same_question_count":dupes,"issues_after":issues(&w2).len(),"issues_before":iss.len()}), if ist >= 400 { "BLOCKED" } else if dupes <= 1 { "PASS" } else { "FAIL" }, t, "");
    env.set("default");
}

pub async fn mocked_ai(env: &Env) {
    let rec = &env.rec;
    let a = project(env, "QA3 Mocked AI error handling", "AI-MOCK").await;
    for (sc, id, title, code) in [
        ("bad-json", "01", "Invalid JSON structured output", "INVALID_EXTRACTION"),
        ("bad-schema", "02", "Schema-invalid structured output", "INVALID_EXTRACTION"),
        ("err-timeout", "03", "Provider timeout", "PROVIDER_TIMEOUT"),
        ("err-quota", "04", "Provider quota exhausted", "PROVIDER_INSUFFICIENT_QUOTA"),
        ("err-rate", "05", "Provider rate limited", "PROVIDER_RATE_LIMITED"),
        ("err-model", "06", "Unsupported model", "PROVIDER_UNSUPPORTED_MODEL"),
        ("err-auth", "07", "Authentication failure", "PROVIDER_AUTHENTICATION"),
    ] {
        let t = Instant::now();
        env.set(sc);
        let (st, v) = analyze(&a, BLE_INPUT).await;
        let w = a.get("requirements").await;
        rec.check(&format!("QA3-AI-{id}"), "Mocked AI", 2, "", &format!("{title}: categorized error, nothing saved"), &format!("{code}; 0 drafts"), v["error"]["code"] == code && arr(&w["requirements"]).is_empty(),
            json!({"status":st,"code":v["error"]["code"],"message":v["error"]["message"],"drafts":arr(&w["requirements"]).len()}), t);
    }
    env.set("default");
}
