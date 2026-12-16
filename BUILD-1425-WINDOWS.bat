@echo off
setlocal EnableExtensions
cd /d "%~dp0"
echo ==========================================
echo       BXZ-LANG 1.4.2 - BUILD 1425
echo ==========================================
where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Rust Cargo is not installed or not in PATH.
  echo Install Rust from https://rustup.rs and reopen this terminal.
  exit /b 1
)
cargo clean
if errorlevel 1 exit /b 1
cargo test
if errorlevel 1 exit /b 1
cargo build --release
if errorlevel 1 exit /b 1
if not exist dist mkdir dist
copy /y target\release\bxz.exe dist\bxz.exe >nul
if errorlevel 1 exit /b 1
if exist assets xcopy /e /i /y assets dist\assets >nul
if exist examples xcopy /e /i /y examples dist\examples >nul
copy /y README.md dist\README.md >nul
copy /y RELEASE-1.4.2.md dist\RELEASE-1.4.2.md >nul
echo.
echo [OK] EXE: dist\bxz.exe
echo [NEXT] Open installer\BXZ-LANG-1.4.2-1425.iss with Inno Setup to create setup.
exit /b 0
