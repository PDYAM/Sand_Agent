# API 测试脚本

$baseUrl = "http://localhost:3000"

Write-Host "🧪 Super Agent Gateway API 测试" -ForegroundColor Cyan
Write-Host ""

# 测试1: 健康检查
Write-Host "测试1: 健康检查" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$baseUrl/health" -UseBasicParsing
    if ($response.StatusCode -eq 200 -and $response.Content -eq "OK") {
        Write-Host "✅ 健康检查通过" -ForegroundColor Green
    } else {
        Write-Host "❌ 健康检查失败" -ForegroundColor Red
    }
} catch {
    Write-Host "❌ 无法连接到服务器" -ForegroundColor Red
    Write-Host "请确保服务正在运行: cargo run" -ForegroundColor Yellow
    exit
}
Write-Host ""

# 测试2: 系统状态
Write-Host "测试2: 系统状态" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$baseUrl/status" -UseBasicParsing | ConvertFrom-Json
    Write-Host "✅ 状态: $($response.status)" -ForegroundColor Green
    Write-Host "   版本: $($response.version)" -ForegroundColor Gray
    Write-Host "   模式: $($response.mode)" -ForegroundColor Gray
} catch {
    Write-Host "❌ 状态查询失败" -ForegroundColor Red
}
Write-Host ""

# 测试3: 基础聊天
Write-Host "测试3: 基础聊天接口" -ForegroundColor Yellow
try {
    $body = @{
        session_id = "test-session-123"
        messages = @(
            @{
                role = "user"
                content = @(
                    @{ type = "text"; data = "你好，请介绍一下你自己" }
                )
            }
        )
    } | ConvertTo-Json -Depth 3

    $response = Invoke-WebRequest -Uri "$baseUrl/chat" `
        -Method POST `
        -ContentType "application/json" `
        -Body $body `
        -UseBasicParsing

    $result = $response.Content | ConvertFrom-Json

    Write-Host "✅ 聊天接口正常" -ForegroundColor Green
    Write-Host "   Session: $($result.session_id)" -ForegroundColor Gray
    Write-Host "   回复: $($result.reply.Substring(0, [Math]::Min(50, $result.reply.Length)))..." -ForegroundColor Gray
} catch {
    Write-Host "❌ 聊天接口失败" -ForegroundColor Red
    Write-Host $_.Exception.Message -ForegroundColor Gray
}
Write-Host ""

# 测试4: 会话历史
Write-Host "测试4: 会话历史" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$baseUrl/chat/test-session-123" -UseBasicParsing | ConvertFrom-Json
    Write-Host "✅ 会话历史查询成功" -ForegroundColor Green
    Write-Host "   消息数: $($response.messages.Count)" -ForegroundColor Gray
} catch {
    Write-Host "❌ 会话历史查询失败" -ForegroundColor Red
}
Write-Host ""

Write-Host "🎉 测试完成！" -ForegroundColor Green
Write-Host ""
Write-Host "提示: 以上测试使用模拟数据，如需测试真实AI对话，" -ForegroundColor Cyan
Write-Host "      请在 .env 文件中配置有效的阿里云 API Key" -ForegroundColor Gray
