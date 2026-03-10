# 🚀 Redis快速安�?- Windows

## �?最快方法（1分钟�?

```powershell
# 1. 安装Redis
choco install redis-64 -y

# 2. 启动Redis
redis-server

# 3. 验证（新开PowerShell�?
redis-cli ping
# 应该返回: PONG
```

---

## 📋 详细步骤

### 步骤1: 安装Chocolatey（如果未安装�?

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
# 前台运行（可看到日志�?
redis-server

# 或后台运�?
Start-Process redis-server -WindowStyle Hidden
```

### 步骤4: 验证

新开PowerShell窗口�?

```powershell
redis-cli ping
```

**返回 `PONG` = 成功�?* �?

---

## 🔄 完成后的操作

### 1. 保持Redis运行
不要关闭Redis窗口，或使用后台启动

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
  -Body '{"session_id":"test-persist","messages":[{"role":"user","content":[{"type":"text","data":"我叫小明"}]}]}'

# 查看Redis数据（新开PowerShell�?
redis-cli
> KEYS *
> GET "session:test-persist"
> exit

# 重启服务（Ctrl+C 然后 cargo run�?
# 再次查询，应该还能看到历�?
Invoke-WebRequest -Uri "http://localhost:3000/chat/test-persist"
```

---

## �?验证成功标志

- �?`redis-cli ping` 返回 `PONG`
- �?服务启动日志**没有**Redis警告
- �?重启服务后会话历史保�?

---

## 🆘 遇到问题�?

### Chocolatey安装失败
查看：https://chocolatey.org/install

### 端口6379被占�?
```powershell
netstat -ano | findstr :6379
taskkill /PID <进程ID> /F
```

### Redis无法启动
```powershell
# 查看详细错误
redis-server --loglevel verbose
```

---

**准备好安装Redis了吗�?* 🚀

选择上面的方法，一步步操作即可�?
