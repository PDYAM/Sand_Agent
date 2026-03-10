# 🔧 快速修复Redis连接问题

## 问题原因

代码中的**会话管理需要Redis**，但Redis未安装或未启动�?

## 🎯 解决方案�?�?�?

---

### 方案A: 安装Redis（推荐，5分钟）⭐

#### Windows安装Redis

```powershell
# 使用Chocolatey安装
choco install redis-64

# 启动Redis
redis-server
```

#### 或手动安�?
1. 下载Redis for Windows: https://github.com/microsoftarchive/redis/releases
2. 解压并运�?`redis-server.exe`
3. 保持Redis运行

#### 验证Redis
```powershell
redis-cli ping
# 应返�? PONG
```

---

### 方案B: 使用Docker（如果有Docker�?

```powershell
# 启动Redis容器
docker run -d -p 6379:6379 redis:7-alpine

# 验证
docker ps
```

---

### 方案C: 临时禁用Redis（最快速，1分钟）⚡

修改代码让会话管理在内存中运行（不持久化）：

#### 步骤1: 停止当前服务
�?`Ctrl+C` 停止 `cargo run`

#### 步骤2: 修改代码

编辑 `src/agents/mod.rs`，在`get_or_create_session`方法中添加错误处理：

```rust
// 在第78行左右，修改Redis获取逻辑
let cached: Option<String> = conn
    .get(&key)
    .await
    .unwrap_or(None);  // 改为：连接失败时返回None
```

但这需要修改多个地�?..

---

### 🎯 最快方案：修改main.rs跳过Redis初始�?

创建一�?*不需要Redis的版�?*�?

```powershell
# 停止当前服务（Ctrl+C�?

# 备份原文�?
Copy-Item src\main.rs src\main.rs.backup
```

然后我帮你修改代�?..

---

## 💡 我的推荐

**如果你只是想快速测�?* �?选择方案C

**如果要完整功�?* �?选择方案A

**如果有Docker** �?选择方案B

---

## �?快速测试（无需修改代码�?

如果你只是想**快速体验AI对话**，我可以帮你�?

1. 修改代码去掉Redis依赖
2. 使用内存存储会话（重启后数据丢失�?

告诉我你想选择哪个方案�?

A. 安装Redis�?分钟，完整功能）
B. 修改代码去掉Redis�?分钟，快速测试）
C. 使用Docker运行Redis
