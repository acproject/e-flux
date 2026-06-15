# E-Flux Startup Script
$ErrorActionPreference = "Continue"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  E-Flux System Agent - Starting" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Stop old process
Write-Host "[1/3] Stopping old processes..." -ForegroundColor Yellow
Get-Process -Name "e-flux" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Write-Host "    [OK] Old processes stopped" -ForegroundColor Green

# Build application
Write-Host "[2/3] Building application..." -ForegroundColor Yellow
Set-Location "$PSScriptRoot\src-tauri"

# Run cargo build and wait for completion
& cargo build
$buildExitCode = $LASTEXITCODE

if ($buildExitCode -eq 0) {
    Write-Host "    [OK] Build successful" -ForegroundColor Green
} else {
    Write-Host "    [ERROR] Build failed with exit code $buildExitCode" -ForegroundColor Red
    Read-Host "Press Enter to exit"
    exit 1
}

# Start application
Write-Host "[3/3] Starting application..." -ForegroundColor Yellow
Write-Host ""
Write-Host "Tips:" -ForegroundColor Cyan
Write-Host "   - Click 'Refresh Status' button to see monitoring data" -ForegroundColor Cyan
Write-Host "   - Or wait 5 seconds for auto-refresh" -ForegroundColor Cyan
Write-Host "   - Console will show detailed debug logs" -ForegroundColor Cyan
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Run the application
& cargo run

Read-Host "Press Enter to exit"
