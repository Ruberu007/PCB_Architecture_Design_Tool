use super::*;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use sqlx::{Row, SqliteConnection};
pub fn encode<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("typed component record")
}
pub fn decode<T: DeserializeOwned>(v: &str) -> Result<T, ApiError> {
    serde_json::from_str(v).map_err(|_| ApiError::bad_request("Invalid stored component record"))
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
pub async fn fingerprint(
    c: &mut SqliteConnection,
    p: Uuid,
    upstream: &str,
    power_id: &str,
) -> Result<String, ApiError> {
    let mut state = format!("{upstream}:{power_id}").into_bytes();
    for table in [
        "electronic_components",
        "component_sources",
        "component_parameters",
        "component_candidates",
        "component_search_plans",
        "component_ranking_settings",
    ] {
        let rows = sqlx::query(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?;
        state.extend_from_slice(table.as_bytes());
        for row in rows {
            state.extend_from_slice(row.get::<String, _>("snapshot").as_bytes());
        }
    }
    Ok(format!("{:x}", Sha256::digest(state)))
}
pub async fn audit<T: Serialize>(
    tx: &mut SqliteConnection,
    p: Uuid,
    entity: &str,
    kind: &str,
    revision: i64,
    rationale: &str,
    value: &T,
) -> Result<(), ApiError> {
    let id = next(tx, p, "CREVIEW").await?;
    sqlx::query("INSERT INTO component_review_records VALUES (?,?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(id)
        .bind(entity)
        .bind(kind)
        .bind(revision)
        .bind(rationale)
        .bind(encode(value))
        .bind(crate::power::service::now())
        .execute(&mut *tx)
        .await?;
    Ok(())
}
