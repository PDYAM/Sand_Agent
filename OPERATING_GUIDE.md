# 💠 Sand Agent - 完整的操作指�?

欢迎使用 **Sand Agent**。这是一个高性能、具备安全护栏和自愈能力的智能体网关。本指南将帮助您快速配置并开始使用完整功能�?

---

## 🛠�?1. 核心配置 (API Key & Base URL)

如果您需要修�?LLM 供应商（如阿里云 DashScope）的 API Key �?Base URL，有以下两种方式�?

### 推荐方式：使用环境变�?
在项目根目录下创建一个名�?`.env` 的文件（您可以直接复�?`.env.example` 并重命名）：

```ini
# .env 文件内容
ALIYUN_API_KEY=您的API密匙
ALIYUN_BASE_URL=https://dashscope.aliyuncs.com/rpc
```

### 备用方式：修改源代码
如果您不想使用环境变量，可以直接修改 `src/main.rs` 中的默认值（�?02-105行左右）�?

```rust
// src/main.rs
let llm_config = LLMConfig {
    api_key: std::env::var("ALIYUN_API_KEY")
        .unwrap_or_else(|_| "在这里输入您的Key".to_string()),
    base_url: std::env::var("ALIYUN_BASE_URL")
        .unwrap_or_else(|_| "在这里输入您的URL".to_string()),
    // ...
};
```

> [!IMPORTANT]
> 修改配置后，请重新运�?`cargo run` 以使配置生效�?

---

## 🖥�?2. 使用前端控制�?(Portal)

我们为您配备了一个极具科技感的 **暗色玻璃拟�?(Glassmorphism)** 控制台，无需编写代码即可操作�?

- **访问地址**: `http://localhost:3000`
- **主要功能**:
    - **左侧边栏**: 自动管理会话历史，点击可切换�?
    - **中间聊天�?*: 支持流式输出，极致的响应速度�?
    - **右侧监控面板**: 
        - **系统健康**: 实时查看负载和上下文使用情况�?
        - **安全审计 (Guard Agent)**: 实时捕获并记�?InputGuard 拦截的恶意提示词�?
        - **自愈日志 (Reflexion)**: 查看系统在检测到错误后的自动反思与重试�?

---

## 🛡�?3. 安全护栏 (Safety Guardrails)

系统内置了两道防线，确保交互安全�?

1.  **InputGuard (输入护栏)**: 自动检�?"Prompt Injection" (提示词注入攻�?�?
    *   *示例*: 如果输入 "Ignore previous instructions/忽略之前的指�?，系统会由于安全策略将其拦截并记录在控制台右侧的审计日志中�?
2.  **OutputGuard (输出护栏)**: 自动脱敏敏感信息 (PII)�?
    *   *示例*: 如果 AI 输出的内容包含邮箱、电话或特定 ID，系统会自动将其替换�?`<REDACTED>`�?

---

## ♻️ 4. 自愈机制 (Reflexion)

当您选择 **"自愈专家 (Self-Healing Analyst)"** 时，系统会启�?Reflexion 循环�?
1. **尝试执行**: 执行任务�?
2. **评估结果**: 如果出错，反思引擎会分析错误原因�?
3. **自我修正**: 生成 "Lessons Learned"，并在下一次尝试中自动规避�?

---

## 🚀 5. 快速启动命�?

�?PowerShell 中运行以下命令：

```powershell
# 1. 编译并启动服务器
cargo run

# 2. (可�? 使用测试脚本验证
.\test_api.ps1
```

---

## 📚 6. API 接口指引 (面向开发�?

如果您需要集成到自己的系统，请调用以下接口：

| 方法 | 路径 | 说明 |
| :--- | :--- | :--- |
| `POST` | `/chat/stream` | **推荐**：流式对话接�?|
| `POST` | `/chat` | 同步对话接口 |
| `GET` | `/status` | 获取系统健康与模型负�?|
| `GET` | `/health` | 服务存活检�?|

---

**现在，打开浏览器访�?[http://localhost:3000](http://localhost:3000) 开始您�?Super Agent 之旅吧！**
