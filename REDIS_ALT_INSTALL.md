# 🔧 Redis安装 - 无Chocolatey方案

## 方案A: 使用Docker（推荐，如果有Docker）⭐

```powershell
# 启动Docker Desktop
# 然后运行�?
docker run -d -p 6379:6379 --name superagent-redis redis:7-alpine

# 验证
docker ps

# 测试
docker exec -it superagent-redis redis-cli ping
```

---

## 方案B: 直接下载Redis（最简单）⭐⭐

### 步骤1: 下载Redis

**方式1: 使用PowerShell下载**
```powershell
# 创建目录
New-Item -ItemType Directory -Path "C:\Redis" -Force

# 下载Redis
Invoke-WebRequest -Uri "https://github.com/tporadowski/redis/releases/download/v3.2.100/Redis-x64-3.2.100.zip" -OutFile "C:\Redis\redis.zip"

# 解压
Expand-Archive -Path "C:\Redis\redis.zip" -DestinationPath "C:\Redis" -Force
```

**方式2: 手动下载**
1. 访问：https://github.com/tporadowski/redis/releases
2. 下载 `Redis-x64-3.2.100.zip`（最新版本）
3. 解压�?`C:\Redis\`

### 步骤2: 启动Redis

```powershell
cd C:\Redis

# 启动Redis
.\redis-server.exe
```

### 步骤3: 验证（新开PowerShell�?

```powershell
cd C:\Redis
.\redis-cli.exe ping
```

**返回 `PONG` = 成功�?* �?

### 步骤4: 添加到PATH（可选）

```powershell
# 临时添加（当前窗口有效）
$env:Path += ";C:\Redis"

# 永久添加
[Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Redis", "User")
```

---

## 方案C: 安装Chocolatey后再安装Redis

### 步骤1: 安装Chocolatey

�?*管理员身�?*运行PowerShell�?

```powershell
Set-ExecutionPolicy Bypass -Scope Process -Force
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
```

### 步骤2: 安装Redis

```powershell
choco install redis-64 -y
```

### 步骤3: 启动Redis

```powershell
redis-server
```

---

## 🎯 推荐方案对比

| 方案 | 优点 | 缺点 | 推荐�?|
|------|------|------|--------|
| **直接下载** | 最简单，无需额外工具 | 需手动更新 | ⭐⭐�?|
| **Docker** | 环境隔离，易管理 | 需要Docker | ⭐⭐�?|
| **Chocolatey** | 方便更新和包管理 | 需要先安装Chocolatey | ⭐⭐ |

---

## �?快速开始（直接下载法）

### 一键安装脚�?

```powershell
# 创建安装脚本
$redisScript = @'
$redisDir = "C:\Redis"
$zipUrl = "https://github.com/tporadowski/redis/releases/download/v3.2.100/Redis-x64-3.2.100.zip"

Write-Host "正在安装Redis..." -ForegroundColor Cyan

# 创建目录
New-Item -ItemType Directory -Path $redisDir -Force | Out-Null

# 下载
Write-Host "下载Redis..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $zipUrl -OutFile "$redisDir\redis.zip" -UseBasicParsing

# 解压
Write-Host "解压文件..." -ForegroundColor Yellow
Expand-Archive -Path "$redisDir\redis.zip" -DestinationPath $redisDir -Force

# 启动Redis
Write-Host "启动Redis..." -ForegroundColor Green
Start-Process -FilePath "$redisDir\redis-server.exe" -WindowStyle Normal

# 等待启动
Start-Sleep -Seconds 2

# 测试连接
$test = & "$redisDir\redis-cli.exe" ping 2>$null
if ($test -eq "PONG") {
    Write-Host "�?Redis安装成功�? -ForegroundColor Green
    Write-Host "Redis已启动，窗口请保持打开" -ForegroundColor Cyan
} else {
    Write-Host "�?Redis启动失败" -ForegroundColor Red
}
'@

# 执行安装
$redisScript | Invoke-Expression
```

**将上面的代码复制到PowerShell中运行即可！**

---

## 📝 完成后验�?

### 1. 检查Redis运行

```powershell
# 如果添加了PATH
redis-cli ping

# 或者使用完整路�?
C:\Redis\redis-cli.exe ping
```

### 2. 重启Sand Agent

在项目目录：
```powershell
# 停止当前服务（Ctrl+C�?
cargo run
```

### 3. 测试会话持久�?

```powershell
# 创建会话
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"test-persist","messages":[{"role":"user","content":[{"type":"text","data":"测试持久�?}]}]}'

# 查看Redis数据
C:\Redis\redis-cli.exe
> KEYS *
> GET "session:test-persist"
> exit

# 重启服务（Ctrl+C 然后 cargo run�?

# 再次查询
Invoke-WebRequest -Uri "http://localhost:3000/chat/test-persist"
```

---

## 🆘 故障排查

### 问题1: 下载失败

**解决方案**：使用浏览器手动下载
1. 访问：https://github.com/tporadowski/redis/releases
2. 下载 `Redis-x64-3.2.100.zip`
3. 解压�?`C:\Redis\`
4. 运行 `C:\Redis\redis-server.exe`

### 问题2: 端口被占�?

```powershell
# 查找占用进程
netstat -ano | findstr :6379

# 结束进程
taskkill /PID <进程ID> /F

# 或修改端�?
cd C:\Redis
.\redis-server.exe --port 6380
```

### 问题3: 无法连接Redis

```powershell
# 检查Redis是否运行
tasklist | findstr redis

# 重新启动
cd C:\Redis
.\redis-server.exe
```

---

## 🎁 验证成功的标�?

- �?Redis窗口显示 `Ready to accept connections`
- �?`redis-cli ping` 返回 `PONG`
- �?Super Agent启动无Redis警告
- �?会话数据可以持久�?

---

## 🚀 推荐操作顺序

1. **复制"一键安装脚�?**
2. **粘贴到PowerShell运行**
3. **看到"Redis安装成功"**
4. **保持Redis窗口打开**
5. **重启 `cargo run`**
6. **测试持久化功�?*

---

**选择上面的方案开始安装吧！推荐使�?一键安装脚�?�?* 🚀
