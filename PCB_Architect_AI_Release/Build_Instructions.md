# Build and signing instructions - version 0.1.0

End users must use a tested installer; these instructions are for maintainers. No native artifact is validated merely by a successful compilation. Use the manual **Controlled release candidate** GitHub Actions workflow after committing/reviewing this work. It uploads private workflow artifacts and never publishes a release. A clean checkout needs Node24/npm, stable Rust edition2024, and Tauri prerequisites: https://v2.tauri.app/start/prerequisites/ . Both Cargo.lock files and frontend/package-lock.json are required.

```
npm ci --prefix frontend
npm run build:desktop --prefix frontend
cd desktop
node ../frontend/node_modules/@tauri-apps/cli/tauri.js build --bundles app,dmg --config tauri.ci.conf.json
```

The shown bundle types are for macOS. On Windows use `--bundles nsis,msi`; on Linux `--bundles appimage,deb,rpm`. Do not execute POSIX quoting blindly in PowerShell; CI provides its native command. ARM64 Windows is deferred pending a real runner and WebView2 testing. macOS Intel and Apple Silicon build on their respective native runners. Linux build/runtime requires WebKitGTK4.1, GTK3, D-Bus/Secret Service; Ubuntu24.04 is the proposed CI target, not a tested distribution. No universal Linux compatibility claim is made.

## Signing and publication

All default candidate builds are UNSIGNED and UNNOTARIZED. No automatic updater or public publishing is enabled. Never invent a certificate or bypass operating-system protections globally.

For Apple distribution use an actual Developer ID certificate from protected CI secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`), and notarization credentials (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`, or supported App Store Connect API credentials). These must be mapped to a reviewed signing job using Tauri's documented notarization flow: https://v2.tauri.app/distribute/sign/macos/ . Verify `codesign --verify --deep --strict`, `spctl --assess`, and `xcrun stapler validate` on the produced app/DMG. This workflow does not currently import a certificate or notarize.

Windows requires an actual certificate/key or cloud signing service; supply Tauri's `bundle.windows.signCommand` via a reviewed local/CI configuration overlay and secure signing service. Never put passwords in a committed overlay. See https://v2.tauri.app/distribute/sign/windows/ . Verify Authenticode and test SmartScreen on a clean Windows10/11 VM; an unsigned candidate is not a signed release.

Updates are manual: stop the old app, verify the new artifact hash/signature, back up data, install over the existing application, launch and verify projects. Keep bundle ID `com.pcbarchitect.ai`; never delete its data folder during update/uninstall. Desktop makes a consistent pre-migration SQLite backup each existing-data launch. Restore only with the app fully stopped, retaining the failed DB separately. No development DB is imported automatically.

Third-party dependency license/notice audit remains a public-distribution gate. The root MIT license now matches the existing Cargo license declaration. Bundled third-party notices and the generated license inventory still require the maintainer’s distribution review.

The manual workflow offers opt-in signing inputs. Configure the protected `release-candidate` GitHub environment and the documented Apple secrets, or `PCB_WINDOWS_SIGN_COMMAND` for a reviewed Windows credential-store/cloud signer. The portable native_build.py helper fails if requested credentials are missing and does not print secret values. No signing was performed in this task. Signing commands must reference protected credential stores/environment variables rather than embed passwords. No public-release upload occurs.

## Windows/Linux native workflow, 10 November 2026

`.github/workflows/native-installers.yml` builds Windows x64 on Windows Server 2022 and Linux x64 on Ubuntu 22.04. A reviewed push to `ci/native-installers-*` triggers native tests and packaging, without publishing a Release. Native candidates are unsigned. The separate `native-installer-acceptance.yml` can validate an existing native build artifact without recompilation; supply the original build run ID and use a ref containing the reviewed acceptance workflow. Its default run ID is historical and its artifacts expire after 14 days.

Build run `42733103999` produced all five installers. Final acceptance run `42739461987` passed installed NSIS/DEB lifecycle checks for the unchanged packages. See Native_Platform_Validation.md and Validation/native-build-provenance.json. MSI/AppImage/RPM runtime acceptance and broader clean-machine testing remain separate. GitHub authentication must authorize repository/workflow access; never paste tokens into code or chat.
