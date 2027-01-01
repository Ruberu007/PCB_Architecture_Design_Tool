# Private single-owner web deployment (0.1.0)

Status: prepared deployment, NOT a live website. Public multi-user hosting is NOT_RELEASE_READY. There is no tenant authorization model: everyone authenticated to one instance shares its projects/provider. Use one isolated deployment/volume and login per owner, or implement reviewed accounts/tenant authorization before public hosting. Do not share one login across independent users.

On a Docker/Compose host, copy deployment/production.env.example to deployment/.env, choose a real hostname and owner login, and generate a bcrypt password hash using `caddy hash-password`. Keep the hash single-quoted in .env. Point DNS to the host, allow ports80/443, then from the repository root:

```
docker compose --env-file PCB_Architect_AI_Release/Web/deployment/.env -f PCB_Architect_AI_Release/Web/deployment/compose.yaml up --build -d
```

Caddy obtains HTTPS certificates, requires Basic authentication for both static assets and all API routes, rejects foreign Origin headers, and translates the authenticated same-origin request into the existing local transport. Axum remains bound only to 127.0.0.1 in its network namespace; port3030 is never published. `X-PCB-Client` remains required. Basic authentication relies on HTTPS; do not expose an HTTP-only backend or disable the proxy guards. Use rate limiting and deployment-level access controls where appropriate. Logs contain request metadata, not keys or request bodies.

AI keys entered through HTTPS are held only in that instance's backend memory. Re-enter them after a backend restart. For unattended startup, an operator can use existing PCB_CONFIG with a mounted non-secret provider TOML and inject PCB_AI_API_KEY through a managed runtime secret; never put secrets in VITE variables, Docker build arguments, images or committed environment files. No shared platform key is bundled.

Persistent named volume `projects` holds SQLite. Single host, single backend process only: do not scale replicas against a shared SQLite file, place it on NFS, or claim multi-tenant isolation. No database migration is introduced for hosting. The gateway has its own certificate volume; no project DB volume is mounted in the gateway.

## Backups and recovery

Stop the stack before a filesystem backup (`docker compose ... stop`), archive the entire project volume including SQLite and any journal/WAL files, encrypt the backup, then start again. Alternatively use SQLite's supported online backup/VACUUM INTO with an administrative tool and verify the result with integrity_check. Test restore to an isolated new volume first; never overwrite the only copy. Configure scheduled encrypted backups and retention on the deployment host. Caddy volumes may contain private TLS keys; protect them separately. Keep credentials out of project backups and release archives.

Healthcheck probes loopback /api/health; external health requires owner authentication. There is no hosted deployment, TLS, proxy/container or browser-matrix success claim until this configuration has been built and exercised on a Docker host. This task's host has no Docker executable.

A maintainer with Python/SQLite can create an online consistent DB backup using `python3 deployment/backup_database.py /absolute/mounted/projects.db /absolute/new-backup.db`. This is an optional operator tool, not a desktop end-user prerequisite. The helper refuses to overwrite an existing destination and checks SQLite integrity. Encrypt the result using your organization's approved backup tooling.

For restore: stop backend and gateway, preserve the current volume as a rollback copy, create a new empty data volume, copy a verified projects.db into it with ownership UID10001, point the stack to that volume, start it, check the health status and open known projects. Keep the old volume until restored workflows are confirmed. Do not leave an old -wal/-shm next to a restored DB. Never downgrade an application against an incompatible schema; use a separate backup matched to the older version.

Security gate: libsqlite3-sys 0.30.1 bundles an SQLite version affected by RUSTSEC-2026-0459. Only trusted, locally controlled database/WAL files may be used for this candidate. A reviewed SQLx/SQLite compatibility upgrade is required before public release. No database-upload/import API is exposed.
