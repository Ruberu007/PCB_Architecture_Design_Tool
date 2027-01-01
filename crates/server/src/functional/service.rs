use super::*;
use sha2::{Digest, Sha256};
use sqlx::SqliteConnection;
use std::collections::HashSet;
pub fn bad(e: pcb_domain::DomainError) -> ApiError {
    ApiError::bad_request(e.0)
}
pub fn missing() -> ApiError {
    ApiError(
        axum::http::StatusCode::NOT_FOUND,
        "FUNCTIONAL_NOT_FOUND",
        "Functional record not found in this selected architecture".into(),
    )
}
pub struct FunctionalBlockService;
impl FunctionalBlockService {
    pub async fn workspace(store: &ProjectStore, p: Uuid) -> Result<FunctionalWorkspace, ApiError> {
        let c = crate::comparison::service::ArchitectureService::context(store, p).await?;
        store::load(store, p, &c).await
    }
    pub fn current(
        w: &FunctionalWorkspace,
    ) -> Result<&pcb_domain::comparison::Selection, ApiError> {
        w.selection.as_ref().filter(|_|w.selection_current).ok_or_else(||ApiError::bad_request("No current system architecture has been selected. Review Architecture Comparison before changing functional records"))
    }
    pub fn evidence(
        w: &FunctionalWorkspace,
        ids: &[String],
        requirements: &[String],
    ) -> Result<(), ApiError> {
        if !unique(ids) || ids.len() > 32 {
            return Err(ApiError::bad_request(
                "Duplicate or excessive evidence links",
            ));
        }
        for id in ids {
            let e = w.evidence.iter().find(|e| e.id == *id).ok_or_else(|| {
                ApiError::bad_request("Use current approved evidence from this project")
            })?;
            if !requirements.is_empty()
                && !e
                    .requirement_links
                    .iter()
                    .any(|r| requirements.contains(&r.requirement_id))
            {
                return Err(ApiError::bad_request(
                    "Evidence must relate to an allocated requirement",
                ));
            }
        }
        Ok(())
    }
    pub fn validate(
        input: &BlockInput,
        w: &FunctionalWorkspace,
        id: Option<&str>,
    ) -> Result<(), ApiError> {
        input.validate().map_err(bad)?;
        let selected = Self::current(w)?;
        if input
            .requirement_ids
            .iter()
            .any(|id| !w.approved_requirements.iter().any(|r| r.id == *id))
        {
            return Err(ApiError::bad_request(
                "Use approved requirements from this project",
            ));
        }
        if input
            .capability_ids
            .iter()
            .any(|id| !selected.baseline.capabilities.iter().any(|c| c.id == *id))
        {
            return Err(ApiError::bad_request(
                "Capability does not belong to selected architecture",
            ));
        }
        Self::evidence(w, &input.evidence_ids, &input.requirement_ids)?;
        if w.blocks.iter().any(|b| {
            Some(b.id.as_str()) != id
                && !matches!(b.status, Review::Rejected | Review::Superseded)
                && b.input.name.trim().eq_ignore_ascii_case(input.name.trim())
        }) {
            return Err(ApiError::bad_request(
                "A block with this name already exists; represent integrated functions explicitly",
            ));
        }
        let mut blocks = w.blocks.clone();
        let new_id = id.unwrap_or("__NEW__");
        blocks.retain(|b| b.id != new_id);
        blocks.push(FunctionalBlock {
            id: new_id.into(),
            project_id: selected.baseline.project_id.clone(),
            architecture_id: selected.architecture_id.clone(),
            selection_id: selected.id.clone(),
            input: input.clone(),
            original: input.clone(),
            origin: Origin::EngineerAdded,
            status: Review::Draft,
            revision: 1,
            created_at: String::new(),
            updated_at: String::new(),
            review_required: false,
            verification_status: "NOT_VERIFIED".into(),
        });
        validate_hierarchy(&blocks).map_err(bad)?;
        for parent in input.parent_block_id.iter().chain(&input.integrated_into) {
            if !w.blocks.iter().any(|b| {
                b.id == *parent && !matches!(b.status, Review::Rejected | Review::Superseded)
            }) {
                return Err(ApiError::bad_request(
                    "Parent/integration host must be an active block",
                ));
            }
        }
        Ok(())
    }
    pub async fn save(
        store: &ProjectStore,
        p: Uuid,
        input: &BlockInput,
        edit: Option<(&str, i64)>,
    ) -> Result<String, ApiError> {
        let w = Self::workspace(store, p).await?;
        Self::validate(input, &w, edit.map(|(id, _)| id))?;
        if let Some((id, rev)) = edit {
            let old = w
                .blocks
                .iter()
                .find(|b| b.id == id && b.revision == rev)
                .ok_or_else(missing)?;
            if old.status == Review::Superseded {
                return Err(ApiError::bad_request("Superseded blocks cannot be edited"));
            }
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        if let Some((id, revision)) = edit {
            let old = w.blocks.iter().find(|b| b.id == id).ok_or_else(missing)?;
            store::archive(&mut tx, p, id, revision, "BLOCK", old).await?;
        }
        let id = save_block(
            &mut tx,
            p,
            Self::current(&w)?,
            input,
            edit,
            Origin::EngineerAdded,
            Review::Draft,
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }
    pub async fn review(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        revision: i64,
        status: Review,
    ) -> Result<(), ApiError> {
        let w = Self::workspace(store, p).await?;
        Self::current(&w)?;
        let old = w
            .blocks
            .iter()
            .find(|b| b.id == id && b.revision == revision)
            .ok_or_else(missing)?;
        if status == Review::Approved {
            Self::validate(&old.input, &w, Some(id))?;
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        store::archive(&mut tx, p, id, revision, "BLOCK", old).await?;
        sqlx::query("UPDATE functional_blocks SET status=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=?").bind(store::token(status)).bind(p.to_string()).bind(id).bind(revision).execute(&mut *tx).await?;
        // Reviewing a block explicitly reviews its listed functional requirement allocations too.
        sqlx::query("UPDATE functional_allocations SET status=?,revision=revision+1 WHERE project_id=? AND block_id=? AND requirement_id IN (SELECT requirement_id FROM functional_block_requirements WHERE project_id=functional_allocations.project_id AND block_id=functional_allocations.block_id)").bind(store::token(status)).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn delete(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        revision: i64,
    ) -> Result<(), ApiError> {
        let w = Self::workspace(store, p).await?;
        Self::current(&w)?;
        let old = w
            .blocks
            .iter()
            .find(|b| b.id == id && b.revision == revision)
            .ok_or_else(missing)?;
        if !matches!(old.status, Review::Draft | Review::PendingReview) {
            return Err(ApiError::bad_request(
                "Only draft or pending blocks can be deleted; reject reviewed blocks to retain their decisions",
            ));
        }
        if w.blocks.iter().any(|b| {
            b.input.parent_block_id.as_deref() == Some(id)
                || b.input.integrated_into.as_deref() == Some(id)
        }) || w.dependencies.iter().any(|d| {
            !matches!(d.status, Review::Rejected | Review::Superseded)
                && (d.input.source_block_id == id || d.input.target_block_id == id)
        }) || w.interfaces.iter().any(|i| {
            !matches!(i.status, Review::Rejected | Review::Superseded)
                && (i.input.source_block_id == id || i.input.target_block_id == id)
        }) {
            return Err(ApiError::bad_request(
                "Remove child/integration links and reject connected relationships before deleting",
            ));
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        store::archive(&mut tx, p, id, revision, "BLOCK", old).await?;
        sqlx::query("UPDATE functional_blocks SET deleted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'),revision=revision+1 WHERE project_id=? AND id=?").bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        sqlx::query("UPDATE functional_allocations SET status='REJECTED',revision=revision+1 WHERE project_id=? AND block_id=?").bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
}
async fn save_block(
    tx: &mut SqliteConnection,
    p: Uuid,
    selection: &pcb_domain::comparison::Selection,
    input: &BlockInput,
    edit: Option<(&str, i64)>,
    origin: Origin,
    status: Review,
) -> Result<String, ApiError> {
    let id = if let Some((id, revision)) = edit {
        let old = store::rows(tx, p, "functional_blocks")
            .await?
            .into_iter()
            .find(|v| v["id"] == id)
            .ok_or_else(missing)?;
        store::archive(tx, p, id, revision, "BLOCK", &old).await?;
        let count=sqlx::query("UPDATE functional_blocks SET name=?,description=?,category=?,roles=?,necessity=?,integration=?,integrated_into=?,parent_block_id=?,reason=?,capability_ids=?,assumptions=?,limitations=?,status='DRAFT',revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=? AND deleted_at IS NULL").bind(&input.name).bind(&input.description).bind(store::token(input.category)).bind(store::encode(&input.roles)).bind(store::token(input.necessity)).bind(store::token(input.integration)).bind(&input.integrated_into).bind(&input.parent_block_id).bind(&input.reason).bind(store::encode(&input.capability_ids)).bind(store::encode(&input.assumptions)).bind(store::encode(&input.limitations)).bind(p.to_string()).bind(id).bind(revision).execute(&mut *tx).await?.rows_affected();
        if count != 1 {
            return Err(ApiError::bad_request("Block revision changed"));
        }
        id.to_owned()
    } else {
        let id = store::next(tx, p, "BLOCK").await?;
        sqlx::query("INSERT INTO functional_blocks(project_id,id,selection_id,architecture_id,name,description,category,roles,necessity,integration,integrated_into,parent_block_id,reason,capability_ids,assumptions,limitations,origin,status,original) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)").bind(p.to_string()).bind(&id).bind(&selection.id).bind(&selection.architecture_id).bind(&input.name).bind(&input.description).bind(store::token(input.category)).bind(store::encode(&input.roles)).bind(store::token(input.necessity)).bind(store::token(input.integration)).bind(&input.integrated_into).bind(&input.parent_block_id).bind(&input.reason).bind(store::encode(&input.capability_ids)).bind(store::encode(&input.assumptions)).bind(store::encode(&input.limitations)).bind(store::token(origin)).bind(store::token(status)).bind(store::encode(input)).execute(&mut *tx).await?;
        id
    };
    store::links(
        tx,
        p,
        "functional_block_evidence",
        "block_id",
        &id,
        &input.evidence_ids,
    )
    .await?;
    sqlx::query("DELETE FROM functional_block_requirements WHERE project_id=? AND block_id=?")
        .bind(p.to_string())
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    // Removed allocations are rejected rather than destroyed. History/baselines retain old decisions.
    sqlx::query("UPDATE functional_allocations SET status='REJECTED',revision=revision+1 WHERE project_id=? AND block_id=?").bind(p.to_string()).bind(&id).execute(&mut *tx).await?;
    for requirement in &input.requirement_ids {
        let previous_partial: Option<i64> = sqlx::query_scalar("SELECT partial FROM functional_allocations WHERE project_id=? AND block_id=? AND requirement_id=?").bind(p.to_string()).bind(&id).bind(requirement).fetch_optional(&mut *tx).await?;
        save_allocation(
            tx,
            p,
            &selection.id,
            &AllocationInput {
                block_id: id.clone(),
                requirement_id: requirement.clone(),
                reason: input.reason.clone(),
                partial: previous_partial.is_some_and(|v| v != 0),
                evidence_ids: input.evidence_ids.clone(),
            },
            origin,
            status,
        )
        .await?;
    }
    Ok(id)
}
async fn save_allocation(
    tx: &mut SqliteConnection,
    p: Uuid,
    sid: &str,
    input: &AllocationInput,
    origin: Origin,
    status: Review,
) -> Result<String, ApiError> {
    sqlx::query("INSERT OR IGNORE INTO functional_block_requirements(project_id,block_id,requirement_id) VALUES (?,?,?)").bind(p.to_string()).bind(&input.block_id).bind(&input.requirement_id).execute(&mut *tx).await?;
    let existing:Option<String>=sqlx::query_scalar("SELECT id FROM functional_allocations WHERE project_id=? AND block_id=? AND requirement_id=?").bind(p.to_string()).bind(&input.block_id).bind(&input.requirement_id).fetch_optional(&mut *tx).await?;
    let id = match existing {
        Some(id) => id,
        None => store::next(tx, p, "ALLOC").await?,
    };
    sqlx::query("INSERT INTO functional_allocations(project_id,id,selection_id,block_id,requirement_id,reason,partial,origin,status) VALUES (?,?,?,?,?,?,?,?,?) ON CONFLICT(project_id,block_id,requirement_id) DO UPDATE SET reason=excluded.reason,partial=excluded.partial,status=excluded.status,revision=revision+1").bind(p.to_string()).bind(&id).bind(sid).bind(&input.block_id).bind(&input.requirement_id).bind(&input.reason).bind(input.partial).bind(store::token(origin)).bind(store::token(status)).execute(&mut *tx).await?;
    let mut related_evidence = Vec::new();
    for evidence in &input.evidence_ids {
        let count:i64=sqlx::query_scalar("SELECT COUNT(*) FROM requirement_evidence_links WHERE project_id=? AND evidence_id=? AND requirement_id=?").bind(p.to_string()).bind(evidence).bind(&input.requirement_id).fetch_one(&mut *tx).await?;
        if count > 0 {
            related_evidence.push(evidence.clone());
        }
    }
    store::links(
        tx,
        p,
        "functional_allocation_evidence",
        "allocation_id",
        &id,
        &related_evidence,
    )
    .await?;
    Ok(id)
}
pub struct RequirementAllocationService;
impl RequirementAllocationService {
    pub async fn save(
        store: &ProjectStore,
        p: Uuid,
        input: &AllocationInput,
    ) -> Result<String, ApiError> {
        let w = FunctionalBlockService::workspace(store, p).await?;
        let selected = FunctionalBlockService::current(&w)?;
        pcb_domain::comparison::check_text(&input.reason, 2000).map_err(bad)?;
        if !w.blocks.iter().any(|b| {
            b.id == input.block_id && !matches!(b.status, Review::Rejected | Review::Superseded)
        }) || !w
            .approved_requirements
            .iter()
            .any(|r| r.id == input.requirement_id)
        {
            return Err(ApiError::bad_request(
                "Invalid block or approved requirement for allocation",
            ));
        }
        FunctionalBlockService::evidence(
            &w,
            &input.evidence_ids,
            std::slice::from_ref(&input.requirement_id),
        )?;
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        let old_block = w
            .blocks
            .iter()
            .find(|b| b.id == input.block_id)
            .ok_or_else(missing)?;
        store::archive(
            &mut tx,
            p,
            &old_block.id,
            old_block.revision,
            "BLOCK",
            old_block,
        )
        .await?;
        if let Some(old) = w.allocations.iter().find(|a| {
            a.input.block_id == input.block_id && a.input.requirement_id == input.requirement_id
        }) {
            store::archive(&mut tx, p, &old.id, old.revision, "ALLOC", old).await?;
        }
        let id = save_allocation(
            &mut tx,
            p,
            &selected.id,
            input,
            Origin::EngineerAdded,
            Review::PendingReview,
        )
        .await?;
        sqlx::query("UPDATE functional_blocks SET status='DRAFT',revision=revision+1 WHERE project_id=? AND id=?").bind(p.to_string()).bind(&input.block_id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(id)
    }
}
pub struct BlockDependencyService;
impl BlockDependencyService {
    pub async fn save(
        store: &ProjectStore,
        p: Uuid,
        input: &DependencyInput,
        edit: Option<(&str, i64)>,
    ) -> Result<String, ApiError> {
        let w = FunctionalBlockService::workspace(store, p).await?;
        let selected = FunctionalBlockService::current(&w)?;
        FunctionalBlockService::evidence(
            &w,
            &input.evidence_ids,
            &endpoint_requirements(&w, &input.source_block_id, &input.target_block_id),
        )?;
        let mut items = w.dependencies.clone();
        if let Some((id, rev)) = edit {
            if !items.iter().any(|d| d.id == id && d.revision == rev) {
                return Err(missing());
            }
            items.retain(|d| d.id != id);
        }
        items.push(Dependency {
            id: "__NEW__".into(),
            input: input.clone(),
            origin: Origin::EngineerAdded,
            status: Review::PendingReview,
            revision: 1,
        });
        validate_dependencies(&items, &w.blocks).map_err(bad)?;
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        if let Some((id, revision)) = edit {
            let old = w
                .dependencies
                .iter()
                .find(|d| d.id == id)
                .ok_or_else(missing)?;
            store::archive(&mut tx, p, id, revision, "DEP", old).await?;
        }
        let id =
            save_dependency(&mut tx, p, &selected.id, input, edit, Origin::EngineerAdded).await?;
        tx.commit().await?;
        Ok(id)
    }
}
async fn save_dependency(
    tx: &mut SqliteConnection,
    p: Uuid,
    sid: &str,
    input: &DependencyInput,
    edit: Option<(&str, i64)>,
    origin: Origin,
) -> Result<String, ApiError> {
    let id = if let Some((id, rev)) = edit {
        store::archive(tx, p, id, rev, "DEP", input).await?;
        sqlx::query("UPDATE functional_dependencies SET source_block_id=?,target_block_id=?,dependency_type=?,necessity=?,reason=?,status='PENDING_REVIEW',revision=revision+1 WHERE project_id=? AND id=? AND revision=?").bind(&input.source_block_id).bind(&input.target_block_id).bind(store::token(input.dependency_type)).bind(store::token(input.necessity)).bind(&input.reason).bind(p.to_string()).bind(id).bind(rev).execute(&mut *tx).await?;
        id.to_owned()
    } else {
        let id = store::next(tx, p, "DEP").await?;
        sqlx::query("INSERT INTO functional_dependencies(project_id,id,selection_id,source_block_id,target_block_id,dependency_type,necessity,reason,origin,status) VALUES (?,?,?,?,?,?,?,?,?,'PENDING_REVIEW')").bind(p.to_string()).bind(&id).bind(sid).bind(&input.source_block_id).bind(&input.target_block_id).bind(store::token(input.dependency_type)).bind(store::token(input.necessity)).bind(&input.reason).bind(store::token(origin)).execute(&mut *tx).await?;
        id
    };
    store::links(
        tx,
        p,
        "functional_dependency_evidence",
        "dependency_id",
        &id,
        &input.evidence_ids,
    )
    .await?;
    Ok(id)
}
fn endpoint_requirements(w: &FunctionalWorkspace, a: &str, b: &str) -> Vec<String> {
    w.blocks
        .iter()
        .filter(|block| block.id == a || block.id == b)
        .flat_map(|block| block.input.requirement_ids.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect()
}
pub struct InterfaceService;
impl InterfaceService {
    pub async fn save(
        store: &ProjectStore,
        p: Uuid,
        input: &InterfaceInput,
        edit: Option<(&str, i64)>,
    ) -> Result<String, ApiError> {
        let w = FunctionalBlockService::workspace(store, p).await?;
        let selected = FunctionalBlockService::current(&w)?;
        let requirements =
            endpoint_requirements(&w, &input.source_block_id, &input.target_block_id);
        FunctionalBlockService::evidence(&w, &input.evidence_ids, &requirements)?;
        for parameter in &input.parameters {
            FunctionalBlockService::evidence(&w, &parameter.evidence_ids, &requirements)?;
        }
        let mut items = w.interfaces.clone();
        if let Some((id, rev)) = edit {
            if !items.iter().any(|i| i.id == id && i.revision == rev) {
                return Err(missing());
            }
            items.retain(|i| i.id != id);
        }
        items.push(Interface {
            id: "__NEW__".into(),
            input: input.clone(),
            origin: Origin::EngineerAdded,
            status: Review::PendingReview,
            revision: 1,
        });
        validate_interfaces(&items, &w.blocks).map_err(bad)?;
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        if let Some((id, revision)) = edit {
            let old = w
                .interfaces
                .iter()
                .find(|i| i.id == id)
                .ok_or_else(missing)?;
            store::archive(&mut tx, p, id, revision, "IF", old).await?;
        }
        let id =
            save_interface(&mut tx, p, &selected.id, input, edit, Origin::EngineerAdded).await?;
        tx.commit().await?;
        Ok(id)
    }
}
async fn save_interface(
    tx: &mut SqliteConnection,
    p: Uuid,
    sid: &str,
    input: &InterfaceInput,
    edit: Option<(&str, i64)>,
    origin: Origin,
) -> Result<String, ApiError> {
    let id = if let Some((id, rev)) = edit {
        store::archive(tx, p, id, rev, "IF", input).await?;
        sqlx::query("UPDATE functional_interfaces SET source_block_id=?,target_block_id=?,interface_type=?,direction=?,description=?,parameters=?,assumptions=?,status='PENDING_REVIEW',revision=revision+1 WHERE project_id=? AND id=? AND revision=?").bind(&input.source_block_id).bind(&input.target_block_id).bind(store::token(input.interface_type)).bind(store::token(input.direction)).bind(&input.description).bind(store::encode(&input.parameters)).bind(store::encode(&input.assumptions)).bind(p.to_string()).bind(id).bind(rev).execute(&mut *tx).await?;
        id.to_owned()
    } else {
        let id = store::next(tx, p, "IF").await?;
        sqlx::query("INSERT INTO functional_interfaces(project_id,id,selection_id,source_block_id,target_block_id,interface_type,direction,description,parameters,assumptions,origin,status) VALUES (?,?,?,?,?,?,?,?,?,?,?,'PENDING_REVIEW')").bind(p.to_string()).bind(&id).bind(sid).bind(&input.source_block_id).bind(&input.target_block_id).bind(store::token(input.interface_type)).bind(store::token(input.direction)).bind(&input.description).bind(store::encode(&input.parameters)).bind(store::encode(&input.assumptions)).bind(store::token(origin)).execute(&mut *tx).await?;
        id
    };
    store::links(
        tx,
        p,
        "functional_interface_evidence",
        "interface_id",
        &id,
        &input.evidence_ids,
    )
    .await?;
    Ok(id)
}
pub async fn review_relation(
    store: &ProjectStore,
    p: Uuid,
    kind: &str,
    id: &str,
    revision: i64,
    status: Review,
) -> Result<(), ApiError> {
    let w = FunctionalBlockService::workspace(store, p).await?;
    let s = FunctionalBlockService::current(&w)?;
    let (table, exists) = match kind {
        "DEP" => (
            "functional_dependencies",
            w.dependencies
                .iter()
                .any(|d| d.id == id && d.revision == revision),
        ),
        "IF" => (
            "functional_interfaces",
            w.interfaces
                .iter()
                .any(|d| d.id == id && d.revision == revision),
        ),
        "ALLOC" => (
            "functional_allocations",
            w.allocations
                .iter()
                .any(|d| d.id == id && d.revision == revision),
        ),
        _ => return Err(missing()),
    };
    if !exists {
        return Err(missing());
    }
    if status == Review::Approved {
        if kind == "ALLOC" {
            let allocation = w
                .allocations
                .iter()
                .find(|a| a.id == id)
                .ok_or_else(missing)?;
            if !w
                .blocks
                .iter()
                .any(|b| b.id == allocation.input.block_id && active(b.status))
                || !w
                    .approved_requirements
                    .iter()
                    .any(|r| r.id == allocation.input.requirement_id)
            {
                return Err(ApiError::bad_request(
                    "Cannot approve allocations to rejected/missing blocks or unapproved requirements",
                ));
            }
            FunctionalBlockService::evidence(
                &w,
                &allocation.input.evidence_ids,
                std::slice::from_ref(&allocation.input.requirement_id),
            )?;
        }
        validate_dependencies(&w.dependencies, &w.blocks).map_err(bad)?;
        validate_interfaces(&w.interfaces, &w.blocks).map_err(bad)?;
    }
    let mut tx = store.pool.begin().await?;
    store::guard(&mut tx, p, &w.fingerprint).await?;
    let snapshot = store::rows(&mut tx, p, table)
        .await?
        .into_iter()
        .find(|r| r["id"] == id)
        .ok_or_else(missing)?;
    store::archive(&mut tx, p, id, revision, kind, &snapshot).await?;
    sqlx::query(&format!("UPDATE {table} SET status=?,revision=revision+1 WHERE project_id=? AND selection_id=? AND id=? AND revision=?")).bind(store::token(status)).bind(p.to_string()).bind(&s.id).bind(id).bind(revision).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
fn active(status: Review) -> bool {
    !matches!(status, Review::Rejected | Review::Superseded)
}
fn issue(
    category: &str,
    key: &str,
    severity: Severity,
    description: String,
    blocks: Vec<String>,
    requirements: Vec<String>,
) -> Issue {
    let id = format!(
        "FI-{:x}",
        Sha256::digest(format!("{category}:{key}").as_bytes())
    );
    Issue {
        id,
        category: category.into(),
        severity,
        description,
        block_ids: blocks,
        requirement_ids: requirements,
        evidence_ids: vec![],
        origin: IssueOrigin::RuleDetected,
        status: IssueStatus::Open,
        rationale: String::new(),
        suggested_category: None,
        suggested_name: None,
    }
}
pub struct FunctionalValidationService;
impl FunctionalValidationService {
    pub fn derive(w: &mut FunctionalWorkspace) {
        let mut issues = vec![];
        let mut matrix = vec![];
        for r in &w.approved_requirements {
            let links = w
                .allocations
                .iter()
                .filter(|a| {
                    a.input.requirement_id == r.id
                        && active(a.status)
                        && w.blocks
                            .iter()
                            .any(|b| b.id == a.input.block_id && active(b.status))
                })
                .collect::<Vec<_>>();
            let approved = links
                .iter()
                .filter(|a| {
                    a.status == Review::Approved
                        && w.blocks
                            .iter()
                            .any(|b| b.id == a.input.block_id && b.status == Review::Approved)
                })
                .collect::<Vec<_>>();
            let status = if links.is_empty() {
                AllocationStatus::NotAllocated
            } else if !w.selection_current || approved.is_empty() {
                AllocationStatus::NeedsReview
            } else if approved.iter().all(|a| a.input.partial) {
                AllocationStatus::PartiallyAllocated
            } else {
                AllocationStatus::Allocated
            };
            let mandatory = r.content.priority == pcb_domain::requirements::Priority::Mandatory;
            matrix.push(AllocationRow {
                requirement_id: r.id.clone(),
                title: r.content.title.clone(),
                mandatory,
                block_ids: links.iter().map(|a| a.input.block_id.clone()).collect(),
                evidence_ids: links
                    .iter()
                    .flat_map(|a| a.input.evidence_ids.clone())
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect(),
                status,
                explanation:
                    "Functional allocation and human review only; not requirement verification"
                        .into(),
            });
            if status != AllocationStatus::Allocated {
                let mut i = issue(
                    "MISSING_ALLOCATION",
                    &r.id,
                    if mandatory {
                        Severity::Critical
                    } else {
                        Severity::High
                    },
                    format!(
                        "{}: {} — {:?}. Add or review an adequately justified functional allocation",
                        r.id, r.content.title, status
                    ),
                    vec![],
                    vec![r.id.clone()],
                );
                i.suggested_category = Some(category_for_requirement(r.content.category));
                i.suggested_name = Some(r.content.title.clone());
                issues.push(i);
            }
        }
        if !w.selection_current {
            issues.push(issue("SELECTION","current",Severity::Critical,"No current selected system architecture. Historical functional records require review".into(),vec![],vec![]));
        }
        for block in w.blocks.iter().filter(|b| active(b.status)) {
            if block.status != Review::Approved {
                issues.push(issue(
                    "BLOCK_REVIEW",
                    &block.id,
                    if block.input.necessity == Necessity::Required {
                        Severity::High
                    } else {
                        Severity::Medium
                    },
                    format!("{} requires engineer review", block.id),
                    vec![block.id.clone()],
                    block.input.requirement_ids.clone(),
                ));
            }
            if block.input.integration == Integration::Integrated
                && block.input.integrated_into.is_none()
            {
                issues.push(issue("INTEGRATION_HOST",&block.id,Severity::Medium,"Integrated function has no identified host; remains undecided in implementation".into(),vec![block.id.clone()],vec![]));
            }
            for &(category, name) in supporting_patterns(block.input.category) {
                // Category presence can suggest a candidate, but never proves this host's support is complete.
                let represented = w.blocks.iter().any(|b| {
                    active(b.status)
                        && b.input.category == category
                        && (b.input.parent_block_id.as_deref() == Some(&block.id)
                            || b.input.integrated_into.as_deref() == Some(&block.id)
                            || w.dependencies.iter().any(|d| {
                                active(d.status)
                                    && ((d.input.source_block_id == block.id
                                        && d.input.target_block_id == b.id)
                                        || (d.input.target_block_id == block.id
                                            && d.input.source_block_id == b.id))
                            }))
                });
                if !represented {
                    let mut i = issue(
                        "CONDITIONAL_SUPPORT",
                        &format!("{}:{category:?}:{name}", block.id),
                        Severity::Medium,
                        format!(
                            "Investigate {name} for {}. It may be integrated, external or unnecessary; no manufacturer obligation is inferred",
                            block.id
                        ),
                        vec![block.id.clone()],
                        block.input.requirement_ids.clone(),
                    );
                    i.suggested_category = Some(category);
                    i.suggested_name = Some(name.into());
                    issues.push(i);
                }
            }
        }
        if let Err(e) = validate_hierarchy(&w.blocks) {
            issues.push(issue(
                "INVALID_HIERARCHY",
                "graph",
                Severity::Critical,
                e.0.into(),
                vec![],
                vec![],
            ));
        }
        if let Err(e) = validate_dependencies(&w.dependencies, &w.blocks) {
            issues.push(issue(
                "INVALID_DEPENDENCY",
                "graph",
                Severity::Critical,
                e.0.into(),
                vec![],
                vec![],
            ));
        }
        if let Err(e) = validate_interfaces(&w.interfaces, &w.blocks) {
            issues.push(issue(
                "INVALID_INTERFACE",
                "graph",
                Severity::Critical,
                e.0.into(),
                vec![],
                vec![],
            ));
        }
        for d in w
            .dependencies
            .iter()
            .filter(|d| active(d.status) && d.status != Review::Approved)
        {
            issues.push(issue(
                "DEPENDENCY_REVIEW",
                &d.id,
                Severity::Medium,
                format!(
                    "{} logical dependency requires review; it is not an electrical connection",
                    d.id
                ),
                vec![
                    d.input.source_block_id.clone(),
                    d.input.target_block_id.clone(),
                ],
                vec![],
            ));
        }
        for i in w.interfaces.iter().filter(|i| active(i.status)) {
            if i.status != Review::Approved
                || i.input.interface_type == InterfaceType::Other
                || i.input.direction == Direction::Unspecified
                || i.input.parameters.iter().any(|p| p.value.is_none())
                || i.input.parameters.is_empty()
            {
                issues.push(issue("UNRESOLVED_INTERFACE",&i.id,Severity::High,format!("{}: interface review/type/direction/parameters remain unresolved. Unknown electrical values remain UNKNOWN",i.id),vec![i.input.source_block_id.clone(),i.input.target_block_id.clone()],vec![]));
            }
            for parameter in i
                .input
                .parameters
                .iter()
                .filter(|p| p.value.is_some() && p.evidence_ids.is_empty())
            {
                issues.push(issue("UNVERIFIED_INTERFACE_PARAMETER", &format!("{}:{}", i.id, parameter.name), Severity::High,
                    format!("{} / {}: engineer-entered value has no supporting evidence; electrical compatibility is NOT VERIFIED", i.id, parameter.name),
                    vec![i.input.source_block_id.clone(), i.input.target_block_id.clone()], vec![]));
            }
            let matching = w
                .dependencies
                .iter()
                .filter(|d| {
                    active(d.status)
                        && d.input.dependency_type == DependencyType::CommunicatesWith
                        && ((d.input.source_block_id == i.input.source_block_id
                            && d.input.target_block_id == i.input.target_block_id)
                            || (d.input.source_block_id == i.input.target_block_id
                                && d.input.target_block_id == i.input.source_block_id))
                })
                .collect::<Vec<_>>();
            if matching.len() > 1
                && matches!(i.input.direction, Direction::Input | Direction::Output)
            {
                issues.push(issue("DIRECTION_CONFLICT",&i.id,Severity::High,format!("{} has bidirectional logical communication but a one-way interface; clarify the directional model",i.id),vec![i.input.source_block_id.clone(),i.input.target_block_id.clone()],vec![]));
            }
        }
        for run in &w.decomposition_runs {
            for (category, notes) in [
                ("AI_MISSING", &run.missing_capabilities),
                ("DECOMPOSITION_RISK", &run.risks),
            ] {
                for (n, note) in notes.iter().enumerate() {
                    let mut i = issue(
                        category,
                        &format!("{}:{n}", run.id),
                        Severity::Medium,
                        note.clone(),
                        vec![],
                        vec![],
                    );
                    i.origin = if run.origin == Origin::AiSuggested {
                        IssueOrigin::AiSuggested
                    } else {
                        IssueOrigin::RuleDetected
                    };
                    issues.push(i);
                }
            }
        }
        issues.sort_by(|a, b| a.id.cmp(&b.id));
        w.issues = issues;
        w.allocation_matrix = matrix;
    }
    pub async fn validate(store: &ProjectStore, p: Uuid) -> Result<String, ApiError> {
        let w = FunctionalBlockService::workspace(store, p).await?;
        let s = FunctionalBlockService::current(&w)?;
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        let id = store::next(&mut tx, p, "FVAL").await?;
        sqlx::query("INSERT INTO functional_validations(project_id,selection_id,id,fingerprint,issues,allocations) VALUES (?,?,?,?,?,?)").bind(p.to_string()).bind(&s.id).bind(&id).bind(&w.fingerprint).bind(store::encode(&w.issues)).bind(store::encode(&w.allocation_matrix)).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(id)
    }
    pub async fn review_issue(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        status: IssueStatus,
        rationale: &str,
    ) -> Result<(), ApiError> {
        pcb_domain::comparison::check_text(rationale, 2000).map_err(bad)?;
        let w = FunctionalBlockService::workspace(store, p).await?;
        let s = FunctionalBlockService::current(&w)?;
        let item = w.issues.iter().find(|i| i.id == id).ok_or_else(missing)?;
        if status == IssueStatus::Resolved && item.origin == IssueOrigin::RuleDetected {
            return Err(ApiError::bad_request(
                "Resolve the underlying rule condition; use acknowledged risk or not-applicable with rationale for a permitted exception",
            ));
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        sqlx::query("INSERT INTO functional_issue_review_history(project_id,issue_id,selection_id,snapshot) SELECT project_id,id,selection_id,json_object('status',status,'rationale',rationale,'issue_fingerprint',issue_fingerprint,'revision',revision) FROM functional_issue_reviews WHERE project_id=? AND id=?")
            .bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO functional_issue_reviews(project_id,selection_id,id,status,rationale,issue_fingerprint) VALUES (?,?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET selection_id=excluded.selection_id,status=excluded.status,rationale=excluded.rationale,issue_fingerprint=excluded.issue_fingerprint,revision=revision+1")
            .bind(p.to_string()).bind(&s.id).bind(id).bind(store::token(status)).bind(rationale).bind(store::issue_fingerprint(item,&w)).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
}
pub fn category_for_requirement(c: pcb_domain::requirements::RequirementCategory) -> Category {
    use pcb_domain::requirements::RequirementCategory as R;
    match c {
        R::Processing => Category::Processing,
        R::Cellular => Category::Cellular,
        R::Gnss => Category::Gnss,
        R::Ble => Category::Ble,
        R::Wifi => Category::Wifi,
        R::Battery => Category::Battery,
        R::Charging => Category::Charging,
        R::Power => Category::Power,
        R::Rf => Category::Rf,
        R::Sensor => Category::Sensor,
        R::Storage => Category::Storage,
        R::Security => Category::Security,
        R::Interface => Category::Interface,
        R::Firmware => Category::Processing,
        R::UserInterface => Category::UserInterface,
        _ => Category::Other,
    }
}
pub struct FunctionalDecompositionService;
impl FunctionalDecompositionService {
    /// Drafts follow this project's selected capabilities and approved requirements, never a universal block list.
    pub async fn derive(store: &ProjectStore, p: Uuid) -> Result<String, ApiError> {
        let w = FunctionalBlockService::workspace(store, p).await?;
        let s = FunctionalBlockService::current(&w)?;
        let mut blocks = vec![];
        for r in &w.approved_requirements {
            let category = category_for_requirement(r.content.category);
            if w.blocks
                .iter()
                .any(|b| active(b.status) && b.input.requirement_ids.contains(&r.id))
            {
                continue;
            }
            let capabilities = s
                .baseline
                .capabilities
                .iter()
                .filter(|c| c.input.requirement_ids.contains(&r.id))
                .collect::<Vec<_>>();
            let evidence = capabilities
                .iter()
                .flat_map(|c| c.input.evidence_ids.clone())
                .filter(|id| {
                    w.evidence.iter().any(|e| {
                        e.id == *id && e.requirement_links.iter().any(|l| l.requirement_id == r.id)
                    })
                })
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            blocks.push(ProposedBlock{key:format!("requirement-{}",r.id),input:BlockInput{name:r.content.title.clone(),description:format!("Functional responsibility allocated from {}. Implementation and electrical verification are not selected",r.id),category,roles:vec![BlockRole::PrimaryFunction],necessity:if r.content.priority==pcb_domain::requirements::Priority::Mandatory{Necessity::Required}else{Necessity::ConditionallyRequired},integration:Integration::Undecided,integrated_into:None,parent_block_id:None,reason:format!("Approved requirement {}: {}",r.id,r.content.description),requirement_ids:vec![r.id.clone()],evidence_ids:evidence,capability_ids:capabilities.iter().map(|c|c.id.clone()).collect(),assumptions:vec!["Functional allocation does not establish system compliance".into()],limitations:vec![]}});
        }
        let result=Decomposition{blocks,dependencies:vec![],interfaces:vec![],requirement_allocations:vec![],missing_capabilities:vec![],assumptions:vec!["Supporting functions require a separate contextual engineer review; no physical implementation inferred".into()],risks:vec![]};
        Self::persist(store, p, &w, result, Origin::RequirementDerived, None, None).await
    }
    pub async fn persist(
        store: &ProjectStore,
        p: Uuid,
        w: &FunctionalWorkspace,
        mut result: Decomposition,
        origin: Origin,
        provider: Option<String>,
        model: Option<String>,
    ) -> Result<String, ApiError> {
        let s = FunctionalBlockService::current(w)?;
        if result.blocks.is_empty() && !w.blocks.is_empty() {
            return Err(ApiError::bad_request(
                "Nothing new was found. Your blocks already cover the approved requirements",
            ));
        }
        if result.blocks.len() > 48
            || result.dependencies.len() > 96
            || result.interfaces.len() > 96
            || result.requirement_allocations.len() > 200
            || result.blocks.is_empty()
        {
            return Err(ApiError::bad_request(
                "Decomposition is empty or exceeds bounded graph limits",
            ));
        }
        for notes in [
            &result.missing_capabilities,
            &result.assumptions,
            &result.risks,
        ] {
            if notes.len() > 32 {
                return Err(ApiError::bad_request("Too many decomposition notes"));
            }
            for note in notes.iter() {
                pcb_domain::comparison::check_text(note, 2000).map_err(bad)?;
            }
        }
        let mut keys = HashSet::new();
        let existing = w
            .blocks
            .iter()
            .map(|b| b.id.clone())
            .collect::<HashSet<_>>();
        for b in &result.blocks {
            pcb_domain::comparison::check_text(&b.key, 80).map_err(bad)?;
            if existing.contains(&b.key)
                || b.key.starts_with("BLOCK-")
                || !keys.insert(b.key.clone())
            {
                return Err(ApiError::bad_request(
                    "AI/local keys must be unique temporary references, not permanent block IDs",
                ));
            }
        }
        // Reserve IDs and validate the whole translated graph before any commit. Failed output consumes no IDs.
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        let mut ids = std::collections::HashMap::new();
        for b in &result.blocks {
            ids.insert(b.key.clone(), store::next(&mut tx, p, "BLOCK").await?);
        }
        let resolve = |id: &str| -> Result<String, ApiError> {
            ids.get(id)
                .cloned()
                .or_else(|| existing.contains(id).then(|| id.to_owned()))
                .ok_or_else(|| ApiError::bad_request("Unknown decomposition block reference"))
        };
        let mut proposed = w.clone();
        let mut names = HashSet::new();
        for b in &mut result.blocks {
            b.input.parent_block_id = b
                .input
                .parent_block_id
                .as_deref()
                .map(resolve)
                .transpose()?;
            b.input.integrated_into = b
                .input
                .integrated_into
                .as_deref()
                .map(resolve)
                .transpose()?;
            b.input.validate().map_err(bad)?;
            if !names.insert(b.input.name.trim().to_lowercase())
                || w.blocks.iter().any(|old| {
                    active(old.status)
                        && old
                            .input
                            .name
                            .trim()
                            .eq_ignore_ascii_case(b.input.name.trim())
                })
            {
                return Err(ApiError::bad_request("Duplicate suggested block name"));
            }
            if b.input
                .requirement_ids
                .iter()
                .any(|id| !w.approved_requirements.iter().any(|r| r.id == *id))
                || b.input
                    .capability_ids
                    .iter()
                    .any(|id| !s.baseline.capabilities.iter().any(|c| c.id == *id))
            {
                return Err(ApiError::bad_request(
                    "Invalid decomposition requirement or architecture capability",
                ));
            }
            if b.input.requirement_ids.is_empty()
                && b.input.capability_ids.is_empty()
                && b.input.evidence_ids.is_empty()
                && b.input.parent_block_id.is_none()
            {
                return Err(ApiError::bad_request(
                    "Every generated block needs a requirement, capability, evidence or supported parent reason",
                ));
            }
            FunctionalBlockService::evidence(w, &b.input.evidence_ids, &b.input.requirement_ids)?;
            proposed.blocks.push(FunctionalBlock {
                id: ids[&b.key].clone(),
                project_id: p.to_string(),
                architecture_id: s.architecture_id.clone(),
                selection_id: s.id.clone(),
                input: b.input.clone(),
                origin,
                status: Review::PendingReview,
                revision: 1,
                created_at: String::new(),
                updated_at: String::new(),
                original: b.input.clone(),
                review_required: false,
                verification_status: "NOT_VERIFIED".into(),
            });
        }
        validate_hierarchy(&proposed.blocks).map_err(bad)?;
        for d in &mut result.dependencies {
            d.source_block_id = resolve(&d.source_block_id)?;
            d.target_block_id = resolve(&d.target_block_id)?;
            FunctionalBlockService::evidence(
                w,
                &d.evidence_ids,
                &endpoint_requirements(&proposed, &d.source_block_id, &d.target_block_id),
            )?;
            proposed.dependencies.push(Dependency {
                id: "TEMP".into(),
                input: d.clone(),
                origin,
                status: Review::PendingReview,
                revision: 1,
            });
        }
        validate_dependencies(&proposed.dependencies, &proposed.blocks).map_err(bad)?;
        for i in &mut result.interfaces {
            i.source_block_id = resolve(&i.source_block_id)?;
            i.target_block_id = resolve(&i.target_block_id)?;
            FunctionalBlockService::evidence(
                w,
                &i.evidence_ids,
                &endpoint_requirements(&proposed, &i.source_block_id, &i.target_block_id),
            )?;
            for parameter in &i.parameters {
                FunctionalBlockService::evidence(
                    w,
                    &parameter.evidence_ids,
                    &endpoint_requirements(&proposed, &i.source_block_id, &i.target_block_id),
                )?;
                if origin == Origin::AiSuggested && parameter.value.is_some() {
                    return Err(ApiError::bad_request(
                        "AI interface parameters must remain unknown; enter sourced values through engineer review",
                    ));
                }
            }
            proposed.interfaces.push(Interface {
                id: "TEMP".into(),
                input: i.clone(),
                origin,
                status: Review::PendingReview,
                revision: 1,
            });
        }
        validate_interfaces(&proposed.interfaces, &proposed.blocks).map_err(bad)?;
        let mut allocations = HashSet::new();
        for a in &mut result.requirement_allocations {
            a.block_id = resolve(&a.block_id)?;
            if w.allocations.iter().any(|old| {
                old.input.block_id == a.block_id && old.input.requirement_id == a.requirement_id
            }) {
                return Err(ApiError::bad_request(
                    "Generated allocations cannot overwrite existing allocation decisions; edit them explicitly",
                ));
            }
            pcb_domain::comparison::check_text(&a.reason, 2000).map_err(bad)?;
            if !allocations.insert((a.block_id.clone(), a.requirement_id.clone()))
                || !w
                    .approved_requirements
                    .iter()
                    .any(|r| r.id == a.requirement_id)
            {
                return Err(ApiError::bad_request(
                    "Invalid or duplicate generated allocation",
                ));
            }
            FunctionalBlockService::evidence(
                w,
                &a.evidence_ids,
                std::slice::from_ref(&a.requirement_id),
            )?;
        }
        // Insert parents/hosts before children so composite project foreign keys remain enforced.
        let mut pending = result.blocks.clone();
        let mut inserted = existing;
        while !pending.is_empty() {
            let index = pending
                .iter()
                .position(|b| {
                    b.input
                        .parent_block_id
                        .iter()
                        .chain(&b.input.integrated_into)
                        .all(|id| inserted.contains(id))
                })
                .ok_or_else(|| ApiError::bad_request("Invalid generated block hierarchy"))?;
            let b = pending.remove(index);
            let id = &ids[&b.key];
            insert_reserved_block(&mut tx, p, s, id, &b.input, origin).await?;
            inserted.insert(id.clone());
        }
        for d in &result.dependencies {
            save_dependency(&mut tx, p, &s.id, d, None, origin).await?;
        }
        for i in &result.interfaces {
            save_interface(&mut tx, p, &s.id, i, None, origin).await?;
        }
        let mut revised_blocks = HashSet::new();
        for a in &result.requirement_allocations {
            if let Some(old) = w.blocks.iter().find(|b| b.id == a.block_id)
                && revised_blocks.insert(old.id.clone())
            {
                store::archive_as(
                    &mut tx,
                    p,
                    &old.id,
                    old.revision,
                    "BLOCK",
                    old,
                    &store::token(origin),
                )
                .await?;
                sqlx::query("UPDATE functional_blocks SET status='DRAFT',revision=revision+1 WHERE project_id=? AND id=?").bind(p.to_string()).bind(&old.id).execute(&mut *tx).await?;
            }
            save_allocation(&mut tx, p, &s.id, a, origin, Review::PendingReview).await?;
        }
        let id = store::next(&mut tx, p, "FGEN").await?;
        sqlx::query("INSERT INTO functional_decompositions(project_id,selection_id,id,origin,provider,model,assumptions,risks,missing_capabilities) VALUES (?,?,?,?,?,?,?,?,?)").bind(p.to_string()).bind(&s.id).bind(&id).bind(store::token(origin)).bind(provider).bind(model).bind(store::encode(&result.assumptions)).bind(store::encode(&result.risks)).bind(store::encode(&result.missing_capabilities)).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(id)
    }
}
async fn insert_reserved_block(
    tx: &mut SqliteConnection,
    p: Uuid,
    s: &pcb_domain::comparison::Selection,
    id: &str,
    input: &BlockInput,
    origin: Origin,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO functional_blocks(project_id,id,selection_id,architecture_id,name,description,category,roles,necessity,integration,integrated_into,parent_block_id,reason,capability_ids,assumptions,limitations,origin,status,original) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'PENDING_REVIEW',?)").bind(p.to_string()).bind(id).bind(&s.id).bind(&s.architecture_id).bind(&input.name).bind(&input.description).bind(store::token(input.category)).bind(store::encode(&input.roles)).bind(store::token(input.necessity)).bind(store::token(input.integration)).bind(&input.integrated_into).bind(&input.parent_block_id).bind(&input.reason).bind(store::encode(&input.capability_ids)).bind(store::encode(&input.assumptions)).bind(store::encode(&input.limitations)).bind(store::token(origin)).bind(store::encode(input)).execute(&mut *tx).await?;
    store::links(
        tx,
        p,
        "functional_block_evidence",
        "block_id",
        id,
        &input.evidence_ids,
    )
    .await?;
    for requirement in &input.requirement_ids {
        let evidence_ids = input.evidence_ids.clone();
        save_allocation(
            tx,
            p,
            &s.id,
            &AllocationInput {
                block_id: id.into(),
                requirement_id: requirement.clone(),
                reason: input.reason.clone(),
                partial: false,
                evidence_ids,
            },
            origin,
            Review::PendingReview,
        )
        .await?;
    }
    Ok(())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalInput {
    pub expected_fingerprint: String,
    pub rationale: String,
    pub acknowledged: bool,
}
pub struct FunctionalBaselineService;
impl FunctionalBaselineService {
    pub async fn approve(
        store: &ProjectStore,
        p: Uuid,
        input: &ApprovalInput,
    ) -> Result<String, ApiError> {
        pcb_domain::comparison::check_text(&input.rationale, 4000).map_err(bad)?;
        let w = FunctionalBlockService::workspace(store, p).await?;
        let s = FunctionalBlockService::current(&w)?;
        if w.fingerprint != input.expected_fingerprint
            || !w.validations.iter().any(|v| v.fingerprint == w.fingerprint)
        {
            return Err(ApiError::bad_request(
                "Validate the current graph before approving; inputs changed or were not validated",
            ));
        }
        if !w.blocks.iter().any(|b| b.status == Review::Approved) {
            return Err(ApiError::bad_request(
                "Approve at least one functional block before creating a baseline",
            ));
        }
        if w.issues.iter().any(|i| i.category.starts_with("INVALID_")) {
            return Err(ApiError::bad_request(
                "Invalid hierarchy or relationship references cannot be waived",
            ));
        }
        let assumptions = w
            .blocks
            .iter()
            .filter(|b| b.status == Review::Approved)
            .flat_map(|b| b.input.assumptions.clone())
            .chain(
                w.decomposition_runs
                    .iter()
                    .flat_map(|r| r.assumptions.clone()),
            )
            .chain(s.baseline.assumptions.iter().map(|a| a.text.clone()))
            .collect::<Vec<_>>();
        if (!w.issues.is_empty()
            || !assumptions.is_empty()
            || w.blocks
                .iter()
                .any(|b| active(b.status) && b.status != Review::Approved)
            || w.dependencies
                .iter()
                .any(|d| active(d.status) && d.status != Review::Approved)
            || w.interfaces
                .iter()
                .any(|i| active(i.status) && i.status != Review::Approved))
            && !input.acknowledged
        {
            return Err(ApiError::bad_request(
                "Explicit acknowledgment is required for unresolved issues, missing/partial allocation, unreviewed functions and assumptions",
            ));
        }
        let blocks = w
            .blocks
            .iter()
            .filter(|b| b.status == Review::Approved)
            .cloned()
            .collect::<Vec<_>>();
        let approved = blocks.iter().map(|b| b.id.as_str()).collect::<HashSet<_>>();
        let dependencies = w
            .dependencies
            .iter()
            .filter(|d| {
                d.status == Review::Approved
                    && approved.contains(d.input.source_block_id.as_str())
                    && approved.contains(d.input.target_block_id.as_str())
            })
            .cloned()
            .collect::<Vec<_>>();
        let interfaces = w
            .interfaces
            .iter()
            .filter(|i| {
                i.status == Review::Approved
                    && approved.contains(i.input.source_block_id.as_str())
                    && approved.contains(i.input.target_block_id.as_str())
            })
            .cloned()
            .collect::<Vec<_>>();
        // An approved child/host reference must remain inside the approved baseline.
        if blocks.iter().any(|b| {
            b.input
                .parent_block_id
                .iter()
                .chain(&b.input.integrated_into)
                .any(|id| !approved.contains(id.as_str()))
        }) {
            return Err(ApiError::bad_request(
                "Approve parent and integration host blocks before baseline approval",
            ));
        }
        let allocations = w
            .allocations
            .iter()
            .filter(|a| {
                a.status == Review::Approved && approved.contains(a.input.block_id.as_str())
            })
            .cloned()
            .collect::<Vec<_>>();
        let requirements = w
            .approved_requirements
            .iter()
            .map(|r| (r.id.clone(), r.content_revision))
            .collect::<Vec<_>>();
        let evidence = w
            .evidence
            .iter()
            .map(|e| (e.id.clone(), e.revision))
            .collect::<Vec<_>>();
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &w.fingerprint).await?;
        let id = store::next(&mut tx, p, "FBASE").await?;
        sqlx::query("UPDATE functional_baselines SET status='SUPERSEDED' WHERE project_id=? AND status='CURRENT'").bind(p.to_string()).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO functional_baselines(project_id,selection_id,architecture_id,id,fingerprint,rationale,acknowledged,actor,assumptions,requirement_revisions,evidence_revisions) VALUES (?,?,?,?,?,?,?,'LOCAL_ENGINEER',?,?,?)").bind(p.to_string()).bind(&s.id).bind(&s.architecture_id).bind(&id).bind(&w.fingerprint).bind(&input.rationale).bind(input.acknowledged).bind(store::encode(&assumptions)).bind(store::encode(&requirements)).bind(store::encode(&evidence)).execute(&mut *tx).await?;
        for (kind, records) in [
            ("BLOCK", json!(blocks)),
            ("DEP", json!(dependencies)),
            ("IF", json!(interfaces)),
            ("ALLOC", json!(allocations)),
            ("ISSUE", json!(w.issues)),
        ] {
            for v in records.as_array().expect("records") {
                sqlx::query("INSERT INTO functional_baseline_records(project_id,baseline_id,kind,entity_id,snapshot) VALUES (?,?,?,?,?)").bind(p.to_string()).bind(&id).bind(kind).bind(v["id"].as_str().expect("id")).bind(store::encode(v)).execute(&mut *tx).await?;
            }
        }
        // Retain the editable power plan when the engineer re-approves the
        // carried graph for the same architecture revision. Historical power
        // baselines/calculations keep their old fingerprints and remain stale.
        sqlx::query("UPDATE power_architectures SET functional_baseline_id=?,status='DRAFT',revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND selected_architecture_id=? AND functional_baseline_id IN (SELECT f.id FROM functional_baselines f JOIN architecture_selections a ON a.project_id=f.project_id AND a.id=f.selection_id WHERE f.project_id=? AND a.architecture_id=? AND a.architecture_revision=? AND a.id!=? AND a.id=(SELECT id FROM architecture_selections WHERE project_id=? ORDER BY rowid DESC LIMIT 1 OFFSET 1))")
            .bind(&id).bind(p.to_string()).bind(&s.architecture_id).bind(p.to_string()).bind(&s.architecture_id).bind(s.architecture_revision).bind(&s.id).bind(p.to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(id)
    }
}
