@echo off
chcp 65001 >nul
cls

echo.
echo ========================================
echo   E-Flux - Debug Mode
echo ========================================
echo.

cd /d "%~dp0src-tauri"

echo [1/3] Stop old process...
taskkill /f /im e-flux.exe >nul 2>&1
timeout /t 2 /nobreak >nul

echo [2/3] Build application...
cargo build 2>&1 | findstr "Finished error"

echo.
echo [3/3] Starting in debug mode...
echo.
echo ========================================
echo   IMPORTANT:
echo   - Open browser DevTools (F12)
echo   - Check Console tab for debug logs
echo   - Look for [DEBUG] messages
echo ========================================
echo.

cargo run

pause
