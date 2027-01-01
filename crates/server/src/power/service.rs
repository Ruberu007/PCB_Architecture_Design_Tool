use super::*;
use crate::functional::{service::FunctionalBlockService, store as fs};
use pcb_domain::{functional::FunctionalWorkspace, requirements::EngineeringValue};
use sha2::{Digest, Sha256};
use sqlx::{Row, SqliteConnection};

pub fn now() -> String {
    format!(
        "{} s since Unix epoch UTC",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_secs()
    )
}
pub fn bad(s: impl Into<String>) -> ApiError {
    ApiError::bad_request(s)
}
fn decode<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, ApiError> {
    serde_json::from_str(s).map_err(|_| bad("Invalid stored power record"))
}
fn encoded<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("typed power data")
}
fn prerequisite(w: &FunctionalWorkspace) -> Result<&pcb_domain::functional::Baseline, ApiError> {
    if !w.selection_current {
        return Err(bad(
            "Select a current architecture in Architecture Comparison first",
        ));
    }
    w.baselines
        .iter()
        .find(|b| b.status == "CURRENT")
        .ok_or_else(|| bad("Approve a current functional architecture baseline first"))
}
async fn technical_stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut bytes = fs::stamp(c, p).await?.into_bytes();
    for t in ["functional_baselines", "power_records"] {
        bytes.extend_from_slice(encoded(&fs::rows(c, p, t).await?).as_bytes());
    }
    // REAL columns need a typed query; the shared historical row reader handles integer/text only.
    let a = sqlx::query(
        "SELECT id,revision,status FROM power_architectures WHERE project_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .fetch_all(&mut *c)
    .await?;
    for r in a {
        bytes.extend_from_slice(
            format!(
                "{}:{}:{}",
                r.get::<String, _>("id"),
                r.get::<i64, _>("revision"),
                r.get::<String, _>("status")
            )
            .as_bytes(),
        );
    }
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
pub async fn stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let technical = technical_stamp(c, p).await?;
    Ok(crate::verification::store::digest(&(
        technical,
        fs::rows(c, p, "power_issue_reviews").await?,
    )))
}
fn issue_context(technical: &str, issue: &Issue) -> String {
    crate::verification::store::digest(&(
        technical,
        &issue.category,
        &issue.description,
        &issue.severity,
        &issue.related_ids,
        &issue.requirement_ids,
        &issue.evidence_ids,
    ))
}
async fn guard(c: &mut SqliteConnection, p: Uuid, f: &str) -> Result<(), ApiError> {
    if stamp(c, p).await? != f {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "POWER_STALE",
            "Inputs changed; refresh and recalculate".into(),
        ));
    }
    Ok(())
}
pub async fn workspace(store: &ProjectStore, p: Uuid) -> Result<Workspace, ApiError> {
    let functional = FunctionalBlockService::workspace(store, p).await?;
    let baseline = prerequisite(&functional).ok().cloned();
    let mut c = store.pool.acquire().await?;
    let fingerprint = stamp(&mut c, p).await?;
    let rows =
        sqlx::query("SELECT * FROM power_architectures WHERE project_id=? ORDER BY rowid DESC")
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?;
    let mut architectures = Vec::new();
    for r in rows {
        let mut a = Architecture {
            id: r.get("id"),
            project_id: p.to_string(),
            selected_architecture_id: r.get("selected_architecture_id"),
            functional_baseline_id: r.get("functional_baseline_id"),
            name: r.get("name"),
            description: r.get("description"),
            status: r.get("status"),
            revision: r.get("revision"),
            warning_margin_percent: r.get("warning_margin_percent"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        };
        if baseline
            .as_ref()
            .is_none_or(|b| b.id != a.functional_baseline_id)
        {
            a.status = "STALE".into();
        }
        architectures.push(a);
    }
    let mut architecture = architectures
        .iter()
        .find(|a| a.status != "STALE")
        .cloned()
        .or_else(|| architectures.first().cloned());
    let mut records = vec![];
    let mut calculations = vec![];
    let mut baselines = vec![];
    if let Some(a) = &architecture {
        for r in sqlx::query("SELECT snapshot FROM power_records WHERE project_id=? AND architecture_id=? ORDER BY rowid").bind(p.to_string()).bind(&a.id).fetch_all(&mut *c).await? {records.push(decode::<Record>(&r.get::<String,_>("snapshot"))?);}
        for r in sqlx::query("SELECT snapshot,fingerprint FROM power_calculations WHERE project_id=? AND architecture_id=? ORDER BY rowid DESC LIMIT 100").bind(p.to_string()).bind(&a.id).fetch_all(&mut *c).await? {let mut v=decode::<Calculation>(&r.get::<String,_>("snapshot"))?;if v.fingerprint!=fingerprint || a.status=="STALE"{v.status="STALE".into();}calculations.push(v);}
    }
    for r in sqlx::query(
        "SELECT snapshot,status FROM power_baselines WHERE project_id=? ORDER BY rowid DESC",
    )
    .bind(p.to_string())
    .fetch_all(&mut *c)
    .await?
    {
        let mut b = decode::<Baseline>(&r.get::<String, _>("snapshot"))?;
        b.status = r.get("status");
        if b.status == "CURRENT" && b.fingerprint != fingerprint {
            b.status = "STALE".into();
        }
        baselines.push(b);
    }
    if let Some(a) = &mut architecture
        && a.status != "STALE"
    {
        a.status = if baselines
            .iter()
            .any(|b| b.architecture_id == a.id && b.status == "CURRENT")
        {
            "APPROVED"
        } else if records.iter().any(|r| r.status == Review::PendingReview) {
            "UNDER_REVIEW"
        } else {
            "DRAFT"
        }
        .into();
    }
    let schema = serde_json::from_str(include_str!("../../../domain/schema/power-entity-v1.json"))
        .expect("schema");
    let templates =
        serde_json::from_str(include_str!("../../../domain/schema/power-templates.json"))
            .expect("templates");
    Ok(Workspace {
        functional,
        prerequisite_met: baseline.is_some(),
        architecture,
        architectures,
        records,
        calculations,
        baselines,
        fingerprint,
        schema,
        templates,
    })
}
fn current(w: &Workspace) -> Result<&Architecture, ApiError> {
    prerequisite(&w.functional)?;
    w.architecture
        .as_ref()
        .filter(|a| a.status != "STALE")
        .ok_or_else(|| bad("Create a power architecture for the current functional baseline"))
}
pub async fn create(store: &ProjectStore, p: Uuid, input: Create) -> Result<String, ApiError> {
    pcb_domain::comparison::check_text(&input.name, 160).map_err(|e| bad(e.0))?;
    if input.description.len() > 8000
        || !input.warning_margin_percent.is_finite()
        || !(0.0..=100.).contains(&input.warning_margin_percent)
    {
        return Err(bad("Invalid description or warning margin"));
    }
    let w = workspace(store, p).await?;
    let b = prerequisite(&w.functional)?;
    if w.architecture.as_ref().is_some_and(|a| a.status != "STALE") {
        return Err(bad(
            "A power architecture already exists for this functional baseline",
        ));
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let id = fs::next(&mut tx, p, "PWR").await?;
    let date = now();
    sqlx::query("INSERT INTO power_architectures(project_id,id,selected_architecture_id,functional_baseline_id,name,description,warning_margin_percent,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?,?)").bind(p.to_string()).bind(&id).bind(&b.architecture_id).bind(&b.id).bind(&input.name).bind(&input.description).bind(input.warning_margin_percent).bind(&date).bind(&date).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(id)
}
fn walk(v: &Value, f: &mut impl FnMut(&Value) -> Result<(), ApiError>) -> Result<(), ApiError> {
    f(v)?;
    match v {
        Value::Object(m) => {
            for x in m.values() {
                walk(x, f)?
            }
        }
        Value::Array(a) => {
            for x in a {
                walk(x, f)?
            }
        }
        _ => {}
    }
    Ok(())
}
fn validate(entity: &Entity, w: &Workspace, all: &[Record], ai: bool) -> Result<(), ApiError> {
    entity.validate().map_err(|e| bad(e.0))?;
    let value = serde_json::to_value(entity).expect("entity");
    walk(&value, &mut |v| {
        if v.as_str().is_some_and(|s| s.len() > 8000) || v.as_array().is_some_and(|a| a.len() > 256)
        {
            return Err(bad("Power text or list exceeds bounds"));
        }
        if let Some(ids) = v.get("evidence_ids").and_then(Value::as_array) {
            for id in ids {
                if !w
                    .functional
                    .evidence
                    .iter()
                    .any(|e| Some(e.id.as_str()) == id.as_str())
                {
                    return Err(bad("Use current approved evidence from this project"));
                }
            }
        }
        if v.get("value").is_some() && v.get("unit").is_some() {
            let q: Quantity = serde_json::from_value(v.clone())
                .map_err(|_| bad("Invalid electrical quantity"))?;
            if ai && q.value.is_some() && q.origin != ValueOrigin::AiSuggested {
                return Err(bad("AI electrical values must stay marked as AI estimates"));
            }
            if q.origin == ValueOrigin::ManufacturerEvidence && q.value.is_some() {
                let expected = q
                    .si(q.unit.dimension())
                    .ok_or_else(|| bad("Invalid quantity"))?;
                let grounded = q.evidence_ids.iter().any(|id| {
                    w.functional.evidence.iter().any(|e| {
                        if e.id != *id {
                            return false;
                        }
                        let Some(EngineeringValue::Number(n)) = &e.extracted_value else {
                            return false;
                        };
                        let Some(u) = &e.unit else {
                            return false;
                        };
                        let Ok(unit) = serde_json::from_value::<Unit>(json!(u)) else {
                            return false;
                        };
                        unit.dimension() == q.unit.dimension()
                            && (n * unit.factor() - expected).abs() <= 1e-9 * expected.abs().max(1.)
                    })
                });
                if !grounded {
                    return Err(bad(
                        "Manufacturer value must match approved structured numeric evidence and compatible units",
                    ));
                }
            }
        }
        Ok(())
    })?;
    for (kind, id) in entity.references() {
        let valid = all.iter().any(|r| {
            r.id == id
                && r.status != Review::Rejected
                && match kind {
                    "input" => matches!(r.entity, Entity::Source(_) | Entity::Rail(_)),
                    "rail" => matches!(r.entity, Entity::Rail(_)),
                    "source" => matches!(r.entity, Entity::Source(_)),
                    "load" => matches!(r.entity, Entity::Load(_)),
                    "mode" => matches!(r.entity, Entity::Mode(_)),
                    "stage" => matches!(r.entity, Entity::Stage(_)),
                    "path" => matches!(r.entity, Entity::Path(_)),
                    "battery" => matches!(r.entity, Entity::Battery(_)),
                    _ => false,
                }
        });
        if !valid {
            return Err(bad(format!(
                "Invalid or cross-project {kind} reference {id}"
            )));
        }
    }
    let b = prerequisite(&w.functional)?;
    let block = match entity {
        Entity::Load(v) => Some(v.functional_block_id.as_str()),
        Entity::Charging(v) => Some(v.functional_block_id.as_str()),
        Entity::Path(v) => v.power_path_block_id.as_deref(),
        _ => None,
    };
    if block.is_some_and(|id| !b.blocks.iter().any(|x| x.id == id)) {
        return Err(bad(
            "Functional block must belong to the approved functional baseline",
        ));
    }
    if let Entity::Scenario(s) = entity {
        for q in &s.stage_quiescent_overrides {
            if !all
                .iter()
                .any(|r| r.id == q.stage_id && matches!(r.entity, Entity::Stage(_)))
            {
                return Err(bad("Invalid stage current override"));
            }
        }
    }
    if let Entity::Battery(b) = entity
        && let Some(id) = &b.runtime_requirement_id
    {
        let req = w
            .functional
            .approved_requirements
            .iter()
            .find(|r| r.id == *id)
            .ok_or_else(|| bad("Use an approved runtime requirement"))?;
        let Some(EngineeringValue::Number(n)) = &req.content.target else {
            return Err(bad("Runtime requirement needs a structured numeric target"));
        };
        let unit: Unit = serde_json::from_value(json!(req.content.unit))
            .map_err(|_| bad("Runtime requirement unit must be h, min or s"))?;
        if unit.dimension() != Dimension::Time
            || b.target_runtime
                .si(Dimension::Time)
                .is_none_or(|v| (v - n * unit.factor()).abs() > 1e-9)
        {
            return Err(bad(
                "Runtime target must match the linked approved requirement",
            ));
        }
    }
    Ok(())
}
async fn put(
    tx: &mut SqliteConnection,
    p: Uuid,
    r: &Record,
    rationale: &str,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO power_records(project_id,architecture_id,id,kind,snapshot,revision) VALUES (?,?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&r.architecture_id).bind(&r.id).bind(r.entity.kind()).bind(encoded(r)).bind(r.revision).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM power_links WHERE project_id=? AND record_id=?")
        .bind(p.to_string())
        .bind(&r.id)
        .execute(&mut *tx)
        .await?;
    for (kind, id) in r.entity.references() {
        sqlx::query("INSERT OR IGNORE INTO power_links VALUES (?,?,?,?,?)")
            .bind(p.to_string())
            .bind(&r.architecture_id)
            .bind(&r.id)
            .bind(kind)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("INSERT INTO power_revisions VALUES (?,?,?,?,?,'LOCAL_ENGINEER',?)")
        .bind(p.to_string())
        .bind(&r.id)
        .bind(r.revision)
        .bind(encoded(r))
        .bind(rationale)
        .bind(now())
        .execute(&mut *tx)
        .await?;
    Ok(())
}
pub async fn save(
    store: &ProjectStore,
    p: Uuid,
    input: Save,
    id: Option<&str>,
) -> Result<String, ApiError> {
    let w = workspace(store, p).await?;
    let a = current(&w)?;
    validate(&input.entity, &w, &w.records, false)?;
    pcb_domain::comparison::check_text(&input.rationale, 2000).map_err(|e| bad(e.0))?;
    let mut r = if let Some(id) = id {
        let old = w
            .records
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| bad("Power record not found in this architecture"))?;
        if Some(old.revision) != input.expected_revision || old.entity.kind() != input.entity.kind()
        {
            return Err(bad("Revision conflict or record kind changed"));
        }
        let mut r = old.clone();
        r.revision += 1;
        r.status = Review::Draft;
        r.entity = input.entity;
        r.updated_at = now();
        r
    } else {
        Record {
            id: String::new(),
            architecture_id: a.id.clone(),
            entity: input.entity.clone(),
            original: input.entity,
            origin: ValueOrigin::EngineerEntered,
            status: Review::Draft,
            revision: 1,
            created_at: now(),
            updated_at: now(),
        }
    };
    let mut candidate = w.records.clone();
    candidate.retain(|old| old.id != r.id);
    let mut test = r.clone();
    if test.id.is_empty() {
        test.id = "__NEW_POWER_RECORD__".into();
    }
    candidate.push(test);
    if engine::graph_issues(&candidate)
        .iter()
        .any(|i| i.category.starts_with("INVALID_") && i.category != "INVALID_MISSING_TOPOLOGY")
    {
        return Err(bad(
            "Power graph contains a cycle, duplicate edge, ambiguous source selection or invalid scenario relationship",
        ));
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    if r.id.is_empty() {
        let kind = if r.entity.kind() == "SOURCE" {
            "SOURCE"
        } else {
            r.entity.kind()
        };
        r.id = fs::next(&mut tx, p, kind).await?;
    }
    put(&mut tx, p, &r, &input.rationale).await?;
    tx.commit().await?;
    Ok(r.id)
}
pub async fn review(
    store: &ProjectStore,
    p: Uuid,
    id: &str,
    input: ReviewInput,
) -> Result<(), ApiError> {
    let w = workspace(store, p).await?;
    current(&w)?;
    pcb_domain::comparison::check_text(&input.rationale, 2000).map_err(|e| bad(e.0))?;
    let mut r = w
        .records
        .iter()
        .find(|r| r.id == id)
        .cloned()
        .ok_or_else(|| bad("Power record not found"))?;
    if r.revision != input.expected_revision {
        return Err(bad("Review revision changed"));
    }
    if !matches!(
        input.status,
        Review::Approved | Review::Rejected | Review::PendingReview
    ) {
        return Err(bad("Invalid review status"));
    }
    validate(&r.entity, &w, &w.records, false)?;
    r.status = input.status;
    r.revision += 1;
    r.updated_at = now();
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    put(&mut tx, p, &r, &input.rationale).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn delete(store: &ProjectStore, p: Uuid, id: &str) -> Result<(), ApiError> {
    let w = workspace(store, p).await?;
    current(&w)?;
    let r = w
        .records
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| bad("Record not found"))?;
    if r.status != Review::Draft || r.revision != 1 {
        return Err(bad(
            "Only never-reviewed drafts may be deleted; reject reviewed records to preserve history",
        ));
    }
    if w.records
        .iter()
        .any(|r| r.entity.references().iter().any(|(_, v)| *v == id))
    {
        return Err(bad("Remove references before deleting this draft"));
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    sqlx::query("DELETE FROM power_links WHERE project_id=? AND record_id=?")
        .bind(p.to_string())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM power_records WHERE project_id=? AND id=?")
        .bind(p.to_string())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn calculate(
    store: &ProjectStore,
    p: Uuid,
    validated: bool,
) -> Result<Calculation, ApiError> {
    let w = workspace(store, p).await?;
    let a = current(&w)?;
    let mut result =
        engine::PowerBudgetService::calculate(&a.id, &w.records, a.warning_margin_percent);
    result.fingerprint = w.fingerprint.clone();
    result.calculated_at = now();
    result.status = "CURRENT".into();
    let baseline = prerequisite(&w.functional)?;
    for block in &baseline.blocks {
        if !w.records.iter().any(|r| {
            r.status == Review::Approved
                && matches!(&r.entity,Entity::Load(l)if l.functional_block_id==block.id)
        }) {
            result.issues.push(Issue{id:format!("ALLOCATION:{}",block.id),category:"MISSING_LOAD_ALLOCATION".into(),severity:"HIGH".into(),description:format!("{} has no approved load; declare non-consuming/support rationale in review if appropriate",block.input.name),related_ids:vec![block.id.clone()],requirement_ids:vec![],evidence_ids:vec![],origin:"RULE_DETECTED".into(),status:IssueStatus::Open,rationale:String::new()});
        }
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    result.id = fs::next(&mut tx, p, "PBUDGET").await?;
    let reviews=sqlx::query("SELECT id,status,rationale,context_fingerprint FROM power_issue_reviews WHERE project_id=? AND architecture_id=?").bind(p.to_string()).bind(&a.id).fetch_all(&mut *tx).await?;
    let technical = technical_stamp(&mut tx, p).await?;
    for issue in &mut result.issues {
        if let Some(r) = reviews.iter().find(|r| {
            r.get::<String, _>("id") == issue.id
                && r.get::<String, _>("context_fingerprint") == issue_context(&technical, issue)
        }) {
            issue.status = serde_json::from_value(json!(r.get::<String, _>("status")))
                .map_err(|_| bad("Invalid issue review"))?;
            issue.rationale = r.get("rationale");
        }
    }
    sqlx::query("INSERT INTO power_calculations(project_id,architecture_id,id,fingerprint,snapshot,validated,technical_fingerprint) VALUES (?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&a.id)
        .bind(&result.id)
        .bind(&w.fingerprint)
        .bind(encoded(&result))
        .bind(validated)
        .bind(&technical)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result)
}
pub async fn approve(store: &ProjectStore, p: Uuid, input: Approval) -> Result<String, ApiError> {
    let w = workspace(store, p).await?;
    let a = current(&w)?;
    pcb_domain::comparison::check_text(&input.rationale, 4000).map_err(|e| bad(e.0))?;
    if input.expected_fingerprint != w.fingerprint {
        return Err(bad(
            "Power review inputs changed; refresh, recalculate and review again",
        ));
    }
    let c = w
        .calculations
        .first()
        .filter(|c| c.status == "CURRENT")
        .ok_or_else(|| bad("Calculate and validate the current inputs first"))?;
    if c.issues.iter().any(|i| i.category.starts_with("INVALID_")) {
        return Err(bad("Repair invalid graph topology before approval"));
    }
    if c.issues.iter().any(|i| {
        i.severity == "CRITICAL"
            && !matches!(
                i.status,
                IssueStatus::AcceptedRisk | IssueStatus::Resolved | IssueStatus::NotApplicable
            )
    }) {
        return Err(bad(
            "Review each critical power issue and record its resolution or explicit risk acceptance, then recalculate and validate before approval",
        ));
    }
    if !input.acknowledged {
        return Err(bad(
            "Explicitly acknowledge unverified inputs, assumptions and preliminary estimates",
        ));
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let validated: i64 =
        sqlx::query_scalar("SELECT validated FROM power_calculations WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(&c.id)
            .fetch_one(&mut *tx)
            .await?;
    if validated != 1 {
        return Err(bad("Validate the current inputs before approval"));
    }
    let id = fs::next(&mut tx, p, "PBASE").await?;
    let b = Baseline {
        id: id.clone(),
        architecture_id: a.id.clone(),
        selected_architecture_id: a.selected_architecture_id.clone(),
        functional_baseline_id: a.functional_baseline_id.clone(),
        fingerprint: w.fingerprint.clone(),
        status: "CURRENT".into(),
        rationale: input.rationale,
        acknowledged: true,
        actor: "LOCAL_ENGINEER".into(),
        approved_at: now(),
        records: w
            .records
            .iter()
            .filter(|r| r.status == Review::Approved)
            .cloned()
            .collect(),
        calculation: c.clone(),
    };
    sqlx::query(
        "UPDATE power_baselines SET status='SUPERSEDED' WHERE project_id=? AND status='CURRENT'",
    )
    .bind(p.to_string())
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO power_baselines VALUES (?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&a.id)
        .bind(&id)
        .bind(&w.fingerprint)
        .bind("CURRENT")
        .bind(encoded(&b))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn issue_review(
    store: &ProjectStore,
    p: Uuid,
    id: &str,
    input: IssueReview,
) -> Result<(), ApiError> {
    if input.status == IssueStatus::Resolved {
        return Err(bad(
            "Correct the underlying input and recalculate to resolve a rule-detected issue",
        ));
    }
    let w = workspace(store, p).await?;
    let a = current(&w)?;
    if !w
        .calculations
        .first()
        .is_some_and(|c| c.issues.iter().any(|i| i.id == id))
    {
        return Err(bad("Unknown issue"));
    }
    pcb_domain::comparison::check_text(&input.rationale, 2000).map_err(|e| bad(e.0))?;
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let issue = w
        .calculations
        .first()
        .and_then(|c| c.issues.iter().find(|i| i.id == id))
        .ok_or_else(|| bad("Recalculate current inputs before reviewing an issue"))?;
    let technical = technical_stamp(&mut tx, p).await?;
    let calculated: String = sqlx::query_scalar(
        "SELECT technical_fingerprint FROM power_calculations WHERE project_id=? AND id=?",
    )
    .bind(p.to_string())
    .bind(&w.calculations[0].id)
    .fetch_one(&mut *tx)
    .await?;
    if calculated != technical {
        return Err(bad(
            "Recalculate changed technical inputs before reviewing an issue",
        ));
    }
    let context = issue_context(&technical, issue);
    sqlx::query("INSERT INTO power_issue_review_history(project_id,architecture_id,issue_id,snapshot) SELECT project_id,architecture_id,id,json_object('status',status,'rationale',rationale,'context_fingerprint',context_fingerprint) FROM power_issue_reviews WHERE project_id=? AND architecture_id=? AND id=?")
        .bind(p.to_string()).bind(&a.id).bind(id).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO power_issue_reviews(project_id,architecture_id,id,status,rationale,context_fingerprint) VALUES (?,?,?,?,?,?) ON CONFLICT(project_id,architecture_id,id) DO UPDATE SET status=excluded.status,rationale=excluded.rationale,context_fingerprint=excluded.context_fingerprint")
        .bind(p.to_string()).bind(&a.id).bind(id).bind(fs::token(input.status)).bind(input.rationale).bind(context).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn suggest(s: &AppState, p: Uuid) -> Result<Vec<String>, ApiError> {
    let _permit = s.analysis_slots.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "AI_BUSY",
            "An analysis is already running".into(),
        )
    })?;
    let w = workspace(&s.store, p).await?;
    current(&w)?;
    let provider =
        s.ai.read()
            .await
            .as_ref()
            .ok_or_else(|| bad("Configure a structured-output AI provider first"))?
            .provider
            .clone();
    let schema: Value = serde_json::from_str(include_str!(
        "../../../domain/schema/power-suggestion-v1.json"
    ))
    .expect("schema");
    let mut feedback: Option<String> = None;
    loop {
        let prompt=json!({"task":"Suggest functional power architecture concepts using temporary unique keys. No permanent IDs, part selection, calculations or approvals. Quantity values are planning estimates with AI_SUGGESTED origin. References may use temporary keys or existing power IDs. Use only supplied block, requirement and evidence IDs.","functional_baseline":prerequisite(&w.functional)?,"requirements":w.functional.approved_requirements,"evidence":w.functional.evidence,"existing_records":w.records,"previous_answer_was_refused_because":feedback}).to_string();
        if prompt.len() > 96000 {
            return Err(bad("Power AI context exceeds 96,000 bytes"));
        }
        let response = tokio::time::timeout(
            ai_providers::STRUCTURED_TIMEOUT,
            provider.structured(ai_providers::StructuredRequest {
                system_prompt: include_str!("../prompts/power-v1.txt"),
                prompt: &prompt,
                schema: &schema,
            }),
        )
        .await
        .map_err(|_| {
            ApiError(
                axum::http::StatusCode::GATEWAY_TIMEOUT,
                "POWER_AI_TIMEOUT",
                "Power suggestion timed out; nothing saved".into(),
            )
        })??;
        match save_suggestion(s, p, &w, &schema, &response.text).await {
            // One more try, and the AI is told what was wrong with its first answer.
            Err(e) if e.0 == axum::http::StatusCode::BAD_REQUEST && feedback.is_none() => {
                feedback = Some(e.2);
            }
            Err(e) if e.0 == axum::http::StatusCode::BAD_REQUEST => {
                return Err(ApiError(
                    axum::http::StatusCode::BAD_GATEWAY,
                    "INVALID_POWER_SUGGESTION",
                    format!(
                        "The AI answer was refused two times: {}. Nothing was saved",
                        e.2
                    ),
                ));
            }
            result => return result,
        }
    }
}
/// A run time target always comes from the approved requirement, never from the model.
fn match_runtime(entity: &mut Entity, w: &Workspace) {
    let Entity::Battery(b) = entity else { return };
    let target = b.runtime_requirement_id.as_ref().and_then(|id| {
        let content = &w
            .functional
            .approved_requirements
            .iter()
            .find(|r| r.id == *id)?
            .content;
        let Some(EngineeringValue::Number(n)) = &content.target else {
            return None;
        };
        let unit: Unit = serde_json::from_value(json!(content.unit)).ok()?;
        (unit.dimension() == Dimension::Time).then_some((*n, unit))
    });
    if let Some((value, unit)) = target {
        b.target_runtime.value = Some(value);
        b.target_runtime.unit = unit;
        b.target_runtime.rationale = "Target of the linked approved requirement".into();
    } else {
        b.runtime_requirement_id = None;
    }
}
async fn save_suggestion(
    s: &AppState,
    p: Uuid,
    w: &Workspace,
    schema: &Value,
    text: &str,
) -> Result<Vec<String>, ApiError> {
    let a = current(w)?;
    let value: Value =
        serde_json::from_str(text).map_err(|_| bad("Invalid power suggestion JSON"))?;
    if !crate::requirements::schema::valid(&value, schema) {
        return Err(bad("Power suggestion failed structured schema validation"));
    }
    let result: Suggestion =
        serde_json::from_value(value).map_err(|_| bad("Invalid power suggestion"))?;
    if result.records.is_empty() || result.records.len() > 128 {
        return Err(bad("Suggestion must contain 1–128 records"));
    }
    let mut keys = std::collections::HashSet::new();
    for r in &result.records {
        if r.key.is_empty()
            || r.key.len() > 64
            || !keys.insert(r.key.clone())
            || w.records.iter().any(|e| e.id == r.key)
        {
            return Err(bad("Invalid duplicate temporary key"));
        }
    }
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let mut mapping = std::collections::HashMap::new();
    for r in &result.records {
        mapping.insert(r.key.clone(), fs::next(&mut tx, p, r.entity.kind()).await?);
    }
    let mut records = vec![];
    for r in result.records {
        let mut v = serde_json::to_value(&r.entity).expect("entity");
        fn replace(v: &mut Value, m: &std::collections::HashMap<String, String>, field: &str) {
            match v {
                Value::String(s) => {
                    if matches!(
                        field,
                        "input_node_id"
                            | "output_rail_id"
                            | "rail_id"
                            | "load_id"
                            | "mode_id"
                            | "source_id"
                            | "input_source_id"
                            | "battery_id"
                            | "stage_id"
                            | "predecessor_rail_id"
                            | "successor_rail_id"
                            | "active_stage_ids"
                            | "active_path_ids"
                            | "peak_groups"
                    ) && let Some(id) = m.get(s)
                    {
                        *s = id.clone();
                    }
                }
                Value::Array(a) => {
                    for x in a {
                        replace(x, m, field)
                    }
                }
                Value::Object(o) => {
                    if o.contains_key("value") && o.contains_key("unit") {
                        o.insert("origin".into(), json!("AI_SUGGESTED"));
                    }
                    for (key, x) in o.iter_mut() {
                        replace(x, m, key)
                    }
                }
                _ => {}
            }
        }
        replace(&mut v, &mapping, "");
        let mut entity: Entity =
            serde_json::from_value(v).map_err(|_| bad("Invalid resolved power entity"))?;
        match_runtime(&mut entity, w);
        records.push(Record {
            id: mapping[&r.key].clone(),
            architecture_id: a.id.clone(),
            original: entity.clone(),
            entity,
            origin: ValueOrigin::AiSuggested,
            status: Review::PendingReview,
            revision: 1,
            created_at: now(),
            updated_at: now(),
        });
    }
    let mut all = w.records.clone();
    all.extend(records.clone());
    for r in &records {
        validate(&r.entity, w, &all, true)?;
    }
    if engine::graph_issues(&all)
        .iter()
        .any(|i| i.category.starts_with("INVALID_") && i.category != "INVALID_MISSING_TOPOLOGY")
    {
        return Err(bad("AI proposed an invalid power graph; nothing saved"));
    }
    // Insert nodes first to support forward references, then normalized edges and revisions atomically.
    for r in &records {
        sqlx::query("INSERT INTO power_records VALUES (?,?,?,?,?,?)")
            .bind(p.to_string())
            .bind(&a.id)
            .bind(&r.id)
            .bind(r.entity.kind())
            .bind(encoded(r))
            .bind(1i64)
            .execute(&mut *tx)
            .await?;
    }
    for r in &records {
        put(&mut tx, p, r, "AI proposal; human review required").await?;
    }
    tx.commit().await?;
    Ok(records.into_iter().map(|r| r.id).collect())
}

pub async fn edit_architecture(
    store: &ProjectStore,
    p: Uuid,
    input: EditArchitecture,
) -> Result<(), ApiError> {
    let w = workspace(store, p).await?;
    let a = current(&w)?;
    if input.expected_revision != a.revision {
        return Err(bad("Power architecture revision changed"));
    }
    pcb_domain::comparison::check_text(&input.name, 160).map_err(|e| bad(e.0))?;
    if input.description.len() > 8000
        || !input.warning_margin_percent.is_finite()
        || !(0.0..=100.).contains(&input.warning_margin_percent)
    {
        return Err(bad("Invalid architecture metadata or warning threshold"));
    }
    let mut tx = store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    sqlx::query("UPDATE power_architectures SET name=?,description=?,warning_margin_percent=?,revision=revision+1,updated_at=? WHERE project_id=? AND id=?").bind(input.name).bind(input.description).bind(input.warning_margin_percent).bind(now()).bind(p.to_string()).bind(&a.id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn history(store: &ProjectStore, p: Uuid, id: &str) -> Result<Vec<Value>, ApiError> {
    let w = workspace(store, p).await?;
    if !w.records.iter().any(|r| r.id == id) {
        return Err(bad("Power record not found in this project architecture"));
    }
    let rows=sqlx::query("SELECT snapshot,rationale,actor,created_at FROM power_revisions WHERE project_id=? AND record_id=? ORDER BY revision").bind(p.to_string()).bind(id).fetch_all(&store.pool).await?;
    rows.iter().map(|r|Ok(json!({"record":decode::<Record>(&r.get::<String,_>("snapshot"))?,"rationale":r.get::<String,_>("rationale"),"actor":r.get::<String,_>("actor"),"created_at":r.get::<String,_>("created_at")}))).collect()
}
