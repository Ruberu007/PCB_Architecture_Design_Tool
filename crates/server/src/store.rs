use pcb_domain::{Project, VerificationState};
use sqlx::{
    Row, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};
use std::{str::FromStr, time::Duration};
use uuid::Uuid;

#[derive(Clone)]
pub struct ProjectStore {
    pub(crate) pool: SqlitePool,
}

impl ProjectStore {
    pub async fn connect(url: &str) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        sqlx::query("UPDATE research_sessions SET status='PARTIAL',error_summary='Research interrupted by server restart',completed_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE status IN ('QUEUED','PLANNING','SEARCHING','PROCESSING')").execute(&pool).await?;
        sqlx::query("UPDATE component_research_sessions SET status='PARTIAL' WHERE status IN ('QUEUED','SEARCHING','FETCHING','EXTRACTING','EVALUATING')").execute(&pool).await?;
        sqlx::query(
            "UPDATE verification_runs SET status='PARTIAL' WHERE status IN ('QUEUED','RUNNING')",
        )
        .execute(&pool)
        .await?;
        sqlx::query("UPDATE engineering_design_packages SET snapshot=json_set(snapshot,'$.generation_status','FAILED','$.error','Generation interrupted by server restart') WHERE json_extract(snapshot,'$.generation_status') IN ('QUEUED','RUNNING')").execute(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn insert(&self, project: &Project) -> Result<(), sqlx::Error> {
        // Milestone 1 has no verification mutation path.
        sqlx::query("INSERT INTO projects (id, name, description, natural_language_requirements, verification_state) VALUES (?, ?, ?, ?, 'UNVERIFIED')")
            .bind(project.id.to_string()).bind(&project.name).bind(&project.description)
            .bind(&project.natural_language_requirements).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn update_identity(
        &self,
        id: Uuid,
        name: &str,
        description: &str,
        requirements: &str,
        revision: i64,
    ) -> Result<bool, sqlx::Error> {
        Ok(sqlx::query("UPDATE projects SET name=?, description=?, natural_language_requirements=?, identity_revision=identity_revision+1, updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=? AND identity_revision=?")
            .bind(name).bind(description).bind(requirements).bind(id.to_string()).bind(revision).execute(&self.pool).await?.rows_affected() == 1)
    }

    pub async fn list(&self) -> Result<Vec<Project>, sqlx::Error> {
        let rows = sqlx::query("SELECT * FROM projects ORDER BY created_at DESC, id LIMIT 100")
            .fetch_all(&self.pool)
            .await?;
        rows.iter().map(decode).collect()
    }

    pub async fn get(&self, id: Uuid) -> Result<Option<Project>, sqlx::Error> {
        sqlx::query("SELECT * FROM projects WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?
            .as_ref()
            .map(decode)
            .transpose()
    }
}

fn decode(row: &sqlx::sqlite::SqliteRow) -> Result<Project, sqlx::Error> {
    let id: String = row.try_get("id")?;
    let status: String = row.try_get("verification_state")?;
    let verification_state = match status.as_str() {
        "VERIFIED" => VerificationState::Verified,
        "UNVERIFIED" => VerificationState::Unverified,
        "CONFLICTING" => VerificationState::Conflicting,
        "NOT_AVAILABLE" => VerificationState::NotAvailable,
        _ => return Err(sqlx::Error::Decode("Invalid verification state".into())),
    };
    Ok(Project {
        identity_revision: row.try_get("identity_revision")?,
        updated_at: row.try_get("updated_at")?,
        id: Uuid::parse_str(&id).map_err(|e| sqlx::Error::Decode(Box::new(e)))?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        natural_language_requirements: row.try_get("natural_language_requirements")?,
        verification_state,
    })
}
