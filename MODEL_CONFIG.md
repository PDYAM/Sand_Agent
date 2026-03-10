# 📝 模型配置说明

## �?已修复的问题

之前的代码使用了简化的模型名称（如 `qwen-plus`），现已更新�?**aliyun.txt** 中的完整模型名称�?

## 🔄 模型名称映射（已更新�?

| 代码枚举 | API调用名称 | 能力 |
|---------|------------|------|
| `Qwen35Plus` | `qwen3.5-plus` | 文本生成、深度思考、视觉理�?|
| `Qwen3Max` | `qwen3-max-2026-01-23` | 文本生成、深度思�?|
| `Qwen3CoderNext` | `qwen3-coder-next` | 文本生成（代码专用） |
| `Qwen3CoderPlus` | `qwen3-coder-plus` | 文本生成（代码增强） |
| `Glm5` | `glm-5` | 文本生成、深度思�?|
| `Glm47` | `glm-4.7` | 文本生成、深度思�?|
| `KimiK25` | `kimi-k2.5` | 文本生成、深度思考、视觉理�?|
| `MiniMaxM25` | `MiniMax-M2.5` | 文本生成、深度思�?|

## 🎯 为什么选择 qwen3.5-plus 作为默认模型�?

### 1. 能力全面
- �?文本生成
- �?深度思�?
- �?视觉理解（多模态）

### 2. 性能均衡
- 速度较快
- 质量优秀
- 成本合理

### 3. 适合通用场景
- 对话交互
- 问答系统
- 文本理解
- 内容生成

## 🔧 如何更换默认模型�?

### 方法1: 修改代码
编辑 `src/main.rs` �?7行：
```rust
default_model: ModelType::Qwen3CoderNext,  // 改为代码专用模型
```

### 方法2: 请求时指�?
```powershell
# 使用 qwen-max
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"test","messages":[...],"model":"qwen3-max"}'

# 使用代码模型
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"test","messages":[...],"model":"qwen3-coder-next"}'
```

### 方法3: 环境变量（需添加支持�?
�?`.env` 文件中：
```bash
DEFAULT_MODEL=qwen3-max
```

## 📊 模型选择建议

| 场景 | 推荐模型 | 原因 |
|------|---------|------|
| 通用对话 | `qwen3.5-plus` | 均衡性能 |
| 代码生成 | `qwen3-coder-next` | 专门优化 |
| 深度思�?| `qwen3-max-2026-01-23` | 最强能�?|
| 快速响�?| `kimi-k2.5` | 速度�?|
| 成本优化 | `glm-4.7` | 性价比高 |

## 🔐 API配置

所有配置已正确使用 **aliyun.txt** 中的信息�?

```rust
API Key: sk-sp-cc44e907810e4e149455a8c3a4a58193
Base URL: https://coding.dashscope.aliyuncs.com/v1
```

---

**现在你的项目已完全匹�?aliyun.txt 的配置！** �?
