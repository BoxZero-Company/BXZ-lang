# BXZ-LANG 1.4.2 — Build 1425

This is a packaging/release build of the existing 1.4.2 source. The language
implementation and runtime behavior are intentionally unchanged.

## Build the Windows executable
1. Install Rust stable with rustup: https://rustup.rs
2. Open `BUILD-1425-WINDOWS.bat`.
3. The executable is produced at `dist\bxz.exe`.

## Build the installer
1. Install Inno Setup 6.
2. Run `BUILD-1425-WINDOWS.bat` first.
3. Open `installer\BXZ-LANG-1.4.2-1425.iss` in Inno Setup and click Compile.
4. Installer output: `dist\BXZ-LANG-1.4.2-build-1425-Setup.exe`.

The installer installs to Program Files\BoxZero\BXZ-LANG, deploys application
and .bxz file icons, associates .bxz files (optional), and offers PATH
integration (optional). Uninstall removes the PATH entry and file association.

Version: 1.4.2
Build: 1425
Product file version: 1.4.2.1425
