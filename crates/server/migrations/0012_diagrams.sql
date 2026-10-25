-- Immutable presentation revisions; upstream engineering records remain authoritative.
CREATE TABLE system_diagrams(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,revision INTEGER NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id,revision));
CREATE INDEX diagram_history ON system_diagrams(project_id,id,revision DESC);
CREATE TABLE diagram_review_records(project_id TEXT NOT NULL,id TEXT NOT NULL,diagram_id TEXT NOT NULL,diagram_revision INTEGER NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id),FOREIGN KEY(project_id,diagram_id,diagram_revision) REFERENCES system_diagrams(project_id,id,revision));
CREATE TABLE final_architecture_baselines(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,version INTEGER NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id),UNIQUE(project_id,version));
CREATE TABLE engineering_design_packages(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
CREATE TABLE engineering_package_artifacts(project_id TEXT NOT NULL,package_id TEXT NOT NULL,format TEXT NOT NULL,mime TEXT NOT NULL,sha256 TEXT NOT NULL,content BLOB NOT NULL,PRIMARY KEY(project_id,package_id,format),FOREIGN KEY(project_id,package_id) REFERENCES engineering_design_packages(project_id,id));
CREATE TABLE engineering_export_records(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
CREATE TABLE diagram_validation_results(project_id TEXT NOT NULL,id TEXT NOT NULL,diagram_id TEXT NOT NULL,diagram_revision INTEGER NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id),FOREIGN KEY(project_id,diagram_id,diagram_revision) REFERENCES system_diagrams(project_id,id,revision));
CREATE UNIQUE INDEX engineering_package_version ON engineering_design_packages(project_id,json_extract(snapshot,'$.package_version'));
