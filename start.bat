@echo off
chcp 65001 >nul
cls

echo ========================================
echo   E-Flux 系统监控 - 快速启动
echo ========================================
echo.

cd /d "%~dp0src-tauri"

echo [1/2] 正在编译应用...
cargo build 2>&1 | findstr "Finished error"

echo.
echo [2/2] 正在启动应用...
echo.
echo 💡 提示：
echo    - 应用启动后，点击"刷新状态"按钮
echo    - 或等待 5 秒自动刷新
echo    - 控制台会显示详细的监控数据
echo.
echo ========================================
echo.

cargo run

pause
