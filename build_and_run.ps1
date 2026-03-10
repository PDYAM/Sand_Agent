# 编译并运行项目

Write-Host "🔨 开始编译 Super Agent Gateway..." -ForegroundColor Cyan
Write-Host ""

# 清理之前的构建
Write-Host "1. 清理构建缓存..." -ForegroundColor Yellow
cargo clean

# 编译项目
Write-Host "2. 编译项目..." -ForegroundColor Yellow
$buildResult = cargo build 2>&1

# 显示编译结果
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ 编译成功！" -ForegroundColor Green
    Write-Host ""

    # 运行项目
    Write-Host "🚀 启动服务..." -ForegroundColor Green
    Write-Host "按 Ctrl+C 停止服务" -ForegroundColor Gray
    Write-Host ""
    cargo run
} else {
    Write-Host "❌ 编译失败！" -ForegroundColor Red
    Write-Host ""
    Write-Host "错误信息：" -ForegroundColor Red
    $buildResult | Select-String "error" | Select-Object -First 20
    Write-Host ""
    Write-Host "完整错误：" -ForegroundColor Yellow
    $buildResult | Out-File build_errors.txt
    Write-Host "错误已保存到 build_errors.txt" -ForegroundColor Gray
}
