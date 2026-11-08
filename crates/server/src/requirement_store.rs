use crate::{error::ApiError, store::ProjectStore};
use axum::http::StatusCode;
use pcb_domain::{VerificationState, requirements::*};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use sqlx::{Row, Sqlite, Transaction, sqlite::SqliteRow};
use uuid::Uuid;

fn token<T: Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .expect("enum serialization")
        .as_str()
        .expect("enum string")
        .to_owned()
}
fn parse<T: DeserializeOwned>(value: String) -> Result<T, sqlx::Error> {
    serde_json::from_value(serde_json::Value::String(value))
        .map_err(|e| sqlx::Error::Decode(Box::new(e)))
}
fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("validated serialization")
}
fn decoded<T: DeserializeOwned>(value: &str) -> Result<T, sqlx::Error> {
    serde_json::from_str(value).map_err(|e| sqlx::Error::Decode(Box::new(e)))
}
pub fn not_found() -> ApiError {
    ApiError(
        StatusCode::NOT_FOUND,
        "REQUIREMENT_NOT_FOUND",
        "Requirement or analysis item not found in this project".into(),
    )
}
fn stale() -> ApiError {
    ApiError(
        StatusCode::CONFLICT,
        "STALE_REQUIREMENT",
        "Requirement changed. Reload before editing or reviewing.".into(),
    )
}
async fn next_id(
    tx: &mut Transaction<'_, Sqlite>,
    project: Uuid,
) -> Result<(i64, String), sqlx::Error> {
    sqlx::query("INSERT INTO requirement_counters(project_id) VALUES (?) ON CONFLICT DO NOTHING")
        .bind(project.to_string())
        .execute(&mut **tx)
        .await?;
    let seq: i64=sqlx::query_scalar("UPDATE requirement_counters SET next_sequence=next_sequence+1 WHERE project_id=? RETURNING next_sequence-1").bind(project.to_string()).fetch_one(&mut **tx).await?;
    Ok((seq, requirement_id(seq)))
}
async fn insert_requirement(
    tx: &mut Transaction<'_, Sqlite>,
    project: Uuid,
    sequence: i64,
    id: &str,
    analysis: Option<Uuid>,
    draft: &DraftRequirement,
) -> Result<(), sqlx::Error> {
    let c = &draft.content;
    sqlx::query("INSERT INTO engineering_requirements(project_id,id,sequence,analysis_id,category,title,description,requirement_type,target_json,unit,tolerance,minimum,maximum,priority,origin,confidence,rationale,source_text) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
    .bind(project.to_string()).bind(id).bind(sequence).bind(analysis.map(|a|a.to_string())).bind(token(c.category)).bind(c.title.trim()).bind(c.description.trim()).bind(token(c.requirement_type)).bind(c.target.as_ref().map(json)).bind(&c.unit).bind(c.tolerance).bind(c.minimum).bind(c.maximum).bind(token(c.priority)).bind(token(draft.origin)).bind(if draft.origin==RequirementOrigin::EngineerAdded {None} else {Some(token(draft.confidence))}).bind(&draft.rationale).bind(&draft.source_text).execute(&mut **tx).await?;
    for (i, a) in draft.assumptions.iter().enumerate() {
        sqlx::query("INSERT INTO requirement_assumptions VALUES (?,?,?,?)")
            .bind(project.to_string())
            .bind(id)
            .bind(i as i64)
            .bind(a)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
impl ProjectStore {
    pub(crate) fn analysis_key(input: &str, provider: &str, model: &str, config: &str) -> String {
        format!(
            "{:x}",
            Sha256::digest(json(&(
                input,
                provider,
                model,
                config,
                crate::requirements::PROMPT_VERSION,
                crate::requirements::SYSTEM_PROMPT,
                crate::requirements::EXTRACTION_SCHEMA,
                "numeric-policy-qa3-v1"
            )))
        )
    }
    pub(crate) async fn reusable_analysis(
        &self,
        project: Uuid,
        key: &str,
    ) -> Result<bool, ApiError> {
        Ok(sqlx::query_scalar::<_,bool>("SELECT EXISTS(SELECT 1 FROM requirement_analysis_fingerprints WHERE project_id=? AND fingerprint=?)")
            .bind(project.to_string()).bind(key).fetch_one(&self.pool).await?)
    }
    pub async fn persist_analysis(
        &self,
        project: Uuid,
        input: &str,
        provider: &str,
        model: &str,
        result: RequirementExtractionResult,
    ) -> Result<Uuid, ApiError> {
        result.validate(input).map_err(|_| {
            ApiError(
                StatusCode::BAD_GATEWAY,
                "INVALID_EXTRACTION",
                "Invalid extraction; nothing was saved".into(),
            )
        })?;
        let fingerprint = Self::analysis_key(input, provider, model, "");
        self.persist_analysis_key(project, input, provider, model, result, &fingerprint)
            .await
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn persist_analysis_key(
        &self,
        project: Uuid,
        input: &str,
        provider: &str,
        model: &str,
        result: RequirementExtractionResult,
        fingerprint: &str,
    ) -> Result<Uuid, ApiError> {
        result
            .validate(input)
            .map_err(|_| ApiError::bad_request("Invalid extraction; nothing saved"))?;
        let analysis = Uuid::new_v4();
        let mut tx = self.pool.begin().await?;
        let previous: Option<String> = sqlx::query_scalar("SELECT analysis_id FROM requirement_analysis_fingerprints WHERE project_id=? AND fingerprint=? ORDER BY rowid DESC LIMIT 1")
            .bind(project.to_string()).bind(fingerprint).fetch_optional(&mut *tx).await?;
        if let Some(id) = previous {
            return Uuid::parse_str(&id)
                .map_err(|_| ApiError::bad_request("Invalid cached analysis"));
        }
        sqlx::query("INSERT INTO requirement_analyses(id,project_id,source_text,provider,model,prompt_version,summary) VALUES (?,?,?,?,?,?,?)").bind(analysis.to_string()).bind(project.to_string()).bind(input).bind(provider).bind(model).bind(crate::requirements::PROMPT_VERSION).bind(&result.summary).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO requirement_analysis_fingerprints VALUES (?,?,?)")
            .bind(analysis.to_string())
            .bind(project.to_string())
            .bind(fingerprint)
            .execute(&mut *tx)
            .await?;
        let mut ids = Vec::new();
        let mut created = Vec::new();
        for draft in &result.requirements {
            let key = crate::verification::store::digest(&(
                &draft.content,
                &draft.source_text,
                draft.origin,
            ));
            let cached: Option<String> = sqlx::query_scalar("SELECT entity_id FROM requirement_extraction_records WHERE project_id=? AND kind='REQUIREMENT' AND fingerprint=?")
                .bind(project.to_string()).bind(&key).fetch_optional(&mut *tx).await?;
            // Legacy rows without extraction identities still preserve reviews and edits.
            let legacy = if cached.is_none() {
                let rows = sqlx::query("SELECT * FROM engineering_requirements WHERE project_id=? AND source_text=? AND title=? AND category=? AND analysis_id IS NOT NULL ORDER BY sequence")
                    .bind(project.to_string()).bind(&draft.source_text).bind(&draft.content.title).bind(token(draft.content.category)).fetch_all(&mut *tx).await?;
                let records = rows
                    .iter()
                    .map(decode_requirement)
                    .collect::<Result<Vec<_>, _>>()?;
                records
                    .into_iter()
                    .find(|r| r.content_revision > 1 || json(&r.content) == json(&draft.content))
                    .map(|r| r.id)
            } else {
                None
            };
            if let Some(id) = cached.or(legacy) {
                sqlx::query("INSERT OR IGNORE INTO requirement_extraction_records VALUES (?,'REQUIREMENT',?,?)").bind(project.to_string()).bind(&key).bind(&id).execute(&mut *tx).await?;
                ids.push(id);
                created.push(false);
            } else {
                let (seq, id) = next_id(&mut tx, project).await?;
                insert_requirement(&mut tx, project, seq, &id, Some(analysis), draft).await?;
                sqlx::query(
                    "INSERT INTO requirement_extraction_records VALUES (?,'REQUIREMENT',?,?)",
                )
                .bind(project.to_string())
                .bind(&key)
                .bind(&id)
                .execute(&mut *tx)
                .await?;
                ids.push(id);
                created.push(true);
            }
        }
        for (i, draft) in result.requirements.iter().enumerate() {
            if !created[i] {
                continue;
            }
            for d in &draft.dependencies {
                sqlx::query("INSERT OR IGNORE INTO requirement_dependencies VALUES (?,?,?)")
                    .bind(project.to_string())
                    .bind(&ids[i])
                    .bind(&ids[*d])
                    .execute(&mut *tx)
                    .await?;
            }
        }
        for (kind, prefix, items) in [
            (
                IssueKind::MissingInformation,
                "MISS",
                result.missing_information,
            ),
            (IssueKind::Ambiguity, "AMB", result.ambiguities),
            (IssueKind::Assumption, "ASM", result.assumptions),
        ] {
            for item in items {
                let key = crate::verification::store::digest(&(
                    kind,
                    item.category,
                    &item.source_text,
                    &item.question,
                ));
                let existing: Option<String> = sqlx::query_scalar("SELECT id FROM requirement_issues WHERE project_id=? AND kind=? AND category=? AND source_text=? AND question=? LIMIT 1")
                    .bind(project.to_string()).bind(token(kind)).bind(token(item.category)).bind(&item.source_text).bind(&item.question).fetch_optional(&mut *tx).await?;
                if existing.is_some() {
                    continue;
                }
                let id = format!("{prefix}-{}", Uuid::new_v4());
                sqlx::query(
                    "INSERT OR IGNORE INTO requirement_extraction_records VALUES (?,?,?,?)",
                )
                .bind(project.to_string())
                .bind(token(kind))
                .bind(key)
                .bind(&id)
                .execute(&mut *tx)
                .await?;
                sqlx::query("INSERT INTO requirement_issues(id,project_id,analysis_id,kind,category,source_text,question,reason,importance) VALUES (?,?,?,?,?,?,?,?,?)").bind(id).bind(project.to_string()).bind(analysis.to_string()).bind(token(kind)).bind(token(item.category)).bind(item.source_text).bind(item.question).bind(item.reason).bind(token(item.importance)).execute(&mut *tx).await?;
            }
        }
        for conflict in result.conflicts {
            let id = format!("AI-CONFLICT-{}", Uuid::new_v4());
            sqlx::query("INSERT INTO requirement_ai_conflicts VALUES (?,?,?,?)")
                .bind(&id)
                .bind(project.to_string())
                .bind(analysis.to_string())
                .bind(conflict.reason)
                .execute(&mut *tx)
                .await?;
            for i in conflict.requirement_indices {
                sqlx::query("INSERT OR IGNORE INTO requirement_ai_conflict_members VALUES (?,?,?)")
                    .bind(&id)
                    .bind(project.to_string())
                    .bind(&ids[i])
                    .execute(&mut *tx)
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(analysis)
    }
    pub async fn requirement_workspace(
        &self,
        project: Uuid,
    ) -> Result<RequirementWorkspace, ApiError> {
        // Read a consistent database snapshot, including relationships and issues.
        let mut tx = self.pool.begin().await?;
        let rows=sqlx::query("SELECT * FROM engineering_requirements WHERE project_id=? AND deleted_at IS NULL ORDER BY sequence").bind(project.to_string()).fetch_all(&mut *tx).await?;
        let mut requirements = Vec::new();
        for row in rows {
            let mut r = decode_requirement(&row)?;
            r.assumptions=sqlx::query_scalar("SELECT text FROM requirement_assumptions WHERE project_id=? AND requirement_id=? ORDER BY position").bind(project.to_string()).bind(&r.id).fetch_all(&mut *tx).await?;
            r.dependencies=sqlx::query_scalar("SELECT dependency_id FROM requirement_dependencies WHERE project_id=? AND requirement_id=? ORDER BY dependency_id").bind(project.to_string()).bind(&r.id).fetch_all(&mut *tx).await?;
            requirements.push(r);
        }
        let mut analyses = Vec::new();
        for row in sqlx::query(
            "SELECT * FROM requirement_analyses WHERE project_id=? ORDER BY created_at DESC,id",
        )
        .bind(project.to_string())
        .fetch_all(&mut *tx)
        .await?
        {
            analyses.push(AnalysisMetadata {
                id: uuid(row.try_get("id")?)?,
                project_id: project,
                source_text: row.try_get("source_text")?,
                provider: row.try_get("provider")?,
                model: row.try_get("model")?,
                prompt_version: row.try_get("prompt_version")?,
                summary: row.try_get("summary")?,
                created_at: row.try_get("created_at")?,
            });
        }
        let mut missing_information = Vec::new();
        let mut ambiguities = Vec::new();
        let mut assumptions = Vec::new();
        for row in sqlx::query("SELECT * FROM requirement_issues WHERE project_id=? ORDER BY rowid")
            .bind(project.to_string())
            .fetch_all(&mut *tx)
            .await?
        {
            let issue = AnalysisIssue {
                id: row.try_get("id")?,
                analysis_id: uuid(row.try_get("analysis_id")?)?,
                kind: parse(row.try_get("kind")?)?,
                category: parse(row.try_get("category")?)?,
                source_text: row.try_get("source_text")?,
                question: row.try_get("question")?,
                reason: row.try_get("reason")?,
                importance: parse(row.try_get("importance")?)?,
                status: parse(row.try_get("status")?)?,
                answer: row.try_get("answer")?,
            };
            match issue.kind {
                IssueKind::MissingInformation => missing_information.push(issue),
                IssueKind::Ambiguity => ambiguities.push(issue),
                IssueKind::Assumption => assumptions.push(issue),
                _ => {}
            }
        }
        let mut conflicts = detect_conflicts(&requirements);
        for row in sqlx::query("SELECT * FROM requirement_ai_conflicts WHERE project_id=?")
            .bind(project.to_string())
            .fetch_all(&mut *tx)
            .await?
        {
            let id: String = row.try_get("id")?;
            let members:Vec<String>=sqlx::query_scalar("SELECT requirement_id FROM requirement_ai_conflict_members WHERE project_id=? AND conflict_id=? ORDER BY requirement_id").bind(project.to_string()).bind(&id).fetch_all(&mut *tx).await?;
            // AI conflict suggestions apply to the original extraction, not subsequently edited/deleted/rejected content.
            if members.iter().all(|id| {
                requirements.iter().any(|r| {
                    r.id == *id
                        && r.content_revision == 1
                        && r.review_status != ReviewStatus::Rejected
                })
            }) {
                conflicts.push(RequirementConflict {
                    id,
                    requirement_ids: members,
                    reason: row.try_get("reason")?,
                    method: ConflictMethod::AiSuggested,
                });
            }
        }
        tx.commit().await?;
        Ok(RequirementWorkspace {
            requirements,
            analyses,
            missing_information,
            ambiguities,
            assumptions,
            conflicts,
        })
    }
    pub async fn create_requirement(
        &self,
        project: Uuid,
        content: RequirementContent,
    ) -> Result<String, ApiError> {
        content
            .validate()
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
        let draft = DraftRequirement {
            content,
            origin: RequirementOrigin::EngineerAdded,
            confidence: Confidence::High,
            rationale: "Manually added by engineer".into(),
            source_text: String::new(),
            assumptions: vec![],
            dependencies: vec![],
        };
        let mut tx = self.pool.begin().await?;
        let (seq, id) = next_id(&mut tx, project).await?;
        insert_requirement(&mut tx, project, seq, &id, None, &draft).await?;
        tx.commit().await?;
        Ok(id)
    }
    pub async fn edit_requirement(
        &self,
        project: Uuid,
        id: &str,
        revision: i64,
        content: RequirementContent,
    ) -> Result<(), ApiError> {
        content
            .validate()
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
        let c = content;
        let result=sqlx::query("UPDATE engineering_requirements SET category=?,title=?,description=?,requirement_type=?,target_json=?,unit=?,tolerance=?,minimum=?,maximum=?,priority=?,review_status='MODIFIED_BY_ENGINEER',verification_status='UNVERIFIED',revision=revision+1,content_revision=content_revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=? AND deleted_at IS NULL")
        .bind(token(c.category)).bind(c.title.trim()).bind(c.description.trim()).bind(token(c.requirement_type)).bind(c.target.as_ref().map(json)).bind(c.unit).bind(c.tolerance).bind(c.minimum).bind(c.maximum).bind(token(c.priority)).bind(project.to_string()).bind(id).bind(revision).execute(&self.pool).await?;
        self.ensure_mutation(project, id, result.rows_affected())
            .await
    }
    async fn ensure_mutation(&self, project: Uuid, id: &str, count: u64) -> Result<(), ApiError> {
        if count > 0 {
            return Ok(());
        }
        let exists:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM engineering_requirements WHERE project_id=? AND id=? AND deleted_at IS NULL)").bind(project.to_string()).bind(id).fetch_one(&self.pool).await?;
        Err(if exists { stale() } else { not_found() })
    }
    pub async fn review_requirement(
        &self,
        project: Uuid,
        id: &str,
        revision: i64,
        status: ReviewStatus,
    ) -> Result<(), ApiError> {
        if !matches!(
            status,
            ReviewStatus::Approved
                | ReviewStatus::Rejected
                | ReviewStatus::NeedsClarification
                | ReviewStatus::PendingReview
        ) {
            return Err(ApiError::bad_request("Invalid human review transition"));
        }
        let mut tx = self.pool.begin().await?;
        // Acquire SQLite's write lock before checking conflicts and changing the baseline.
        sqlx::query(
            "UPDATE requirement_counters SET next_sequence=next_sequence WHERE project_id=?",
        )
        .bind(project.to_string())
        .execute(&mut *tx)
        .await?;
        let rows = sqlx::query(
            "SELECT * FROM engineering_requirements WHERE project_id=? AND deleted_at IS NULL",
        )
        .bind(project.to_string())
        .fetch_all(&mut *tx)
        .await?;
        let requirements: Vec<_> = rows
            .iter()
            .map(decode_requirement)
            .collect::<Result<_, _>>()?;
        let requirement = requirements
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(not_found)?;
        if requirement.revision != revision {
            return Err(stale());
        }
        if status == ReviewStatus::Approved {
            if requirement.content.priority == Priority::Unresolved {
                return Err(ApiError::bad_request(
                    "Resolve the requirement priority before approval",
                ));
            }
            if detect_conflicts(&requirements)
                .iter()
                .any(|c| c.requirement_ids.contains(&id.to_owned()))
            {
                return Err(ApiError(
                    StatusCode::CONFLICT,
                    "REQUIREMENT_CONFLICT",
                    "Resolve the contradictory constraint before approval".into(),
                ));
            }
        }
        sqlx::query("UPDATE engineering_requirements SET review_status=?,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'),revision=revision+1 WHERE project_id=? AND id=? AND revision=? AND deleted_at IS NULL")
            .bind(token(status)).bind(project.to_string()).bind(id).bind(revision).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn delete_requirement(
        &self,
        project: Uuid,
        id: &str,
        revision: i64,
    ) -> Result<(), ApiError> {
        let result=sqlx::query("UPDATE engineering_requirements SET deleted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'),revision=revision+1 WHERE project_id=? AND id=? AND revision=? AND deleted_at IS NULL").bind(project.to_string()).bind(id).bind(revision).execute(&self.pool).await?;
        self.ensure_mutation(project, id, result.rows_affected())
            .await
    }
    pub async fn update_issue(
        &self,
        project: Uuid,
        id: &str,
        status: IssueStatus,
        answer: Option<String>,
    ) -> Result<(), ApiError> {
        if matches!(status, IssueStatus::Accepted) {
            return Err(ApiError::bad_request(
                "Accept an assumption by creating an explicit requirement",
            ));
        }
        if let Some(a) = &answer {
            bounded(a, 4000, true).map_err(|e| ApiError::bad_request(e.to_string()))?;
        }
        if status == IssueStatus::Answered && answer.is_none() {
            return Err(ApiError::bad_request("An answer is required"));
        }
        let result=sqlx::query("UPDATE requirement_issues SET status=?,answer=? WHERE project_id=? AND id=? AND status!='ACCEPTED'").bind(token(status)).bind(answer).bind(project.to_string()).bind(id).execute(&self.pool).await?;
        if result.rows_affected() == 0 {
            return Err(not_found());
        }
        Ok(())
    }
    pub async fn accept_assumption(
        &self,
        project: Uuid,
        id: &str,
        content: RequirementContent,
    ) -> Result<String, ApiError> {
        content
            .validate()
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
        let mut tx = self.pool.begin().await?;
        let row=sqlx::query("SELECT * FROM requirement_issues WHERE project_id=? AND id=? AND kind='ASSUMPTION' AND status='OPEN'").bind(project.to_string()).bind(id).fetch_optional(&mut *tx).await?.ok_or_else(not_found)?;
        let analysis = uuid(row.try_get("analysis_id")?)?;
        let draft = DraftRequirement {
            content,
            origin: RequirementOrigin::AiInferred,
            confidence: Confidence::Low,
            rationale: row.try_get("reason")?,
            source_text: row.try_get("source_text")?,
            assumptions: vec![row.try_get("question")?],
            dependencies: vec![],
        };
        let (seq, rid) = next_id(&mut tx, project).await?;
        insert_requirement(&mut tx, project, seq, &rid, Some(analysis), &draft).await?;
        sqlx::query("UPDATE requirement_issues SET status='ACCEPTED',accepted_requirement_id=? WHERE project_id=? AND id=?").bind(&rid).bind(project.to_string()).bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(rid)
    }
}
fn uuid(value: String) -> Result<Uuid, sqlx::Error> {
    Uuid::parse_str(&value).map_err(|e| sqlx::Error::Decode(Box::new(e)))
}
pub(crate) fn decode_requirement(r: &SqliteRow) -> Result<EngineeringRequirement, sqlx::Error> {
    let target: Option<String> = r.try_get("target_json")?;
    let confidence: Option<String> = r.try_get("confidence")?;
    let analysis: Option<String> = r.try_get("analysis_id")?;
    Ok(EngineeringRequirement {
        id: r.try_get("id")?,
        project_id: uuid(r.try_get("project_id")?)?,
        analysis_id: analysis.map(uuid).transpose()?,
        content: RequirementContent {
            category: parse(r.try_get("category")?)?,
            title: r.try_get("title")?,
            description: r.try_get("description")?,
            requirement_type: parse(r.try_get("requirement_type")?)?,
            target: target.as_deref().map(decoded).transpose()?,
            unit: r.try_get("unit")?,
            tolerance: r.try_get("tolerance")?,
            minimum: r.try_get("minimum")?,
            maximum: r.try_get("maximum")?,
            priority: parse(r.try_get("priority")?)?,
        },
        origin: parse(r.try_get("origin")?)?,
        confidence: confidence.map(parse).transpose()?,
        verification_status: parse::<VerificationState>(r.try_get("verification_status")?)?,
        review_status: parse(r.try_get("review_status")?)?,
        rationale: r.try_get("rationale")?,
        source_text: r.try_get("source_text")?,
        assumptions: vec![],
        dependencies: vec![],
        revision: r.try_get("revision")?,
        content_revision: r.try_get("content_revision")?,
        created_at: r.try_get("created_at")?,
        updated_at: r.try_get("updated_at")?,
    })
}
