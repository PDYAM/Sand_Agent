# 📦 Redis安装指南 - Windows

## 🎯 目标
安装Redis并启用会话持久化功能

---

## 方案A: 使用Chocolatey（推荐，最简单）

### 步骤1: 安装Redis

```powershell
# 检查是否已安装Chocolatey
choco --version

# 如果未安装，先安装Chocolatey（管理员PowerShell�?
Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# 安装Redis
choco install redis-64

# 验证安装
redis-cli --version
```

### 步骤2: 启动Redis

```powershell
# 方式A: 直接启动（前台运行）
redis-server

# 方式B: 后台启动
Start-Process redis-server -WindowStyle Hidden

# 方式C: 注册为Windows服务（开机自启）
redis-server --service-install
redis-server --service-start
```

### 步骤3: 验证Redis运行

```powershell
# 新开PowerShell窗口
redis-cli ping

# 应该返回: PONG
```

---

## 方案B: 使用Docker（如果有Docker�?

```powershell
# 拉取Redis镜像
docker pull redis:7-alpine

# 运行Redis容器
docker run -d -p 6379:6379 --name superagent-redis redis:7-alpine

# 验证
docker ps
docker exec -it superagent-redis redis-cli ping
```

---

## 方案C: 手动安装（无Chocolatey�?

### 步骤1: 下载Redis

1. 访问：https://github.com/tporadowski/redis/releases
2. 下载最新的 `.zip` 文件（如 Redis-x64-3.2.100.zip�?
3. 解压�?`C:\Program Files\Redis\`

### 步骤2: 启动Redis

```powershell
cd "C:\Program Files\Redis\"
.\redis-server.exe
```

### 步骤3: 添加到PATH（可选）

```powershell
# 添加到系统PATH
$env:Path += ";C:\Program Files\Redis\"

# 永久添加
[System.Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Program Files\Redis\", [System.EnvironmentVariableTarget]::User)
```

---

## �?验证安装成功

### 1. 检查Redis运行
```powershell
# 查看进程
tasklist | findstr redis

# 测试连接
redis-cli ping
```

### 2. 重启Sand Agent
```powershell
# 停止当前服务（Ctrl+C�?
cargo run
```

### 3. 查看日志
启动时应该看到正常的日志�?*不再有Redis警告**�?
```
�?Sand Agent 已启�?
📡 监听地址: http://127.0.0.1:3000
```

---

## 🧪 测试会话持久�?

### 测试1: 创建会话
```powershell
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"persist-test","messages":[{"role":"user","content":[{"type":"text","data":"我叫小明"}]}]}'
```

### 测试2: 查看Redis中的数据
```powershell
# 连接Redis
redis-cli

# 查看所有key
KEYS *

# 查看会话数据
GET "session:persist-test"

# 退�?
exit
```

### 测试3: 重启服务后查�?
```powershell
# 停止服务（Ctrl+C�?
# 重新启动
cargo run

# 查询会话历史
Invoke-WebRequest -Uri "http://localhost:3000/chat/persist-test"
```

**如果返回了历史消息，说明持久化成功！** �?

---

## 🔧 Redis常用命令

### 启动/停止
```powershell
# 启动
redis-server

# 后台启动
redis-server --daemonize yes

# 停止
redis-cli shutdown
```

### 数据管理
```powershell
# 连接Redis
redis-cli

# 查看所有key
KEYS *

# 查看特定key
GET "session:xxx"

# 删除key
DEL "session:xxx"

# 清空所有数�?
FLUSHALL

# 查看信息
INFO

# 查看内存使用
INFO memory
```

### 监控
```powershell
# 实时监控命令
redis-cli MONITOR

# 查看慢查�?
redis-cli SLOWLOG GET 10
```

---

## ⚙️ Redis配置优化

### 配置文件位置
- Windows: `C:\Program Files\Redis\redis.windows.conf`

### 推荐配置

```ini
# 最大内存限�?
maxmemory 256mb

# 内存策略：LRU淘汰
maxmemory-policy allkeys-lru

# 持久化：RDB快照
save 900 1
save 300 10
save 60 10000

# AOF持久化（更安全）
appendonly yes
appendfsync everysec

# 密码保护（可选）
requirepass your_password
```

### 应用配置
```powershell
# 复制配置文件
cp redis.windows.conf redis.conf

# 编辑配置
notepad redis.conf

# 使用配置启动
redis-server redis.conf
```

---

## 🛠�?故障排查

### 问题1: 端口被占�?
```powershell
# 查找占用6379端口的进�?
netstat -ano | findstr :6379

# 结束进程
taskkill /PID <进程ID> /F

# 或修改端�?
redis-server --port 6380
```

### 问题2: 服务无法启动
```powershell
# 查看错误日志
redis-server --loglevel verbose

# 检查配置文�?
redis-server --test-memory 1
```

### 问题3: 连接被拒�?
```powershell
# 检查Redis是否运行
tasklist | findstr redis

# 重启Redis
redis-server --service-stop
redis-server --service-start
```

---

## 🎯 快速启动脚�?

创建 `start-redis.ps1`�?
```powershell
Write-Host "Starting Redis..." -ForegroundColor Green

$redisProcess = Get-Process redis-server -ErrorAction SilentlyContinue

if ($redisProcess) {
    Write-Host "Redis is already running (PID: $($redisProcess.Id))" -ForegroundColor Yellow
} else {
    Start-Process redis-server -WindowStyle Hidden
    Start-Sleep -Seconds 2

    $test = redis-cli ping 2>$null
    if ($test -eq "PONG") {
        Write-Host "Redis started successfully!" -ForegroundColor Green
    } else {
        Write-Host "Failed to start Redis" -ForegroundColor Red
    }
}
```

使用�?
```powershell
.\start-redis.ps1
```

---

## 📊 验证持久化成�?

### 完整测试流程

```powershell
# 1. 启动Redis
redis-server

# 2. 新开窗口，测试存�?
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"test-persist","messages":[{"role":"user","content":[{"type":"text","data":"测试持久�?}]}]}'

# 3. 查看Redis数据
redis-cli
> KEYS *
> GET "session:test-persist"
> exit

# 4. 重启Sand Agent（Ctrl+C 然后 cargo run�?

# 5. 查询会话历史
Invoke-WebRequest -Uri "http://localhost:3000/chat/test-persist"

# 6. 如果返回历史数据，持久化成功！✅
```

---

## 🎁 额外工具

### Redis GUI客户�?
- **RedisInsight**: https://redis.com/redis-enterprise/redis-insight/
- **Another Redis Desktop Manager**: https://github.com/qishibo/AnotherRedisDesktopManager

### 使用RedisInsight查看数据
1. 下载并安装RedisInsight
2. 连接�?`localhost:6379`
3. 浏览 `session:*` key
4. 查看JSON格式的会话数�?

---

## 🎉 完成�?

�?Redis安装完成
�?会话持久化启�?
�?重启服务后历史保�?
�?数据可视化工具可�?

---

**现在按照上面的步骤安装Redis，然后重启服务即可启用会话持久化�?* 🚀
