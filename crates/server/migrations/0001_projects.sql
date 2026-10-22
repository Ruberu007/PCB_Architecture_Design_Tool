CREATE TABLE projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    natural_language_requirements TEXT NOT NULL,
    verification_state TEXT NOT NULL DEFAULT 'UNVERIFIED'
        CHECK (verification_state IN ('VERIFIED', 'UNVERIFIED', 'CONFLICTING', 'NOT_AVAILABLE')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
