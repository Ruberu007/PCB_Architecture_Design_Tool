# PCB Architect AI — Release Validation Report

Version 0.1.0 · 9 November 2026

## 1. Executive summary

Version 0.1.0 controlled release candidate, finalized 9 November 2026. Actual Apple Silicon app and DMG built, installed in Applications, launched and closed successfully. Public cross-platform distribution is NOT RELEASE READY. Windows/Linux/Intel need native runners; SQLite security compatibility review and developer signing remain open. No paid AI calls, public publication or hosted deployment were performed.

## 2. Architecture selection

Retained Tauri 2 + React and the existing Rust Axum backend. The desktop executable embeds the backend and binds an ephemeral loopback port. No sidecar, Electron migration, engineering-engine rewrite or database schema change. See Build_Instructions.md and the source package.

## 3. Files modified

Complete changed/new source inventory: Files_Modified.txt. Changes cover desktop lifecycle/credential integration, server transport/configuration, frontend desktop bootstrap/export/onboarding/settings, icons, narrowly patched lockfiles, deployment/CI and release documentation. Domain algorithms, migrations and engineering prompts were preserved. All 543 original protected project/data/QA files have matching SHA-256 hashes. Three original tracked QA handoff files found missing during finalization were restored byte-for-byte from the initial commit; no QA evidence was replaced.

## 4. Desktop integration

OS-specific application-data path, exclusive instance lock, SQLite online backup before migrations, health readiness before opening the window, native startup errors, native export Save dialog, external HTTPS browser links, fixed first-run marker path and explicit close-window shutdown. Export cancellation does not write a file. Release ignores debug test-directory overrides.

## 5. Windows build results

BLOCKED. NSIS/MSI x64 configuration and manual native CI matrix exist. No Windows runner, installer, clean-machine install, Authenticode or SmartScreen validation was available. No Windows artifact is included. ARM64 remains unvalidated.

## 6. macOS build results

Apple Silicon optimized app built on this host and copied into macOS/Apple_Silicon. Valid ad-hoc resource signature passes codesign --verify --deep --strict. No Developer ID or notarization. The host linker/proc-macro LINKEDIT alignment issue was resolved with release build-override strip=none. Intel configuration exists but no Intel artifact/build/install test. Minimum macOS 12 is configured; only this macOS 27.2 host was tested.

## 7. Linux build results

BLOCKED. Native CI targets AppImage, DEB and RPM on Ubuntu 24.04, with WebKitGTK 4.1/GTK3/Secret Service dependencies. No Linux installer, runtime, keyring or distro acceptance test was available. GLib security applicability remains open.

## 8. Web build results

Production Vite build passed. Web deployment source ZIP includes Dockerfiles, compose, persistent data, Caddy HTTPS/basic authentication and backup utility. Local actual Caddy 2.11.9 HTTPS tests passed 7/7 using a dedicated test CA without installing trust. Docker executable unavailable: containers and public ACME deployment were not built/run. One authenticated owner per isolated deployment; this application has no tenant/account authorization model. Never expose the backend directly.

## 9. Installer validation

Final DMG created using standard hdiutil after the Tauri DMG helper failed on this host. Image verification passed, image mounted, application copied from it to /Applications/PCB Architect AI.app after confirming no prior app existed. Installed signature verified. Actual GUI launch showed welcome, Skip opened dashboard, Cmd+W quit and released the desktop lock. No Gatekeeper bypass was performed. Clean-machine quarantine, upgrade and uninstall acceptance remain untested.

## 10. Backend lifecycle

Actual development desktop tests verified token-required health/projects/config, dynamic loopback binding, duplicate-instance rejection and Cmd+Q socket shutdown. Final installed optimized app also passed launch and Cmd+W termination. Tokens are random per launch, injected only into the app and never written to logs. Existing Host/Origin/client-header guards remain in place.

## 11. Database persistence

Real disposable file-backed projects survived restart; integrity_check passed; backups created before migration. Backup/restore utility tested using synthetic data. Real project/database files were not used for release tests. Installed production app created its OS-managed directory; no real project was inserted. Backup retention is manual. Do not open/import untrusted database or WAL files while the SQLite advisory is unresolved.

## 12. API configuration

Desktop saves provider configuration/key as one OS credential-store item; no plaintext fallback. Failed saves preserve prior configuration. Fake local-provider credential survived restart, was removed afterward, and was never sent to a paid endpoint. UI never reads a stored secret back. Standalone/web credentials remain session-memory or explicitly operator-managed startup secrets. Browser localStorage contains no API key. A user-supplied key in earlier chat was not used.

## 13. Security validation

Official OSV batch scan covered 726 locked Rust/production JS packages. Patched rustls 0.23.46, rustls-webpki 0.103.16, webpki-roots 1.0.10 and tokio 1.53.3 in both lockfiles, followed by regression. Remaining 13 package groups require applicability review. Critical release gate: libsqlite3-sys 0.30.1 / RUSTSEC-2026-0459 permits memory disclosure with malicious DB/WAL page-size mismatch; fixed driver >=0.39.0 requires a reviewed SQLx compatibility upgrade. This was not silently changed because core persistence changes require user approval. GLib 0.18.5 Linux advisory, ZIP extraction advisories (server writes ZIP, no extraction path found), optional RSA graph and maintenance notices remain documented in Validation/dependency_audit.json. This is not a clean security bill. Primary SQLite source: https://raw.githubusercontent.com/RustSec/advisory-db/main/crates/libsqlite3-sys/RUSTSEC-2026-0459.md .

## 14. Rust regression results

Final patched workspace tests: 209 passed, 0 failed, 5 ignored. Clippy with warnings denied passed. Workspace/desktop formatting checks and git diff --check passed. Earlier sandbox loopback failures were rerun with appropriate permissions; no failed attempt is counted as a pass.

## 15. Frontend regression results

Final source: TypeScript, ESLint warnings denied and production Vite build passed. Vitest: 102 passed, 0 failed, 12 skipped. Browser matrix: 80/80 route/viewport checks passed across 390, 768, 1280, 1440 and 1920 pixel widths; About passed at all five sizes, mobile navigation passed, console errors zero. Final helper-text changes passed the full frontend suite. Initial heavy-build timeout attempts were rerun under normal test defaults.

## 16. Milestone 1–12 regression results

Synthetic BLE Environmental Monitor complete workflow: 27 passed, zero failed. Independent QA regression: 106 PASS, 3 INFO, 1 NOT_APPLICABLE, 1 BLOCKED, 0 FAIL. Blocked QA3-DEF011-07: mock provider lacks the functional-decomposition schema adapter; it is not counted as passed. Existing functional AI guards have unit coverage. Fake MPNs, documents and values are software fixtures, never hardware recommendations.

## 17. Documentation validation

Both PDF guides and editable Markdown are included. User Guide covers all twelve stages, install/setup, demonstration, persistence/export, limitations, troubleshooting and original acknowledgements. API guide uses official OpenAI references and current app settings screenshots; authenticated OpenAI Platform screenshots were unavailable and are not fabricated. All pages rendered, text bounds checked and contact sheets visually reviewed; consecutive blank pages were removed. Actual page counts are in Validation/pdf_validation.json. No real key appears in guides.

## 18. Screenshot inventory

Screenshots/screenshot_inventory.json lists actual PNGs with dimensions/hashes. Captures use the current frontend and isolated synthetic demonstration. Native first-run/project/export captures came from actual development acceptance; installed optimized launch was separately observed. No Windows/Linux/Intel or authenticated OpenAI account screenshot is claimed. Personal Finder content was not saved or included.

## 19. Release artifacts

Actual Apple Silicon .app and .dmg, source ZIP, deployable web source ZIP, two illustrated PDFs/Markdown, MIT license, third-party notices, icons/screenshots, synthetic example engineering ZIP and selected validation evidence. Source archives omit original QA exports, private databases, build caches, credentials and Git metadata. No empty or fake platform installer is supplied. Native CI is configured but has not been dispatched.

## 20. Checksums

Release_Manifest.json records actual file sizes/SHA-256 and symlink targets. Checksums_SHA256.txt includes the manifest and every regular release file except itself. The outer archive checksum receipt is alongside the outer ZIP, avoiding self-reference. ZIP CRC and source/archive exclusions are checked by packaging. Verify hashes before installing any candidate.

## 21. Signing/notarization status

macOS: valid AD-HOC resource sealing, not Developer ID signed, not notarized or stapled. Filename Unsigned refers to absence of trusted developer signing. Windows: no signing certificate/build. Linux: no package signing/build. Protected optional signing inputs exist in CI; no secrets/certificates were invented. No public release, updater or automatic publishing is enabled.

## 22. Remaining limitations

SQLite/SQLx security upgrade approval and compatibility regression required; Windows/Linux/Intel builds/install tests unavailable; developer signing/notarization pending; Docker/public hosting untested; no public multi-user authorization; one QA mock case blocked; paid provider compatibility/real manufacturer coverage not revalidated; OS minimum versions, clean-machine upgrade/uninstall and quarantine behavior not proven. Packaging cannot certify electrical safety or hardware correctness.

## 23. Release readiness

Overall: NOT_RELEASE_READY_FOR_PUBLIC_DISTRIBUTION. Apple Silicon: candidate built/installed/launch-and-close tested, restricted to trusted local data and controlled maintainer testing subject to security review. Windows/Linux/Intel: BLOCKED_NATIVE_RUNNER. Web: SOURCE_PREPARED, LOCAL_HTTPS_AUTH_VALIDATED, CONTAINER_DEPLOYMENT_UNTESTED. Next approval-dependent engineering action is a reviewed SQLite/SQLx compatibility upgrade; signing certificates, native runners and hosting access are external prerequisites. No repository commit or push was performed.

