-- Projection caches contain references/snapshots, never a second authoritative evidence store.
CREATE TABLE traceability_graphs(project_id TEXT NOT NULL REFERENCES projects(id),fingerprint TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,fingerprint));
CREATE TABLE traceability_node_index(project_id TEXT NOT NULL,fingerprint TEXT NOT NULL,node_id TEXT NOT NULL,artifact_type TEXT NOT NULL,artifact_id TEXT NOT NULL,artifact_version TEXT NOT NULL,PRIMARY KEY(project_id,fingerprint,node_id),FOREIGN KEY(project_id,fingerprint) REFERENCES traceability_graphs(project_id,fingerprint));
CREATE INDEX traceability_artifact_lookup ON traceability_node_index(project_id,artifact_type,artifact_id);
CREATE TABLE traceability_edge_index(project_id TEXT NOT NULL,fingerprint TEXT NOT NULL,edge_id TEXT NOT NULL,source_node_id TEXT NOT NULL,target_node_id TEXT NOT NULL,relationship_type TEXT NOT NULL,review_status TEXT NOT NULL,PRIMARY KEY(project_id,fingerprint,edge_id),FOREIGN KEY(project_id,fingerprint) REFERENCES traceability_graphs(project_id,fingerprint));
CREATE INDEX traceability_forward ON traceability_edge_index(project_id,fingerprint,source_node_id,relationship_type);
CREATE INDEX traceability_backward ON traceability_edge_index(project_id,fingerprint,target_node_id,review_status);
CREATE TABLE traceability_links(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
CREATE TABLE traceability_link_revisions(project_id TEXT NOT NULL,id TEXT NOT NULL,revision INTEGER NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id,revision),FOREIGN KEY(project_id,id) REFERENCES traceability_links(project_id,id));
CREATE TABLE traceability_edge_reviews(project_id TEXT NOT NULL,id TEXT NOT NULL,edge_id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id),FOREIGN KEY(project_id,edge_id) REFERENCES traceability_links(project_id,id));
CREATE TABLE traceability_issue_reviews(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
CREATE TABLE traceability_impacts(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
CREATE TABLE traceability_impact_reviews(project_id TEXT NOT NULL,id TEXT NOT NULL,impact_id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id),FOREIGN KEY(project_id,impact_id) REFERENCES traceability_impacts(project_id,id));
CREATE TABLE traceability_baselines(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,version INTEGER NOT NULL,fingerprint TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id,version),UNIQUE(project_id,version));
CREATE TABLE traceability_exports(project_id TEXT NOT NULL REFERENCES projects(id),id TEXT NOT NULL,snapshot TEXT NOT NULL,PRIMARY KEY(project_id,id));
