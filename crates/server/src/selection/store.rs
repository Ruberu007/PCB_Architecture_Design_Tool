use super::*;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use sqlx::{Row, SqliteConnection};
pub const TABLES: [(&str, &str, &str); 7] = [
    ("selections", "component_selections", "SEL"),
    ("allocations", "component_block_allocations", "CALLOC"),
    ("decisions", "component_selection_decisions", "SDEC"),
    ("alternatives", "component_alternatives", "CALT"),
    ("dependencies", "component_integration_dependencies", "CDEP"),
    ("exceptions", "component_selection_exceptions", "CEXC"),
    (
        "issue-reviews",
        "component_selection_issue_reviews",
        "SIREV",
    ),
];
pub fn table(kind: &str) -> Result<(&'static str, &'static str), ApiError> {
    TABLES
        .iter()
        .find(|x| x.0 == kind)
        .map(|x| (x.1, x.2))
        .ok_or_else(|| bad("Unknown selection record kind"))
}
pub fn encode<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("typed selection snapshot")
}
pub fn decode<T: DeserializeOwned>(v: &str) -> Result<T, ApiError> {
    serde_json::from_str(v).map_err(|_| bad("Invalid stored selection record"))
}
pub async fn all<T: DeserializeOwned>(
    db: &ProjectStore,
    p: Uuid,
    table: &str,
) -> Result<Vec<T>, ApiError> {
    let rows = sqlx::query(&format!(
        "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
    ))
    .bind(p.to_string())
    .fetch_all(&db.pool)
    .await?;
    rows.iter()
        .map(|r| decode(&r.get::<String, _>("snapshot")))
        .collect()
}
pub async fn next(c: &mut SqliteConnection, p: Uuid, kind: &str) -> Result<String, ApiError> {
    crate::research::store::next(c, p, kind).await
}
pub async fn stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut bytes = crate::components::service::fingerprint(c, p)
        .await?
        .into_bytes();
    for table in ["component_baselines", "component_evaluations"] {
        for r in sqlx::query(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?
        {
            bytes.extend(r.get::<String, _>("snapshot").as_bytes());
        }
    }
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
pub async fn fingerprints(
    c: &mut SqliteConnection,
    p: Uuid,
) -> Result<(String, String, String), ApiError> {
    let up = stamp(c, p).await?;
    let mut technical = b"selection-engine-v1:".to_vec();
    technical.extend_from_slice(up.as_bytes());
    for (_, table, _) in TABLES
        .iter()
        .filter(|x| !matches!(x.0, "exceptions" | "issue-reviews" | "decisions"))
    {
        for r in sqlx::query(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?
        {
            technical.extend(r.get::<String, _>("snapshot").as_bytes());
        }
    }
    let tech = format!("{:x}", Sha256::digest(&technical));
    for (_, table, _) in TABLES
        .iter()
        .filter(|x| matches!(x.0, "exceptions" | "issue-reviews" | "decisions"))
    {
        for r in sqlx::query(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?
        {
            technical.extend(r.get::<String, _>("snapshot").as_bytes());
        }
    }
    Ok((up, tech, format!("{:x}", Sha256::digest(technical))))
}
pub async fn guard(c: &mut SqliteConnection, p: Uuid, expected: &str) -> Result<(), ApiError> {
    if fingerprints(c, p).await?.2 != expected {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "SELECTION_STALE",
            "Selection inputs changed; refresh before recording a decision".into(),
        ));
    }
    Ok(())
}
// One explicit field per audit/issue column keeps snapshot writes reviewable.
#[allow(clippy::too_many_arguments)]
pub async fn write<T: Serialize>(
    c: &mut SqliteConnection,
    p: Uuid,
    kind: &str,
    id: &str,
    selection: Option<&str>,
    component: Option<&str>,
    block: Option<&str>,
    value: &Record<T>,
) -> Result<(), ApiError> {
    let (table, _) = table(kind)?;
    sqlx::query(&format!("INSERT INTO {table} VALUES (?,?,?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET selection_id=excluded.selection_id,component_id=excluded.component_id,block_id=excluded.block_id,snapshot=excluded.snapshot,revision=excluded.revision"))
 .bind(p.to_string()).bind(id).bind(selection).bind(component).bind(block).bind(encode(value)).bind(value.revision).execute(c).await?;
    Ok(())
}
// One explicit field per audit/issue column keeps snapshot writes reviewable.
#[allow(clippy::too_many_arguments)]
pub async fn audit<T: Serialize>(
    c: &mut SqliteConnection,
    p: Uuid,
    kind: &str,
    id: &str,
    action: &str,
    actor: &str,
    rationale: &str,
    value: &T,
) -> Result<(), ApiError> {
    let eid = next(c, p, "SEVT").await?;
    sqlx::query("INSERT INTO component_selection_audit_events VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(eid)
        .bind(id)
        .bind(kind)
        .bind(action)
        .bind(actor)
        .bind(rationale)
        .bind(encode(value))
        .bind(now())
        .execute(c)
        .await?;
    Ok(())
}
