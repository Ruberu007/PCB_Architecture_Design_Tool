CREATE TABLE requirement_counters (
    project_id TEXT PRIMARY KEY REFERENCES projects(id),
    next_sequence INTEGER NOT NULL DEFAULT 1 CHECK(next_sequence > 0)
);
CREATE TABLE requirement_analyses (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id),
    source_text TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    prompt_version TEXT NOT NULL,
    summary TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX requirement_analyses_project ON requirement_analyses(project_id, created_at);
CREATE TABLE engineering_requirements (
    project_id TEXT NOT NULL REFERENCES projects(id),
    id TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    analysis_id TEXT REFERENCES requirement_analyses(id),
    category TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    requirement_type TEXT NOT NULL,
    target_json TEXT,
    unit TEXT,
    tolerance REAL,
    minimum REAL,
    maximum REAL,
    priority TEXT NOT NULL,
    origin TEXT NOT NULL CHECK(origin IN ('USER_STATED','AI_INFERRED','ENGINEER_ADDED')),
    confidence TEXT,
    verification_status TEXT NOT NULL DEFAULT 'UNVERIFIED' CHECK(verification_status IN ('UNVERIFIED','VERIFIED','CONFLICTING','NOT_AVAILABLE')),
    review_status TEXT NOT NULL DEFAULT 'PENDING_REVIEW' CHECK(review_status IN ('PENDING_REVIEW','APPROVED','REJECTED','NEEDS_CLARIFICATION','MODIFIED_BY_ENGINEER')),
    rationale TEXT NOT NULL,
    source_text TEXT NOT NULL,
    revision INTEGER NOT NULL DEFAULT 1,
    content_revision INTEGER NOT NULL DEFAULT 1,
    deleted_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY(project_id,id),
    UNIQUE(project_id,sequence)
);
CREATE TABLE requirement_assumptions (
    project_id TEXT NOT NULL,
    requirement_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY(project_id,requirement_id,position),
    FOREIGN KEY(project_id,requirement_id) REFERENCES engineering_requirements(project_id,id)
);
CREATE TABLE requirement_dependencies (
    project_id TEXT NOT NULL,
    requirement_id TEXT NOT NULL,
    dependency_id TEXT NOT NULL,
    PRIMARY KEY(project_id,requirement_id,dependency_id),
    FOREIGN KEY(project_id,requirement_id) REFERENCES engineering_requirements(project_id,id),
    FOREIGN KEY(project_id,dependency_id) REFERENCES engineering_requirements(project_id,id)
);
CREATE TABLE requirement_issues (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id),
    analysis_id TEXT NOT NULL REFERENCES requirement_analyses(id),
    kind TEXT NOT NULL CHECK(kind IN ('MISSING_INFORMATION','AMBIGUITY','ASSUMPTION')),
    category TEXT NOT NULL,
    source_text TEXT NOT NULL,
    question TEXT NOT NULL,
    reason TEXT NOT NULL,
    importance TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'OPEN' CHECK(status IN ('OPEN','ANSWERED','DISMISSED','NOT_APPLICABLE','ACCEPTED','REJECTED')),
    answer TEXT,
    accepted_requirement_id TEXT,
    FOREIGN KEY(project_id,accepted_requirement_id) REFERENCES engineering_requirements(project_id,id)
);
CREATE INDEX requirement_issues_project ON requirement_issues(project_id);
CREATE TABLE requirement_ai_conflicts (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id),
    analysis_id TEXT NOT NULL REFERENCES requirement_analyses(id),
    reason TEXT NOT NULL
);
CREATE TABLE requirement_ai_conflict_members (
    conflict_id TEXT NOT NULL REFERENCES requirement_ai_conflicts(id),
    project_id TEXT NOT NULL,
    requirement_id TEXT NOT NULL,
    PRIMARY KEY(conflict_id,requirement_id),
    FOREIGN KEY(project_id,requirement_id) REFERENCES engineering_requirements(project_id,id)
);
