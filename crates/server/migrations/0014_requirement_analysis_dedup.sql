CREATE TABLE requirement_analysis_fingerprints (
  analysis_id TEXT PRIMARY KEY REFERENCES requirement_analyses(id),
  project_id TEXT NOT NULL REFERENCES projects(id),
  fingerprint TEXT NOT NULL
);
CREATE INDEX requirement_analysis_fingerprint_lookup ON requirement_analysis_fingerprints(project_id, fingerprint);
