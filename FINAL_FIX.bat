@echo off
chcp 65001 >nul
cls

echo.
echo ========================================
echo   E-Flux - Fixed Version Start
echo ========================================
echo.

cd /d "%~dp0src-tauri"

echo [1/3] Stop old process...
taskkill /f /im e-flux.exe >nul 2>&1
timeout /t 2 /nobreak >nul

echo [2/3] Build application...
cargo build 2>&1 | findstr "Finished error"

echo.
echo [3/3] Starting fixed application...
echo.
echo ========================================
echo   FIXES APPLIED:
echo   - Module import error resolved
echo   - Tauri API initialization added
echo   - DOMContentLoaded event handler
echo   - Debug logging enabled
echo ========================================
echo.
echo   IMPORTANT:
echo   - Press F12 to open DevTools
echo   - Check Console for [DEBUG] messages
echo   - Verify Tauri API loaded
echo ========================================
echo.

cargo run

pause
