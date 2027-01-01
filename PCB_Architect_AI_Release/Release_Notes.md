# PCB Architect AI 0.1.0 - controlled release candidate

The existing approved version is retained; this task does not label the application 1.0.0 or claim public production readiness.

- Enabled native Tauri installer configuration for Windows x64, macOS ARM64/Intel and Linux x64.
- Reused the existing Rust/Axum engineering backend in-process; desktop reserves a dynamic loopback port and requires a per-launch session token in addition to existing Host/Origin/client checks.
- Added desktop startup health probing, duplicate-instance locking, graceful shutdown, per-user data storage and consistent SQLite backups before migration on existing-data launch.
- Added OS credential-store persistence without a plaintext fallback, explicit provider/key removal, and optional desktop first-run guidance reusing AI settings.
- Added user-confirmed native Save dialogs for final engineering-package downloads; browser download behavior remains available.
- Adapted existing chip/PCB artwork to ICO, ICNS, Linux PNG and web favicon/manifest assets.
- Preserved About & Acknowledgements and added consistent 0.1.0 version display.
- Added manual native CI packaging and authenticated single-owner HTTPS web deployment configuration. No automatic publishing/updater is enabled.
- Added two illustrated guides and release evidence/manifest/checksums.

No engineering domain service, calculation, AI prompt, requirement-extraction rule, evidence rule, baseline format or database migration is intentionally changed. New backend code is limited to desktop transport, optional secure configuration persistence and explicit provider removal. Unrelated existing QA evidence and production project data are preserved.

Known release gates include native installer/runtime acceptance on each platform, signing/notarization, hosted container/TLS validation, license/third-party-notice review and public multi-user authorization. See Release_Validation_Report.md for actual build/test results and remaining limitations. A prepared CI workflow is not evidence that its platform artifacts exist.

Apple Silicon app/DMG was built, installed and launch/close tested on 9 November 2026 with a valid ad-hoc signature; Developer ID/notarization remain pending. SQLite advisory RUSTSEC-2026-0459 requires a reviewed SQLx/SQLite driver compatibility upgrade before public release. Do not open untrusted DB/WAL files.

## Windows/Linux continuation — 10 November 2026

Built Windows EXE/MSI and Linux AppImage/DEB/RPM on native GitHub runners. NSIS and DEB installed-app lifecycle checks passed twice. Corrected test-only OS paths, Windows fixture cleanup, and headless CI discovery. Engineering application behavior is unchanged. Candidates remain unsigned and subject to existing dependency security gates. See Native_Platform_Validation.md for exact scope.
