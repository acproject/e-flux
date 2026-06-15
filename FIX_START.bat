@echo off
chcp 65001 >nul
cls

echo.
echo ========================================
echo   E-Flux - Quick Fix Start
echo ========================================
echo.

cd /d "%~dp0src-tauri"

echo [1/3] Stop old process...
taskkill /f /im e-flux.exe >nul 2>&1
timeout /t 1 /nobreak >nul

echo [2/3] Rebuild application...
cargo build 2>&1 | findstr "Finished error"

echo.
echo [3/3] Starting application...
echo.
echo ========================================
echo   FIXED: Module import issue resolved
echo   - Using window.__TAURI__ global API
echo   - Check console (F12) for debug logs
echo ========================================
echo.

cargo run

pause
