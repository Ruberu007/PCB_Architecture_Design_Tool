# macOS 0.1.0 candidate

Apple Silicon and Intel are separate targets. Consult ../Release_Validation_Report.md and ../Release_Manifest.json for actual artifacts and tests; only files listed there exist. An app compile, an app bundle, DMG creation, copying to Applications, Dock launch, restart and notarization are separate checks.

This host has Apple Silicon and Command Line Tools, no full Xcode or Developer ID/notarization credentials. Native ARM64 build attempts are recorded. Intel builds require the macos-15-intel CI runner. Default candidates are unsigned/unnotarized (or ad-hoc signed by native tooling), not a verified Developer ID public release. No Gatekeeper bypass is instructed or performed. No automatic updates are enabled.

See ../Build_Instructions.md for native builds/signing. Preserve ~/Library/Application Support/com.pcbarchitect.ai during upgrades. Development acceptance may use the explicit debug-only PCB_DESKTOP_TEST_DATA override with a disposable directory and a separate release-test credential entry; production builds ignore it.
