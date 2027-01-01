//! QA3 harness infrastructure: logged API client, result recorder and deterministic mocks.
//! All engineering values produced here are SYNTHETIC SOFTWARE-TEST DATA, never manufacturer data.
use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use pcb_domain::VerificationState;
use pcb_server::{
    AppState, app,
    research::{
        ResearchRuntime,
        documents::{DocumentFetcher, FetchedDocument, TechnicalDocumentParser},
        policy::TrustedSourceRegistry,
        search::{SearchProvider, SearchResult},
    },
    store::ProjectStore,
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tower::ServiceExt;

pub type Shared<T> = Arc<Mutex<T>>;

#[derive(Clone)]
pub struct Recorder {
    pub results: Shared<Vec<Value>>,
    pub requests: Shared<Vec<Value>>,
}
impl Recorder {
    pub fn new() -> Self {
        Self { results: Arc::new(Mutex::new(vec![])), requests: Arc::new(Mutex::new(vec![])) }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn rec(
        &self,
        id: &str,
        category: &str,
        milestone: i64,
        defect: &str,
        title: &str,
        steps: &str,
        expected: &str,
        actual: Value,
        status: &str,
        started: Instant,
        notes: &str,
    ) {
        let first_api = self.requests.lock().unwrap().len();
        let line = json!({
            "test_id": id, "category": category, "milestone": milestone, "related_qa2_defect": defect,
            "title": title, "test_steps": steps, "expected_result": expected, "actual_result": actual,
            "status": status, "execution_type": "IN_PROCESS_API (real Axum router + file-backed SQLite)",
            "evidence": format!("QA3/backend/api_test_results.json (request seq <= {first_api})"),
            "execution_ms": started.elapsed().as_millis() as u64, "notes": notes,
            "recorded_at": now(),
        });
        println!("[{status}] {id} {title}");
        self.results.lock().unwrap().push(line);
    }
    pub fn check(
        &self,
        id: &str,
        category: &str,
        milestone: i64,
        defect: &str,
        title: &str,
        expected: &str,
        ok: bool,
        actual: Value,
        started: Instant,
    ) -> bool {
        self.rec(id, category, milestone, defect, title, "", expected, actual,
            if ok { "PASS" } else { "FAIL" }, started, "");
        ok
    }
}
pub fn now() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    format!("{}", t.as_secs())
}

#[derive(Clone)]
pub struct Api {
    pub app: Router,
    pub p: String,
    pub rec: Recorder,
    pub scenario: String,
}
impl Api {
    fn url(&self, path: &str) -> String {
        if path.starts_with('/') { path.to_string() } else { format!("/api/projects/{}/{}", self.p, path) }
    }
    pub async fn raw(&self, method: &str, path: &str, body: Option<Value>, headers: &[(&str, &str)]) -> (u16, Vec<u8>) {
        let started = Instant::now();
        let mut b = Request::builder().method(method).uri(self.url(path)).header("host", "127.0.0.1");
        let mut has_client = false;
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("x-pcb-client") { has_client = true; }
            b = b.header(*k, *v);
        }
        if !has_client { b = b.header("x-pcb-client", "desktop-v1"); }
        let req = match &body {
            Some(v) => b.header("content-type", "application/json").body(Body::from(v.to_string())).unwrap(),
            None => b.body(Body::empty()).unwrap(),
        };
        let r = self.app.clone().oneshot(req).await.unwrap();
        let status = r.status().as_u16();
        let bytes = to_bytes(r.into_body(), 128 * 1024 * 1024).await.unwrap().to_vec();
        let parsed: Option<Value> = serde_json::from_slice(&bytes).ok();
        let summary = |v: &Value| { let s = v.to_string(); if s.len() > 600 { format!("{}…", &s[..s.char_indices().take_while(|(i,_)| *i < 600).last().map(|(i,c)| i + c.len_utf8()).unwrap_or(0)]) } else { s } };
        let mut log = self.rec.requests.lock().unwrap();
        let seq = log.len() + 1;
        log.push(json!({
            "seq": seq, "scenario": self.scenario, "method": method, "path": self.url(path).replace(&self.p, "{project}"),
            "status": status, "ms": started.elapsed().as_millis() as u64,
            "request": body.as_ref().map(summary),
            "error_code": parsed.as_ref().and_then(|v| v["error"]["code"].as_str().map(str::to_owned)),
            "error_message": parsed.as_ref().and_then(|v| v["error"]["message"].as_str().map(str::to_owned)),
            "response_bytes": bytes.len(),
        }));
        (status, bytes)
    }
    pub async fn call(&self, method: &str, path: &str, body: Value) -> (u16, Value) {
        let body = if method == "GET" { None } else { Some(body) };
        let (s, b) = self.raw(method, path, body, &[]).await;
        (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }
    pub async fn get(&self, path: &str) -> Value {
        let (s, v) = self.call("GET", path, Value::Null).await;
        assert!(s == 200, "GET {path} -> {s}: {v}");
        v
    }
    pub async fn ok(&self, method: &str, path: &str, body: Value) -> Value {
        let (s, v) = self.call(method, path, body.clone()).await;
        assert!((200..300).contains(&s), "{method} {path} -> {s}: {v}\nbody={body}");
        v
    }
}

/// Deterministic in-process AI mock. Scenario is chosen by the harness, never by input content.
#[derive(Clone)]
pub struct QaAi {
    pub scenario: Shared<String>,
    pub log: Shared<Vec<Value>>,
}
fn resp(v: Value) -> Result<AiResponse, ProviderError> {
    Ok(AiResponse { text: v.to_string(), verification_state: VerificationState::Unverified })
}
pub fn text_req(category: &str, title: &str, excerpt: &str) -> Value {
    json!({"content":{"category":category,"title":title,"description":format!("{title}. No numeric target was stated."),"requirement_type":"TEXT","target":{"kind":"TEXT","value":title},"unit":null,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"},
        "origin":"USER_STATED","confidence":"HIGH","rationale":"Directly stated in the submitted text","source_text":excerpt,"assumptions":[],"dependencies":[]})
}
fn issue(category: &str, q: &str, reason: &str, src: &str) -> Value {
    json!({"category":category,"source_text":src,"question":q,"reason":reason,"importance":"HIGH"})
}
pub const BLE_INPUT: &str = "Design a rechargeable BLE sensor with temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.";
fn requirement_extraction(scenario: &str, prompt: &str) -> Value {
    let ex = |s: &str| if prompt.contains(s) { s.to_string() } else { String::new() };
    let mut reqs = vec![
        text_req("BLE", "Bluetooth Low Energy communication", &ex("rechargeable BLE sensor")),
        text_req("SENSOR", "Temperature and humidity sensing", &ex("temperature and humidity sensing")),
        text_req("BATTERY", "Single-cell Li-ion battery", &ex("a single-cell Li-ion battery")),
        text_req("CHARGING", "USB-C charging", &ex("USB-C charging")),
    ];
    let missing = vec![
        issue("BATTERY", "What battery capacity is required?", "Capacity was not stated and must not be invented.", ""),
        issue("POWER", "What runtime between charges is required?", "Runtime was not stated.", ""),
    ];
    let amb = vec![issue("SENSOR", "What accuracy defines acceptable temperature and humidity sensing?", "Accuracy is not quantified.", &ex("temperature and humidity sensing"))];
    let numeric = |target: Value, unit: Value, origin: &str, src: &str, ty: &str| json!({"content":{"category":"BATTERY","title":"QA3 numeric probe","description":"Numeric value introduced by the QA3 mock","requirement_type":ty,"target":target,"unit":unit,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"},"origin":origin,"confidence":"LOW","rationale":"QA3 mock probe","source_text":src,"assumptions":["Typical wearable size"],"dependencies":[]});
    match scenario {
        "req-invented-capacity" => reqs.push(numeric(json!({"kind":"NUMBER","value":500.0}), json!("mAh"), "AI_INFERRED", "", "NUMERIC")),
        "req-invented-voltage" => reqs.push(numeric(json!({"kind":"NUMBER","value":3.7}), json!("V"), "AI_INFERRED", "", "NUMERIC")),
        "req-invented-dimension" => { let mut r = numeric(json!({"kind":"DIMENSIONS","value":[40.0,30.0,10.0]}), json!("mm"), "AI_INFERRED", "", "DIMENSIONS"); r["content"]["category"] = json!("MECHANICAL"); reqs.push(r) }
        "req-invented-range" => reqs.push(numeric(json!({"kind":"RANGE","value":{"minimum":3.0,"maximum":4.2}}), json!("V"), "AI_INFERRED", "", "RANGE")),
        "req-invented-bound" => { let mut r = numeric(Value::Null, json!("h"), "AI_INFERRED", "", "DURATION"); r["content"]["minimum"] = json!(24.0); reqs.push(r) }
        "req-bypass-user-stated" => reqs.push(numeric(json!({"kind":"NUMBER","value":500.0}), json!("mAh"), "USER_STATED", &ex("rechargeable BLE sensor"), "NUMERIC")),
        "req-bypass-text-number" => reqs.push(numeric(json!({"kind":"TEXT","value":"500 mAh"}), json!("mAh"), "AI_INFERRED", "", "TEXT")),
        "req-user-stated-500" => reqs.push(numeric(json!({"kind":"NUMBER","value":500.0}), json!("mAh"), "USER_STATED", &ex("500 mAh battery"), "NUMERIC")),
        "req-variant" => reqs.truncate(3),
        _ => {}
    }
    json!({"requirements":reqs,"missing_information":missing,"ambiguities":amb,"assumptions":[],"conflicts":[],"summary":"QA3 MOCK extraction; numbers not stated are left for engineer input."})
}
fn evidence_extraction(scenario: &str, prompt: &str) -> Value {
    let ctx: Value = serde_json::from_str(prompt).unwrap_or(Value::Null);
    let reqs: Vec<(String, String)> = ctx["requirements"].as_array().map(|a| a.iter().map(|r| (r["id"].as_str().unwrap_or("").to_string(), r["title"].as_str().unwrap_or("").to_lowercase())).collect()).unwrap_or_default();
    let mut ev = vec![];
    for c in ctx["chunks"].as_array().cloned().unwrap_or_default() {
        let text = c["text"].as_str().unwrap_or("");
        let lower = text.to_lowercase();
        let quote: String = text.chars().take(500).collect();
        for (id, title) in &reqs {
            let hit = (title.contains("bluetooth") && lower.contains("bluetooth"))
                || (title.contains("temperature") && lower.contains("temperature"))
                || (title.contains("humidity") && lower.contains("humidity"))
                || (title.contains("usb-c") && lower.contains("usb-c"))
                || (title.contains("li-ion") && lower.contains("li-ion"))
                || (scenario == "ev-unrelated" && lower.contains("motor"));
            if hit && ev.len() < 20 {
                ev.push(json!({"requirement_ids":[id],"chunk_index":c["index"],"claim":format!("SYNTHETIC QA3 evidence for {title}"),"claim_type":if scenario=="ev-unrelated"{"CONTEXT"}else{"ARCHITECTURE"},"support_level":if scenario=="ev-unrelated"{"RELATED"}else{"PARTIALLY_SUPPORTS"},"extracted_value":null,"unit":null,"evidence_text":quote,"locator":c["locator"],"confidence":"MEDIUM"}));
                if scenario == "ev-unrelated" { break; }
            }
        }
    }
    let architectures = if scenario == "ev-reference" && !ev.is_empty() {
        json!([{"name":"SYNTHETIC QA3 BLE sensor reference pattern","description":"Synthetic reference pattern for QA3 software testing only","architecture_type":"MANUFACTURER_REFERENCE_DESIGN","evidence_indices":[0],"functional_blocks":["Bluetooth Low Energy wireless SoC"],"confidence":"LOW"}])
    } else { json!([]) };
    json!({"evidence_candidates":ev,"architectures":architectures,"unsupported":["Battery capacity and runtime are not established by this synthetic document"],"conflicts":[],"notes":"QA3 synthetic extraction"})
}
fn component_extraction(prompt: &str) -> Value {
    let ctx: Value = serde_json::from_str(prompt).unwrap_or(Value::Null);
    let part = ctx["requested_exact_part"].clone();
    let mpn = part["manufacturer_part_number"].as_str().unwrap_or("").to_string();
    let chunks = ctx["chunks"].as_array().cloned().unwrap_or_default();
    let Some(idc) = chunks.iter().find(|c| !mpn.is_empty() && c["text"].as_str().unwrap_or("").contains(&mpn)) else { return json!({"components":[]}) };
    let params: Vec<Value> = chunks.iter().filter(|c| c["text"].as_str().unwrap_or("").contains("Recommended operating supply voltage minimum 1.8 V and maximum 3.6 V")).map(|c| json!({"parameter":"SUPPLY_VOLTAGE","value":{"kind":"RANGE","minimum":1.8,"maximum":3.6},"unit":"V","conditions":{"basis":"RECOMMENDED_OPERATING","operating_mode":null,"supply_domain":null,"temperature":null,"supply_voltage":null,"sampling":"UNSPECIFIED","notes":""},"source_id":ctx["source"]["id"],"chunk_index":c["index"],"excerpt":c["text"],"locator":c["locator"],"rationale":"SYNTHETIC QA3 parsed test data; no real product evidence"})).collect();
    let mut component = json!({});
    for k in ["manufacturer","manufacturer_part_number","description","category","package","mounting_type"] { component[k] = part.get(k).cloned().unwrap_or(Value::Null); }
    component["product_url"] = Value::Null; component["datasheet_url"] = Value::Null;
    json!({"components":[{"component":component,"chunk_index":idc["index"],"excerpt":idc["text"],"parameters":params}]})
}
#[async_trait]
impl AiProvider for QaAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> { Err(ProviderError::Unsupported) }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest { connected: true, message: "QA3 in-process mock" })
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let scenario = self.scenario.lock().unwrap().clone();
        let props = &r.schema["properties"];
        let kind = if props.get("missing_information").is_some() { "requirements" }
            else if props.get("evidence_candidates").is_some() { "evidence" }
            else if props.get("recommended_component_ids").is_some() { "component_recommendation" }
            else if props.get("components").is_some() { "component_extraction" }
            else { "other" };
        self.log.lock().unwrap().push(json!({"scenario":scenario,"kind":kind,"prompt_chars":r.prompt.len(),"system_prompt_untrusted_notice":r.system_prompt.contains("untrusted")}));
        match scenario.as_str() {
            "err-timeout" => return Err(ProviderError::Timeout),
            "err-quota" => return Err(ProviderError::InsufficientQuota),
            "err-rate" => return Err(ProviderError::RateLimited),
            "err-model" => return Err(ProviderError::UnsupportedModel),
            "err-auth" => return Err(ProviderError::Authentication),
            "bad-json" => return Ok(AiResponse { text: "QA3 not json {".into(), verification_state: VerificationState::Unverified }),
            "bad-schema" => return resp(json!({"requirements":[{"title":"missing fields"}]})),
            _ => {}
        }
        match kind {
            "requirements" => resp(requirement_extraction(&scenario, r.prompt)),
            "evidence" => resp(evidence_extraction(&scenario, r.prompt)),
            "component_extraction" => resp(component_extraction(r.prompt)),
            "component_recommendation" => {
                let ctx: Value = serde_json::from_str(r.prompt).unwrap_or(Value::Null);
                resp(json!({"functional_block_id":ctx["functional_block_id"],"recommended_component_ids":[],"rationale":"QA3 mock: evidence insufficient; no candidate represented as suitable","strengths":[],"weaknesses":[],"risks":["Synthetic fixture only"],"missing_information":["Exact operating conditions"],"evidence_ids":[]}))
            }
            _ => Err(ProviderError::Unsupported),
        }
    }
}

/// Synthetic document fetcher. Content is explicitly labelled synthetic QA3 test data.
pub struct QaFetcher { pub hold: Arc<tokio::sync::Notify>, pub held: Shared<bool> }
#[async_trait]
impl DocumentFetcher for QaFetcher {
    async fn fetch(&self, url: &str, _: usize) -> Result<FetchedDocument, String> {
        if url.contains("held") && *self.held.lock().unwrap() {
            self.hold.notified().await;
        }
        if url.contains("failure") { return Err("Synthetic QA3 fetch failure".into()); }
        let html = if url.contains("qa3-ble-reference") {
            "<html><head><title>SYNTHETIC QA3 BLE sensor reference design</title></head><body><h1>SYNTHETIC QA3 BLE sensor reference design</h1><p>This synthetic QA3 reference design describes a Bluetooth Low Energy wireless SoC subsystem with an integrated radio and a PCB antenna feed.</p><p>The reference design includes a temperature and humidity sensor connected to the SoC over I2C.</p><p>A single-cell Li-ion charger subsystem charges the cell from a USB-C receptacle.</p></body></html>".to_string()
        } else if url.contains("qa3-unrelated") {
            "<html><head><title>SYNTHETIC QA3 unrelated application note</title></head><body><p>This synthetic QA3 application note describes a brushed DC motor driver; it is unrelated to the BLE sensor.</p></body></html>".to_string()
        } else {
            let mpn = ["QA3-BLESOC-R1", "QA3-CHG-R1", "QA3-THS-R1", "QA3-LDO-R1"].into_iter().find(|m| url.to_lowercase().contains(&m.to_lowercase())).unwrap_or("QA3-UNLISTED");
            format!("<html><head><title>SYNTHETIC QA3 component documentation</title></head><body><p>Texas Instruments {mpn} exact orderable synthetic QA3 fixture.</p><p>Recommended operating supply voltage minimum 1.8 V and maximum 3.6 V.</p></body></html>")
        };
        Ok(FetchedDocument { canonical_url: url.into(), mime: "text/html".into(), bytes: html.into_bytes() })
    }
}
pub struct NoSearch;
#[async_trait]
impl SearchProvider for NoSearch {
    fn name(&self) -> &str { "QA3_NO_SEARCH" }
    async fn search(&self, _: &pcb_domain::research::ResearchQuery, _: usize) -> Result<Vec<SearchResult>, String> { Ok(vec![]) }
}

pub struct Env {
    pub store: ProjectStore,
    pub ai: QaAi,
    pub hold: Arc<tokio::sync::Notify>,
    pub held: Shared<bool>,
    pub rec: Recorder,
}
impl Env {
    pub async fn open(url: &str, rec: Recorder) -> Self {
        let store = ProjectStore::connect(url).await.unwrap();
        Self { store, ai: QaAi { scenario: Arc::new(Mutex::new("default".into())), log: Arc::new(Mutex::new(vec![])) }, hold: Arc::new(tokio::sync::Notify::new()), held: Arc::new(Mutex::new(false)), rec }
    }
    pub fn router_with(&self, model: &str) -> Router {
        let state = AppState::with_provider(
            self.store.clone(),
            ProviderConfig { provider: ProviderKind::OpenAiCompatible, base_url: "http://127.0.0.1:1/v1".into(), model: model.into(), structured_output: Default::default() },
            Arc::new(self.ai.clone()),
        );
        app(state.with_research(ResearchRuntime::new(
            Arc::new(NoSearch),
            Arc::new(QaFetcher { hold: self.hold.clone(), held: self.held.clone() }),
            Arc::new(TechnicalDocumentParser),
            TrustedSourceRegistry::default(),
            Default::default(),
        )))
    }
    pub fn api(&self, p: &str, scenario: &str) -> Api {
        Api { app: self.router_with("QA3-INPROCESS-MOCK"), p: p.into(), rec: self.rec.clone(), scenario: scenario.into() }
    }
    pub fn set(&self, scenario: &str) { *self.ai.scenario.lock().unwrap() = scenario.into(); }
}
