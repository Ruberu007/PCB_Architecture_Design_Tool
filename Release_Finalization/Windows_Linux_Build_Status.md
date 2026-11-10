# Windows and Linux native builds — 10 November 2026

The user authorized a build branch and GitHub Actions execution. The current machine is Apple Silicon macOS, without Windows/Linux virtual machines or a container engine. No Windows/Linux installer has yet been built or validated.

## Prepared workflow

`.github/workflows/native-installers.yml` runs on explicit dispatch or a push to `ci/native-installers-*`. It does not publish GitHub Releases, enable an updater, or change engineering logic.

- Windows Server 2022 x64 runner: EXE/NSIS and MSI; install the NSIS package into a disposable location, then launch the installed executable twice.
- Ubuntu 22.04 x64 runner: AppImage, DEB and RPM; install the DEB and launch it under Xvfb and an isolated D-Bus session. Building on 22.04 avoids requiring a newer glibc than necessary; it does not guarantee all Linux distributions.
- Both runners: frontend lint/tests, workspace Rust tests, production desktop build, package checksums, per-platform artifacts with 14-day retention.
- Smoke checks: visible native window, 401 responses without desktop session credentials, closing the main window exits the backend, application DB integrity, restart and pre-migration backup. Linux XDG variables isolate test data. Windows uses its actual OS known-folder path on a disposable CI user and refuses any existing application-data directory. No AI requests or real project data.

These are automated lifecycle checks, not visual acceptance, real-provider tests, or a clean-machine compatibility certification. MSI installation and AppImage/RPM runtime acceptance remain separate checks even when all packages compile. Candidates are unsigned; SQLite advisory review from the existing release report remains a public release gate.

## Authentication and execution

Authenticate using GitHub's normal browser/device login on this Mac. Never paste a token into chat or commit it. GitHub access must allow repository contents, Actions and workflow changes. An organization may require its own authorization.

After authentication, push only the reviewed workflow, smoke script and this status document on a new `ci/native-installers-*` branch. Push triggers the build; no public release is created. Download actual successful native artifacts, inspect smoke results, and update the release manifest only after build results are available. Do not relabel the existing macOS-only candidate ZIP as a completed cross-platform release.

## Local validation

Workflow YAML parsed using Ruby's YAML parser. Both native build helper dry runs passed. Python smoke script compiles locally; Windows/Linux execution requires the corresponding native CI runner. Initial HTTPS repository access failed because no usable GitHub login was available. SSH failed closed because no verified host key was configured. No TLS or SSH verification bypass was used.

## Native test portability correction

The first full Linux run reached the workspace tests and exposed a macOS-only `/private/tmp` path in an existing persistence test. Active persistence fixtures now use the operating-system temp directory and forward-slash SQLite URLs. Disposable DB cleanup retries bounded permission/sharing failures so asynchronous pool shutdown can release Windows handles. No production code, schema or test assertion was weakened. Native CI remains the acceptance gate.
