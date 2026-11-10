# Windows x64 — version 0.1.0 test candidates

Actual EXE/NSIS and MSI installers are in `installers/`. Both were built on Windows Server 2022 CI. The EXE was installed and the application passed two launch/restart/shutdown cycles, unauthenticated API denial and database integrity/backup checks. MSI installation, Windows 10/11 clean desktop acceptance and ARM64 are not validated.

Verify the SHA-256 against `../Checksums_SHA256.txt`, then run the EXE and follow its installation prompts. Start **PCB Architect AI** from the application shortcut. Rust, Node and npm are not needed by end users. WebView2 is required; the bootstrapper may need internet access if it is absent.

The first-run screen offers provider configuration, a first project or Skip. Manual work needs no API key. Installation does not make paid AI requests. Provider calls may incur charges when explicitly requested. Project data lives in the OS-managed application-data folder and is separate from the installed program.

These candidates are unsigned. No Authenticode/SmartScreen approval is claimed. Existing security gates, including SQLite advisory review, remain; use trusted local data only. See `../Native_Platform_Validation.md` and the release report before distribution.
