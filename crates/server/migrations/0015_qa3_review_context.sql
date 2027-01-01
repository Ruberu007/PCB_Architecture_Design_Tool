ALTER TABLE power_issue_reviews ADD COLUMN context_fingerprint TEXT NOT NULL DEFAULT '';
CREATE TABLE power_issue_review_history(project_id TEXT NOT NULL, architecture_id TEXT NOT NULL, issue_id TEXT NOT NULL, snapshot TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT(strftime('%Y-%m-%dT%H:%M:%fZ','now')));
ALTER TABLE functional_issue_reviews ADD COLUMN issue_fingerprint TEXT NOT NULL DEFAULT '';
CREATE TABLE functional_issue_review_history(project_id TEXT NOT NULL, issue_id TEXT NOT NULL, selection_id TEXT NOT NULL, snapshot TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT(strftime('%Y-%m-%dT%H:%M:%fZ','now')));
CREATE TABLE requirement_extraction_records(project_id TEXT NOT NULL REFERENCES projects(id), kind TEXT NOT NULL, fingerprint TEXT NOT NULL, entity_id TEXT NOT NULL, PRIMARY KEY(project_id,kind,fingerprint));
ALTER TABLE power_calculations ADD COLUMN technical_fingerprint TEXT NOT NULL DEFAULT '';
