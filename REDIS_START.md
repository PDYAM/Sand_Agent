# 🚀 直接启动Redis

## 方法1: 使用完整路径（推荐）

```powershell
# 启动Redis服务�?
& "C:\Program Files\Memurai\redis-server.exe"
```

## 方法2: 进入目录启动

```powershell
cd "C:\Program Files\Memurai"
.\redis-server.exe
```

## 方法3: 添加到当前会话PATH

```powershell
# 临时添加到PATH（当前窗口有效）
$env:Path += ";C:\Program Files\Memurai"

# 然后就可以直接用命令�?
redis-server
```

## 方法4: 重启PowerShell

```powershell
# 关闭当前PowerShell窗口
# 重新打开PowerShell
# 然后运行
redis-server
```

---

## �?验证Redis运行

### 启动后应该看到：
```
[12345] 06 Mar 22:20:00.000 # Server started
[12345] 06 Mar 22:20:00.000 # Ready to accept connections on port 6379
```

### 测试连接（新开PowerShell�?

```powershell
# 使用完整路径测试
& "C:\Program Files\Memurai\redis-cli.exe" ping

# 应该返回: PONG
```

---

## 🎯 推荐做法

### 选项A: 使用完整路径（最简单）

```powershell
# 启动Redis
& "C:\Program Files\Memurai\redis-server.exe"

# 保持这个窗口打开，不要关�?
```

### 选项B: 添加到PATH后使�?

```powershell
# 1. 添加到PATH
$env:Path += ";C:\Program Files\Memurai"

# 2. 启动Redis
redis-server

# 3. 测试（新开窗口�?
redis-cli ping
```

---

## 🔄 完成后的操作

### 1. 保持Redis运行
不要关闭redis-server窗口

### 2. 重启Sand Agent

在项目目录：
```powershell
cd C:\Users\84713\Desktop\sand_agent

# 停止当前服务（Ctrl+C�?
cargo run
```

### 3. 查看启动日志

应该**没有**Redis警告�?
```
�?Sand Agent 已启�?
📡 监听地址: http://127.0.0.1:3000
```

### 4. 测试会话持久�?

```powershell
# 创建会话
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Body '{"session_id":"persist-test","messages":[{"role":"user","content":[{"type":"text","data":"测试Redis持久�?}]}]}'

# 查看Redis数据
& "C:\Program Files\Memurai\redis-cli.exe"
> KEYS *
> GET "session:persist-test"
> exit

# 重启服务（Ctrl+C 然后 cargo run�?

# 再次查询历史
Invoke-WebRequest -Uri "http://localhost:3000/chat/persist-test"
```

---

## 💡 永久添加到PATH（可选）

### 方式A: 临时添加（每次重启需重新运行�?

```powershell
# 添加到当前会�?
$env:Path += ";C:\Program Files\Memurai"
```

### 方式B: 永久添加（一劳永逸）

```powershell
# 添加到用户环境变�?
[Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Program Files\Memurai", "User")
```

### 方式C: 使用系统设置

1. 右键"此电�? �?"属�?
2. "高级系统设置" �?"环境变量"
3. �?用户变量"中找�?Path"
4. 点击"编辑" �?"新建"
5. 输入：`C:\Program Files\Memurai`
6. 确定 �?重启PowerShell

---

## 🎁 推荐命令

### 创建启动脚本

创建 `start-redis.ps1`�?
```powershell
Write-Host "启动Redis..." -ForegroundColor Green
& "C:\Program Files\Memurai\redis-server.exe"
```

### 使用脚本

```powershell
# 直接运行脚本
.\start-redis.ps1

# 或后台启�?
Start-Process powershell -ArgumentList "-File .\start-redis.ps1" -WindowStyle Hidden
```

---

## 🧪 快速验�?

```powershell
# 启动Redis
& "C:\Program Files\Memurai\redis-server.exe"

# 等待2�?
Start-Sleep -Seconds 2

# 测试（新开PowerShell�?
& "C:\Program Files\Memurai\redis-cli.exe" ping
```

---

**现在运行第一个命令启动Redis吧！** 🚀

```powershell
& "C:\Program Files\Memurai\redis-server.exe"
```
