# 🚀 快速修复指�?- 立即可用的解决方�?

## 问题：你的系统缺少依�?

缺少�?
- �?Rust/Cargo
- �?Docker Desktop
- �?Redis

---

## 🎯 解决方案�?�?�?

### 方案A: 安装依赖（推荐，5分钟�?

```powershell
# ===== 步骤1: 安装 Rust =====
winget install Rustlang.Rustup

# 步骤2: 重启 PowerShell，然后验�?
rustc --version
cargo --version

# ===== 步骤3: 运行项目 =====
cd C:\Users\84713\Desktop\sand_agent
cargo run
```

> 💡 **提示**: Rust 安装后不需�?Redis 也能运行（会自动使用内存模式�?

---

### 方案B: 在线体验（无需安装�?

访问在线 Rust 编译器：
```
https://play.rust-lang.org/
```

复制以下代码体验�?

```rust
use std::collections::HashMap;

fn main() {
    println!("🚀 Sand Agent 演示");

    let mut sessions = HashMap::new();
    sessions.insert("user-123".to_string(), vec!["你好".to_string()]);

    println!("�?会话存储正常工作");
    println!("📊 当前会话�? {}", sessions.len());
}
```

---

### 方案C: 查看项目文件（学习使用）

```powershell
# 进入项目目录
cd C:\Users\84713\Desktop\sand_agent

# 查看项目结构
Get-ChildItem -Recurse | Select-Object FullName

# 查看 README
Get-Content README.md | more

# 查看核心代码
Get-Content src\main.rs
Get-Content src\types\mod.rs
```

---

## 📋 完整安装步骤（详细版�?

### 1. 安装 Rust（必需�?

```powershell
# 打开 PowerShell（管理员模式�?

# 下载并安�?Rust
# 访问: https://rustup.rs/
# 或运�? winget install Rustlang.Rustup

# 安装后重启终�?
rustc --version      # 应显�? rustc 1.xx.x
cargo --version      # 应显�? cargo 1.xx.x
```

### 2. 配置项目（可选，但推荐）

```powershell
cd C:\Users\84713\Desktop\sand_agent

# 创建环境配置文件
Copy-Item .env.example .env

# 编辑 .env（可选，使用默认配置也可以）
# notepad .env
```

### 3. 运行项目

```powershell
# 方法1: 直接运行（会自动下载依赖�?
cargo run

# 方法2: 先检查再运行
cargo check
cargo build
cargo run

# 方法3: 发布模式构建（更快）
cargo build --release
.\target\release\sand_agent.exe
```

### 4. 测试接口

```powershell
# 等待服务启动后，新开一�?PowerShell

# 健康检�?
Invoke-WebRequest http://localhost:3000/health

# 测试聊天
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"test","messages":[{"role":"user","content":[{"type":"text","data":"你好"}]}]}'
```

---

## ⚠️ 常见错误处理

### 错误1: "cargo 不是内部或外部命�?
```powershell
# 解决方案: 安装 Rust
winget install Rustlang.Rustup

# 重启 PowerShell
exit

# 再次尝试
cargo --version
```

### 错误2: "can't find crate for `xxx`"
```powershell
# 清理并重新构�?
cargo clean
cargo build
```

### 错误3: 端口 3000 被占�?
```powershell
# 查找占用进程
netstat -ano | findstr :3000

# 结束进程（替�?PID�?
taskkill /PID <进程ID> /F

# 或修改端口（编辑 src/main.rs，将 3000 改为 8080�?
```

---

## 🎁 我已经为你准备好�?

1. �?**简化版 main.rs** �?`src/main_simple.rs`（无需 Redis�?
2. �?**完整文档** �?`README.md`
3. �?**快速指�?* �?`QUICKSTART.md`

---

## 📞 下一步行�?

**请告诉我你想�?*

A. **"帮我安装 Rust"** - 我会提供详细的安装步�?

B. **"使用简化版代码"** - 我会帮你切换到无依赖版本

C. **"查看项目结构"** - 我会列出所有文件说�?

D. **"其他需�?** - 请具体说�?

---

## 💡 提示

如果你想**立即看到项目结构**，运行：

```powershell
cd C:\Users\84713\Desktop\sand_agent
Get-ChildItem -Recurse -File | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize
```

**立即行动就是最好的开始！** 🚀
