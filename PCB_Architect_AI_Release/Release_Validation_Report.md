# PCB Architect AI — Release Validation Report

Version 0.1.0 · updated 10 November 2026

## 1. Executive summary

Version 0.1.0 now includes actual Windows x64 EXE/MSI and Linux x64 AppImage/DEB/RPM candidates, alongside the previously tested Apple Silicon app/DMG. GitHub native builds passed 209 Rust tests and 102 frontend tests on EACH Windows/Linux runner. Installed Windows NSIS and Linux DEB each passed two native lifecycle cycles. Final acceptance run: https://github.com/Ruberu007/PCB_Architecture_Design_Tool/actions/runs/42739461987 . Candidates remain unsigned and NOT RELEASE READY for public distribution because the existing dependency/security review and signing gates remain. macOS Intel remains unbuilt. No paid AI requests or public release were performed.

## 2. Architecture selection

Retained Tauri 2 + React and the existing Rust Axum backend. The desktop executable embeds the backend and binds an ephemeral loopback port. No sidecar, Electron migration, engineering-engine rewrite or database schema change. See Build_Instructions.md and the source package.

## 3. Files modified

Complete changed/new source inventory: Files_Modified.txt. Changes cover desktop lifecycle/credential integration, server transport/configuration, frontend desktop bootstrap/export/onboarding/settings, icons, narrowly patched lockfiles, deployment/CI and release documentation. Domain algorithms, migrations and engineering prompts were preserved. All 543 original protected project/data/QA files have matching SHA-256 hashes. Three original tracked QA handoff files found missing during finalization were restored byte-for-byte from the initial commit; no QA evidence was replaced.

## 4. Desktop integration

OS-specific application-data path, exclusive instance lock, SQLite online backup before migrations, health readiness before opening the window, native startup errors, native export Save dialog, external HTTPS browser links, fixed first-run marker path and explicit close-window shutdown. Export cancellation does not write a file. Release ignores debug test-directory overrides.

## 5. Windows build results

BUILT, x86_64-pc-windows-msvc on Windows Server 2022 CI. Actual EXE/NSIS and MSI produced. NSIS installed into a disposable runner folder; installed app opened a visible native window, rejected unauthenticated health/projects/config requests with 401, exited normally on close, released its backend port, preserved database integrity and created a pre-migration backup on restart. Both cycles passed. MSI was built but not installation-tested. Windows 10/11 clean desktop acceptance, SmartScreen and Authenticode signing remain unvalidated. ARM64 remains deferred. See Windows/README.md and Validation/native-build-provenance.json.

## 6. macOS build results

Apple Silicon optimized app built on this host and copied into macOS/Apple_Silicon. Valid ad-hoc resource signature passes codesign --verify --deep --strict. No Developer ID or notarization. The host linker/proc-macro LINKEDIT alignment issue was resolved with release build-override strip=none. Intel configuration exists but no Intel artifact/build/install test. Minimum macOS 12 is configured; only this macOS 27.2 host was tested.

## 7. Linux build results

BUILT, x86_64-unknown-linux-gnu on Ubuntu 22.04 CI. Actual AppImage, DEB and RPM produced. DEB installed through apt with declared WebKitGTK4.1/GTK3/Secret Service dependencies. Installed app passed two visible-window, 401 transport, close/shutdown, database-integrity and restart/backup cycles under Xvfb and D-Bus. AppImage and RPM were built but not runtime-tested; Fedora and other distro compatibility is not claimed. Initial failures were macOS-specific test paths and CI executable/listener/display discovery; these were corrected without changing production application code. Linux GLib advisory review remains a public-release gate.

## 8. Web build results

Production Vite build passed. Web deployment source ZIP includes Dockerfiles, compose, persistent data, Caddy HTTPS/basic authentication and backup utility. Local actual Caddy 2.11.9 HTTPS tests passed 7/7 using a dedicated test CA without installing trust. Docker executable unavailable: containers and public ACME deployment were not built/run. One authenticated owner per isolated deployment; this application has no tenant/account authorization model. Never expose the backend directly.

## 9. Installer validation

Apple Silicon DMG install/launch/close was tested on the original Mac as previously recorded. Windows NSIS and Linux DEB were now actually installed and launched on disposable native CI runners, with two lifecycle cycles each. MSI/AppImage/RPM were created but have not received separate installation/runtime acceptance. Clean-machine end-user OS versions, upgrades/uninstalls, signing and quarantine/trust behavior remain open. Final green acceptance run 42739461987 validates unchanged binaries from build run 42733103999; the original Linux build job failed AFTER successful packaging because its first executable-discovery harness was incorrect. This earlier red job is not concealed or counted as passing.

## 10. Backend lifecycle

Actual native testing now covers Apple Silicon, Windows x64 and Linux x64. Windows/Linux acceptance verified a visible app window plus dynamic loopback listener, 401 for all three unauthenticated health/projects/config requests, normal window-close exit and closed backend port, twice. Earlier Mac tests additionally covered duplicate-instance rejection and native export. Tokens remain per launch and are never written to logs. No Host/Origin/client-header guard was weakened.

## 11. Database persistence

All original 543 protected data/project/QA files remain unchanged. Windows/Linux workspace persistence regression suites passed; installed-app smoke checks verified database schema/integrity and pre-migration backup across restart using disposable CI data. These smoke checks do not claim manual GUI project creation on those platforms. Windows uses the real OS known-folder path on a fresh runner and refuses any existing app directory; Linux uses isolated XDG paths. Existing Mac native saved-project/restart/backup evidence remains valid. Do not open/import untrusted DB/WAL files while the SQLite advisory is unresolved.

## 12. API configuration

Desktop saves provider configuration/key as one OS credential-store item; no plaintext fallback. Failed saves preserve prior configuration. Fake local-provider credential survived restart, was removed afterward, and was never sent to a paid endpoint. UI never reads a stored secret back. Standalone/web credentials remain session-memory or explicitly operator-managed startup secrets. Browser localStorage contains no API key. A user-supplied key in earlier chat was not used.

## 13. Security validation

Official OSV batch scan covered 726 locked Rust/production JS packages. Patched rustls 0.23.46, rustls-webpki 0.103.16, webpki-roots 1.0.10 and tokio 1.53.3 in both lockfiles, followed by regression. Remaining 13 package groups require applicability review. Critical release gate: libsqlite3-sys 0.30.1 / RUSTSEC-2026-0459 permits memory disclosure with malicious DB/WAL page-size mismatch; fixed driver >=0.39.0 requires a reviewed SQLx compatibility upgrade. This was not silently changed because core persistence changes require user approval. GLib 0.18.5 Linux advisory, ZIP extraction advisories (server writes ZIP, no extraction path found), optional RSA graph and maintenance notices remain documented in Validation/dependency_audit.json. This is not a clean security bill. Primary SQLite source: https://raw.githubusercontent.com/RustSec/advisory-db/main/crates/libsqlite3-sys/RUSTSEC-2026-0459.md .

## 14. Rust regression results

Each native platform: 209 passed, 0 failed, 5 intentionally ignored. The test-only portability fixes also passed 63 local affected-suite tests (4 ignored) and a final 25-test API/comparison/power rerun; these overlap and are not added as unique tests. Existing Clippy application checks passed in the earlier release phase. Final formatting and diff checks passed. Active persistence fixtures now use OS temporary directories and bounded Windows sharing-violation cleanup; production persistence code and assertions were preserved. See Validation/native-regression-results.json. Separate repository Project checks run 42739462215 FAILED under Clippy 1.99.0 because of three pre-existing style diagnostics in unchanged production code: two needless closure borrows in functional/service.rs:1047 and :1053, and a single-element loop in research/documents.rs:174. These are not native compilation/test failures. The earlier release-phase Clippy pass used the earlier toolchain; no current all-CI-green claim is made. See Validation/native-regression-results.json.

## 15. Frontend regression results

Each native platform: ESLint warnings denied passed; Vitest 102 passed, 0 failed, 12 intentionally skipped; production desktop TypeScript/Vite build passed. Earlier browser matrix remains 80/80 checks across five viewport sizes, About 5/5, mobile navigation PASS and console errors zero. No frontend application source changed in the Windows/Linux continuation.

## 16. Milestone 1–12 regression results

Synthetic BLE Environmental Monitor complete workflow: 27 passed, zero failed. Independent QA regression: 106 PASS, 3 INFO, 1 NOT_APPLICABLE, 1 BLOCKED, 0 FAIL. Blocked QA3-DEF011-07: mock provider lacks the functional-decomposition schema adapter; it is not counted as passed. Existing functional AI guards have unit coverage. Fake MPNs, documents and values are software fixtures, never hardware recommendations.

## 17. Documentation validation

Both PDF guides and editable Markdown are included. User Guide covers all twelve stages, install/setup, demonstration, persistence/export, limitations, troubleshooting and original acknowledgements. API guide uses official OpenAI references and current app settings screenshots; authenticated OpenAI Platform screenshots were unavailable and are not fabricated. All pages rendered, text bounds checked and contact sheets visually reviewed; consecutive blank pages were removed. Actual page counts are in Validation/pdf_validation.json. No real key appears in guides.

## 18. Screenshot inventory

Screenshots/screenshot_inventory.json lists actual PNGs with dimensions/hashes. Captures use the current frontend and isolated synthetic demonstration. Native first-run/project/export captures came from actual development acceptance; installed optimized launch was separately observed. No Windows/Linux/Intel or authenticated OpenAI account screenshot is claimed. Personal Finder content was not saved or included.

## 19. Release artifacts

Actual five Windows/Linux installer files, actual Apple Silicon app/DMG, curated source and web deployment ZIPs, two PDF/Markdown guides, icons, screenshots, licenses/notices, synthetic example export and selected validation evidence. The new Cross_Platform_Candidate outer ZIP and SHA-256 receipt supersede platform availability in the earlier macOS-only ZIP; the earlier outer ZIP is preserved. macOS Intel has no installer. GitHub workflow artifacts are not public Releases and expire after 14 days; downloaded release files remain local. Artifact provenance records original build and later acceptance commits separately.

## 20. Checksums

Release_Manifest.json records actual file sizes/SHA-256 and symlink targets. Checksums_SHA256.txt includes the manifest and every regular release file except itself. The outer archive checksum receipt is alongside the outer ZIP, avoiding self-reference. ZIP CRC and source/archive exclusions are checked by packaging. Verify hashes before installing any candidate.

## 21. Signing/notarization status

Windows EXE/MSI: unsigned; no Authenticode or SmartScreen trust claim. Linux packages: no distribution signing. macOS: valid ad-hoc resource sealing, without Developer ID/notarization/stapling. No signing credentials were provided or invented. No public release, updater or automatic publishing was enabled.

## 22. Remaining limitations

Strict Clippy 1.99 style cleanup remains open in the separate repository quality job. Existing SQLite/SQLx security compatibility review and Linux GLib advisory review remain open; no core driver upgrade was silently made. macOS Intel/Windows ARM64 unbuilt. MSI/AppImage/RPM runtime and broader clean-machine OS, upgrade/uninstall and trust acceptance remain pending. Native provider credential SAVE/RESTORE on Windows/Linux was not exercised; Mac fake-key persistence/removal was previously proven. Docker/public hosting untested, no public multi-user authorization, one prior QA mock schema case blocked. Real paid-provider/manufacturer/electrical validation is not established by installer tests.

## 23. Release readiness

Windows x64: BUILT, NSIS INSTALL/LIFECYCLE PASS, MSI BUILT, UNSIGNED. Linux x64: BUILT, DEB INSTALL/LIFECYCLE PASS, APPIMAGE/RPM BUILT. Apple Silicon: previously built/installed/launch-and-close tested, ad-hoc unnotarized. These are controlled test candidates. Overall NOT_RELEASE_READY_FOR_PUBLIC_DISTRIBUTION because dependency security review, signing and remaining platform/format acceptance are unresolved. macOS Intel remains BLOCKED. Native source/build branch was pushed with explicit user authorization; no merge or public publication was performed.
