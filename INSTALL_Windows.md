# Windows 安装指南

## 问题诊断

你当前缺少：
- �?Docker Desktop（未安装或未运行�?
- �?Rust 工具链（未安装）

## 解决方案

---

## 方案1: 快速安装（推荐�?

### 1. 安装 Rust

```powershell
# 方法A: 使用 rustup（推荐）
# 在浏览器访问：https://rustup.rs/
# 或下载：https://win.rustup.rs/x86_64
# 运行下载�?rustup-init.exe

# 方法B: 使用 winget（Windows 10/11�?
winget install Rustlang.Rustup

# 安装完成后，重启 PowerShell
```

### 2. 安装 Docker Desktop（可选）

```powershell
# 下载 Docker Desktop for Windows
# https://docs.docker.com/desktop/install/windows-install/

# 或使�?winget
winget install Docker.DockerDesktop

# 安装完成后启�?Docker Desktop
Start-Process "C:\Program Files\Docker\Docker\Docker Desktop.exe"
```

### 3. 安装 Redis（必需�?

```powershell
# 使用 Chocolatey 安装 Redis
# 先安�?Chocolatey（如果没有）�?
Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# 安装 Redis
choco install redis-64

# 启动 Redis
redis-server
```

---

## 方案2: 无需 Redis 的简化运行（最快）

如果你暂时不想安�?Redis，可以修改代码去�?Redis 依赖�?

### 步骤1: 创建简化版 main.rs

我已经为你准备好了，运行以下命令�?

```powershell
# 进入项目目录
cd C:\Users\84713\Desktop\sand_agent

# 备份原文�?
Copy-Item src\main.rs src\main.rs.backup

# 创建简化版本（我会帮你生成�?
```

### 步骤2: 使用内存存储代替 Redis

我可以帮你修改代码，让项目在**没有任何外部依赖**的情况下运行�?

---

## 方案3: 使用 Git Bash + MinGW（如果你有）

如果你安装了 Git for Windows，可以尝试：

```bash
# �?Git Bash 中运�?
cd /c/Users/84713/Desktop/sand_agent

# 检�?Rust 是否已安�?
rustc --version

# 如果已安装，直接运行
cargo run
```

---

## 推荐行动（按优先级）

### 现在就做�?

```powershell
# 1. 安装 Rust�?分钟�?
winget install Rustlang.Rustup

# 2. 重启 PowerShell
exit

# 3. 再次打开 PowerShell，验证安�?
rustc --version
cargo --version
```

### 如果成功安装 Rust�?

```powershell
cd C:\Users\84713\Desktop\sand_agent

# 运行项目（会提示缺少 Redis，但我们可以修改代码�?
cargo run
```

---

## 需要我帮你做什么？

请选择�?

**A.** 帮我修改代码，让它能�?*没有 Redis** 的情况下运行（最快速）

**B.** 提供**详细的安装教�?*，一步步安装所有依�?

**C.** 创建一�?*单文件演示版�?*，可以直接运�?

**D.** 其他需求？

---

## 临时解决方案：查看项目文�?

```powershell
# 查看项目结构
Get-ChildItem -Recurse -Name | Select-String "\.rs$"

# 查看 README
Get-Content README.md
```

请告诉我你的选择，我立即帮你解决�?
