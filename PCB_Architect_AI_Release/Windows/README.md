# Windows x64 - BLOCKED

No Windows installer was generated or tested on this Apple Silicon host. installers/ intentionally contains no placeholder executable.

The manual release-candidate CI job on windows-2022 targets x86_64-pc-windows-msvc and requests NSIS setup EXE + MSI. Install Windows10/11, WebView2 and the actual candidate in a clean VM; test per-user setup, Start Menu, optional Desktop shortcut, launch, first run, persistence, export, shutdown, upgrade and uninstall without deleting data. Validate hashes and any real Authenticode signature. Default candidates are unsigned; no certificate/publisher identity is invented. ARM64 requires a supported native runner and separate testing.

See ../Build_Instructions.md. This is build preparation, not a successful Windows release.
