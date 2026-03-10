# Quick Build Check Script

Write-Host "Checking compilation status..." -ForegroundColor Cyan
Write-Host ""

$cargoResult = cargo check 2>&1

# Check if successful
if ($LASTEXITCODE -eq 0) {
    Write-Host "Build check passed!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Congratulations! Code has been fixed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Cyan
    Write-Host "  1. Run: cargo run" -ForegroundColor White
    Write-Host "  2. Test: curl http://localhost:3000/health" -ForegroundColor White
} else {
    $errors = $cargoResult | Select-String "error\[E[0-9]+\]"

    Write-Host "Still has $($errors.Count) compilation errors" -ForegroundColor Red
    Write-Host ""

    # Show first 10 errors
    Write-Host "First 10 errors:" -ForegroundColor Yellow
    $cargoResult | Select-String "error\[E[0-9]+\]" -Context 0,2 | Select-Object -First 10 | ForEach-Object {
        Write-Host $_.ToString() -ForegroundColor Red
    }

    Write-Host ""
    Write-Host "Full info saved, run: Get-Content cargo_check.log" -ForegroundColor Gray
    $cargoResult | Out-File cargo_check.log
}

Write-Host ""
Write-Host "Press any key to continue..."
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
