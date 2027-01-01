# Linux x64 — version 0.1.0 test candidates

Actual AppImage, DEB and RPM files are in `AppImage/`, `Debian/` and `RPM/`. Built on Ubuntu 22.04 x64. DEB installation and two installed-app lifecycle cycles passed under Xvfb/D-Bus. AppImage/RPM execution and other distributions are not validated.

For the tested Debian-family package, verify SHA-256 against `../Checksums_SHA256.txt`, then install from its folder:

```sh
sudo apt install './PCB Architect AI_0.1.0_amd64.deb'
```

Launch **PCB Architect AI** from the applications menu. WebKitGTK 4.1, GTK3, D-Bus and Secret Service dependencies are declared. A functioning Secret Service is needed to save AI credentials; manual engineering remains available when credential storage is unavailable. End users do not need Rust/Node/npm.

AppImage may be marked executable with the file manager or `chmod +x`, but its runtime and FUSE compatibility still require acceptance on the intended distro. RPM is for a compatible RPM-based distribution and has not been installation-tested here. Do not install it through apt.

Packages are unsigned test candidates. SQLite and Linux GLib security review remain public-release gates; do not open untrusted DB/WAL files. Review `../Native_Platform_Validation.md` and the release report before distribution.
