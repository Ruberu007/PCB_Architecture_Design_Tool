# Native platform validation — 10 November 2026

Version 0.1.0. Actual native binaries, no cross-compiled placeholders.

| Platform | Built | Installed-app checks | Remaining acceptance |
| --- | --- | --- | --- |
| Windows x64, Windows Server 2022 runner | EXE/NSIS, MSI | NSIS install; two visible-window launches; 401 API denial; close exits backend; DB integrity; restart backup | MSI install, Windows 10/11 clean desktop, signing, upgrade/uninstall |
| Linux x64, Ubuntu 22.04 runner | AppImage, DEB, RPM | apt/DEB install; two visible-window launches under Xvfb/D-Bus; 401 API denial; close exits backend; DB integrity; restart backup | AppImage/RPM runtime, other distros, signing, upgrade/uninstall |
| macOS Apple Silicon | App, DMG from previous phase | Installed GUI launch/onboarding/close; earlier persistence/credentials/export tests | Developer ID/notarization, clean-machine quarantine/upgrade |
| macOS Intel / Windows ARM64 | None | None | Native builds and acceptance |

Original build: https://github.com/Ruberu007/PCB_Architecture_Design_Tool/actions/runs/42733103999

Final successful installed-app acceptance: https://github.com/Ruberu007/PCB_Architecture_Design_Tool/actions/runs/42739461987

Both native platforms passed 209 Rust tests (5 ignored), 102 frontend tests (12 skipped), frontend lint and production desktop build. Original source commit: `144d253afff852d34d0c0a2815a27af5ea027ef0`. Acceptance fixes changed CI/test harnesses only. The original Linux job's post-build executable-discovery failure remains in its historical log; the unchanged packages passed the later acceptance run.

`Validation/native-build-provenance.json` records hashes and build/acceptance lineage. Each platform has its original file manifest, GitHub ZIP digest receipt and smoke result. These are automated native window/process/HTTP/database checks, not visual/electrical or paid-provider validation. No public Release was published. Workflow artifacts have 14-day retention; local installers persist.

Public release remains gated by the existing SQLite/SQLx and Linux GLib advisory review, trusted developer signing and remaining OS/installer-format acceptance. All original 543 protected data/project/QA files remain unchanged. Real API credentials were not used.

## Separate repository lint result

Project checks run 42739462215 failed under Clippy 1.99.0 on three pre-existing style warnings in unchanged production code (two needless closure borrows and one single-element loop). Native builds, 209 Rust tests per platform and installed-app acceptance passed. The earlier release-phase Clippy pass used the earlier toolchain. Strict repository lint is not reported as green.
