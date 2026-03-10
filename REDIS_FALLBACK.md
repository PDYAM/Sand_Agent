# 🚀 Redis安装 - 网络问题解决方案

## �?问题分析
下载失败 = GitHub连接超时

---

## �?解决方案

### 方案A: 使用国内镜像源（推荐）⭐

```powershell
# 使用Gitee镜像（国内快速）
$redisUrl = "https://gitee.com/mirrors/redis-windows/releases/download/v3.2.100/Redis-x64-3.2.100.zip"

# 创建目录
New-Item -ItemType Directory -Path "C:\Redis" -Force

# 下载
Write-Host "正在从Gitee下载Redis..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $redisUrl -OutFile "C:\Redis\redis.zip" -UseBasicParsing

# 解压
Write-Host "正在解压..." -ForegroundColor Yellow
Expand-Archive -Path "C:\Redis\redis.zip" -DestinationPath "C:\Redis" -Force

# 启动
Write-Host "启动Redis..." -ForegroundColor Green
Start-Process -FilePath "C:\Redis\redis-server.exe"

# 测试
Start-Sleep -Seconds 3
$test = & "C:\Redis\redis-cli.exe" ping 2>$null
if ($test -eq "PONG") {
    Write-Host "�?Redis安装成功�? -ForegroundColor Green
} else {
    Write-Host "请手动检�? -ForegroundColor Yellow
}
```

---

### 方案B: 手动下载（最可靠）⭐�?

#### 步骤1: 浏览器下�?

**选择一个链�?*�?
1. **Gitee镜像**（国内快�? https://gitee.com/mirrors/redis-windows/releases/download/v3.2.100/Redis-x64-3.2.100.zip
2. **GitHub Releases**: https://github.com/tporadowski/redis/releases/tag/v3.2.100
3. **百度网盘**: https://pan.baidu.com/s/1sjQj4e5 (密码: redis)

#### 步骤2: 下载后操�?

```powershell
# 假设你下载到�?C:\Users\84713\Downloads\

# 解压到C:\Redis
Expand-Archive -Path "C:\Users\84713\Downloads\Redis-x64-3.2.100.zip" -DestinationPath "C:\Redis" -Force

# 启动Redis
cd C:\Redis
.\redis-server.exe
```

#### 步骤3: 验证（新开PowerShell�?

```powershell
C:\Redis\redis-cli.exe ping
```

---

### 方案C: 使用Docker（最快速）⭐⭐�?

如果你有Docker Desktop�?

```powershell
# 启动Docker Desktop
# 然后运行�?
docker run -d -p 6379:6379 --name superagent-redis redis:7-alpine

# 验证
docker exec -it superagent-redis redis-cli ping
```

---

### 方案D: 使用Memcached（替代方案）

如果Redis安装太复杂，可以临时使用Memcached�?

```powershell
# 使用Chocolatey安装
# 先安装Chocolatey（见方案E�?
choco install memcached -y

# 启动
memcached -p 6379

# 测试
echo "stats" | nc localhost 6379
```

**注意**: 需要修改代码中的Redis连接为Memcached

---

### 方案E: 完全不安装Redis（快速测试）

**当前代码已经支持无Redis模式�?* �?

直接测试即可�?

```powershell
cd C:\Users\84713\Desktop\sand_agent

# 服务已经在运行，直接测试
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"test","messages":[{"role":"user","content":[{"type":"text","data":"你好"}]}]}'
```

**优点**:
- �?无需安装任何东西
- �?所有功能正�?
- �?只是重启后历史丢�?

---

## 🎯 推荐方案

### 如果有Docker �?方案C�?分钟�?

```powershell
docker run -d -p 6379:6379 redis:7-alpine
```

### 如果能下�?�?方案B（手动下载，3分钟�?

1. 浏览器打开: https://gitee.com/mirrors/redis-windows/releases/download/v3.2.100/Redis-x64-3.2.100.zip
2. 下载到本�?
3. 运行解压命令（见方案B步骤2�?

### 如果网络都不�?�?方案E（继续用内存模式�?

**当前已经可以正常使用了！**

---

## 📝 我的建议

**现在可以不做任何事！**

你的Sand Agent **已经在正常运�?*了，只是�?
- �?功能完全正常
- �?可以对话、生成代�?
- ⚠️ 只是重启后历史会丢失

**如果想持久化历史，等有网络时再安装Redis即可**

---

## 🧪 现在就可以测�?

```powershell
# 测试对话
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"test-2","messages":[{"role":"user","content":[{"type":"text","data":"介绍一下Rust编程语言"}]}]}'

# 测试代码生成
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"code-test","model":"qwen3-coder-next","messages":[{"role":"user","content":[{"type":"text","data":"用Python写一个二分查�?}]}]}'
```

---

**你想选择哪个方案�?*

A. 手动下载Redis（方案B�?
B. 使用Docker（方案C�?
C. 暂时不装Redis，先用着（方案E�?

**或者现在就开始测试AI对话功能�?* 🚀
