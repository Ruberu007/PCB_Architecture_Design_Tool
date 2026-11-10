# Linux x64 - BLOCKED

No Linux installer was generated or tested on this macOS host. AppImage/ and Debian/ contain no placeholder packages.

The manual ubuntu-24.04 CI job targets x86_64-unknown-linux-gnu and requests AppImage, DEB and RPM. It installs WebKitGTK4.1, GTK3 build dependencies, D-Bus/libsecret and bundler tools. Runtime needs a graphical desktop, a working Secret Service credential store and compatible WebKitGTK/GTK; AppImage may need FUSE. Validate on the chosen distribution, including launcher, permissions, native Save dialog, key persistence, restart, existing-data upgrade and uninstall. Other distributions/architectures are unvalidated. No single package is claimed universal.

See ../Build_Instructions.md. Prepared CI is not a completed Linux build.
