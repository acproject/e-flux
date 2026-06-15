@echo off
chcp 65001 >nul
cls

echo.
echo ========================================
echo   E-Flux - Quick Start
echo ========================================
echo.

cd /d "%~dp0src-tauri"

echo [Step 1] Stop old process...
taskkill /f /im e-flux.exe >nul 2>&1

echo [Step 2] Build application (this may take 2-5 minutes)...
cargo build

echo.
echo [Step 3] Starting application...
echo.
echo ========================================
echo   Tips:
echo   - Click "Refresh Status" button
echo   - Or wait 5 seconds for auto-refresh
echo   - Check console for debug logs
echo ========================================
echo.

cargo run

pause
