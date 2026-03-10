# 🚀 Sand Agent - 功能介绍与使用指�?

## 📋 已实现的核心功能

### 1️⃣ /chat - 实时对话系统 �?

**功能描述**：处理高频、实时的用户同步交互，管理多轮对话的上下�?

**核心能力**�?
- �?多轮对话管理（自动保存会话历史）
- �?上下文记忆（保留最�?0条消息）
- �?多模态输入支持（文本、图片、音频）
- �?会话持久化（Redis存储�?
- �?智能模型路由

**使用场景**�?
- 智能客服对话
- AI助手交互
- 问答系统
- 文本生成

---

### 2️⃣ /chat/stream - 流式对话 ⭐⭐

**功能描述**：实时流式输出，像ChatGPT一样逐字显示

**核心能力**�?
- �?SSE（Server-Sent Events）流式响�?
- �?实时逐字输出
- �?连接保持（Keep-Alive�?
- �?错误处理与重�?

**使用场景**�?
- 需要实时反馈的长文本生�?
- 代码编写辅助
- 创意写作

---

### 3️⃣ /ingest - 数据摄入系统

**功能描述**：异步处理重负载数据，自动向量化清洗

**核心能力**�?
- �?多种数据格式支持（PDF、数据库、网页、文本）
- �?异步队列处理（不阻塞主线程）
- �?数据分块与清�?
- �?向量化准�?
- �?任务状态查�?

**使用场景**�?
- 批量导入文档
- 知识库构�?
- 数据预处�?

---

### 4️⃣ /analyze - 深度分析系统

**功能描述**：高算力消耗的后台推理任务，DAG任务图规�?

**核心能力**�?
- �?数据对比分析
- �?报告生成
- �?深度研究任务
- �?异步任务执行
- �?任务进度查询

**使用场景**�?
- 复杂数据分析
- 研究报告生成
- 批量任务处理

---

## 🎯 快速开始指�?

### 步骤1: 启动服务

```powershell
cd C:\Users\84713\Desktop\sand_agent
cargo run
```

**预期输出**�?
```
�?Sand Agent 已启�?
📡 监听地址: http://127.0.0.1:3000
🔑 使用的模�? qwen3.5-plus

📚 可用接口:
  POST   /chat              - 实时对话
  POST   /chat/stream       - 流式对话
  GET    /chat/:id          - 会话历史
  POST   /ingest            - 数据摄入
  POST   /analyze           - 深度分析
  GET    /health            - 健康检�?
```

---

## 📖 详细使用教程

### 场景1: 基础对话（最常用�?

**需�?*：与AI进行简单对�?

```powershell
# 方式A: 使用curl
curl -X POST http://localhost:3000/chat `
  -H "Content-Type: application/json" `
  -Body '{
    "session_id": "user-123",
    "messages": [
      {
        "role": "user",
        "content": [{"type": "text", "data": "你好，请介绍一下你自己"}]
      }
    ]
  }'

# 方式B: 使用PowerShell
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "session_id": "my-session",
    "messages": [
      {"role": "user", "content": [{"type": "text", "data": "帮我写一首关于春天的�?}]}
    ]
  }'
```

**返回结果**�?
```json
{
  "status": "success",
  "session_id": "user-123",
  "reply": "你好！我是Super Agent Gateway...",
  "usage": {
    "prompt_tokens": 15,
    "completion_tokens": 50,
    "total_tokens": 65
  }
}
```

---

### 场景2: 多轮对话（带上下文）

**需�?*：连续对话，AI记得之前说过的话

```powershell
# 第一�?
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "session_id": "conversation-1",
    "messages": [
      {"role": "user", "content": [{"type": "text", "data": "我叫小明"}]}
    ]
  }'

# 第二轮（使用相同的session_id，AI会记得你叫小明）
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "session_id": "conversation-1",
    "messages": [
      {"role": "user", "content": [{"type": "text", "data": "我叫什么名字？"}]}
    ]
  }'

# AI会回答：你叫小明
```

**关键�?*：使用相同的 `session_id` 自动保持上下�?

---

### 场景3: 流式对话（逐字显示�?

**需�?*：实时看到AI的回复过�?

```powershell
# 注意：流式响应需要特殊的客户端处�?
# 这里提供PowerShell示例

$sessionId = "stream-test"
$body = @{
    session_id = $sessionId
    messages = @(
        @{
            role = "user"
            content = @(@{type = "text"; data = "用Python写一个快速排序算�?})
        }
    )
    stream = $true
} | ConvertTo-Json -Depth 3

Invoke-WebRequest -Uri "http://localhost:3000/chat/stream" -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body $body
```

**返回**：SSE流式数据
```
data: {"type":"chunk","content":"def","session_id":"..."}

data: {"type":"chunk","content":"quick_sort","session_id":"..."}

data: {"type":"done","session_id":"...","full_response":"..."}
```

---

### 场景4: 代码生成（使用专用模型）

**需�?*：生成代码，使用qwen3-coder-next模型

```powershell
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "session_id": "code-session",
    "model": "qwen3-coder-next",
    "messages": [
      {
        "role": "user",
        "content": [{"type": "text", "data": "用Rust写一个HTTP服务�?}]
      }
    ]
  }'
```

**可用的模�?*�?
- `qwen3.5-plus` - 通用对话（默认）
- `qwen3-max-2026-01-23` - 深度思�?
- `qwen3-coder-next` - 代码生成
- `kimi-k2.5` - 快速响�?
- `glm-5` - 智谱GLM
- `MiniMax-M2.5` - 性价比高

---

### 场景5: 查看会话历史

**需�?*：查看之前的对话记录

```powershell
# 查看指定session的所有历�?
Invoke-WebRequest -Uri "http://localhost:3000/chat/conversation-1" |
  Select-Object -Expand Content
```

**返回**�?
```json
{
  "session_id": "conversation-1",
  "messages": [
    {"role": "user", "content": [{"type": "text", "data": "我叫小明"}]},
    {"role": "assistant", "content": [{"type": "text", "data": "你好小明�?}]},
    {"role": "user", "content": [{"type": "text", "data": "我叫什么名字？"}]},
    {"role": "assistant", "content": [{"type": "text", "data": "你叫小明"}]}
  ],
  "created_at": "2026-03-05T14:30:00Z",
  "last_active": "2026-03-05T14:35:00Z"
}
```

---

### 场景6: 数据摄入（批量导入）

**需�?*：将文档导入知识�?

```powershell
Invoke-WebRequest -Uri http://localhost:3000/ingest -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "source_id": "doc-001",
    "data_type": "pdf",
    "raw_data": "base64_encoded_pdf_content",
    "chunk_size": 1000,
    "overlap": 0.2
  }'
```

**返回**�?
```json
{
  "status": "accepted",
  "job_id": "ingest-12345",
  "message": "数据已进入向量化清洗队列",
  "estimated_time": 120
}
```

**查询进度**�?
```powershell
Invoke-WebRequest -Uri "http://localhost:3000/ingest/ingest-12345"
```

---

### 场景7: 深度分析

**需�?*：生成研究报�?

```powershell
Invoke-WebRequest -Uri http://localhost:3000/analyze -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{
    "task_id": "analysis-001",
    "analysis_type": "report_generation",
    "parameters": {
      "topic": "2024年AI技术发展趋�?,
      "length": 5000
    },
    "priority": "high"
  }'
```

**返回**�?
```json
{
  "status": "processing",
  "job_id": "analyze-67890",
  "job_url": "/jobs/analyze-67890",
  "estimated_completion": "2026-03-05T15:00:00Z"
}
```

---

## 🛠�?实用技�?

### 技�?: 使用测试脚本

```powershell
# 一键测试所有接�?
.\test_api.ps1
```

### 技�?: 查看服务状�?

```powershell
# 健康检�?
curl http://localhost:3000/health

# 详细状�?
Invoke-WebRequest -Uri http://localhost:3000/status |
  Select-Object -Expand Content |
  ConvertFrom-Json
```

### 技�?: 清除会话

```powershell
Invoke-WebRequest -Uri "http://localhost:3000/chat/old-session" -Method Delete
```

---

## 📊 高级功能

### 1. 多模态输入（理论支持�?

```json
{
  "session_id": "multimodal-test",
  "messages": [
    {
      "role": "user",
      "content": [
        {"type": "text", "data": "这张图片描述了什么？"},
        {"type": "image_url", "data": "https://example.com/image.jpg"}
      ]
    }
  ]
}
```

### 2. 自定义参�?

```json
{
  "session_id": "custom-test",
  "messages": [...],
  "temperature": 0.8,
  "max_tokens": 2000,
  "model": "qwen3-max-2026-01-23"
}
```

---

## ⚠️ 注意事项

### 1. Redis要求
- **会话管理需要Redis**
- 未安装Redis时，会话功能可用但数据不持久�?
- 安装：`choco install redis-64`

### 2. API限制
- 遵守阿里云API调用频率限制
- 注意Token消耗（查看返回的usage字段�?

### 3. 错误处理
所有接口都返回标准错误格式�?
```json
{
  "error": "ErrorCode",
  "message": "详细错误信息",
  "details": {}
}
```

---

## 🎓 学习示例

### 示例1: 简单问�?

```powershell
# 问：Rust是什么？
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"q1","messages":[{"role":"user","content":[{"type":"text","data":"Rust是什么？"}]}]}'
```

### 示例2: 代码生成

```powershell
# 问：写一个二分查�?
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"code1","model":"qwen3-coder-next","messages":[{"role":"user","content":[{"type":"text","data":"用Python写二分查�?}]}]}'
```

### 示例3: 文本摘要

```powershell
# 长文本摘�?
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"summary1","messages":[{"role":"user","content":[{"type":"text","data":"请总结以下文章：[长文�?..]"}]}]}'
```

---

## 🚀 现在开始使用！

### 1. 启动服务
```powershell
cargo run
```

### 2. 新开PowerShell窗口测试
```powershell
# 健康检�?
curl http://localhost:3000/health

# 第一次对�?
Invoke-WebRequest -Uri http://localhost:3000/chat -Method POST `
  -Headers @{"Content-Type"="application/json"} `
  -Body '{"session_id":"test","messages":[{"role":"user","content":[{"type":"text","data":"你好"}]}]}'
```

### 3. 查看日志
服务会输出详细的请求日志，方便调�?

---

**准备好了吗？运行 `cargo run` 开始体验吧�?* 🎉
