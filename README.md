# Sand Agent

> 企业级 AI 智能体网关系统 - Multi-Agent Orchestration Platform

[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## 🎯 项目概述

Sand Agent 是一个基于 Rust 构建的**企业级多智能体编排系统**，通过**三层记忆架构**和**动态模型路由**实现智能任务分发与执行。系统集成了 9 个专家智能体，可自动分解复杂任务、智能路由到合适的专家、并通过自我反思机制优化执行结果。

### ✨ 核心特性

- **🧠 三层记忆系统**: State（会话状态）、Episodic（对话历史）、Semantic（长期知识）、Rules（规则库）
- **🤖 9 大专家智能体**: 调研、编程、分析、翻译、文件系统、自动研究、搜索、浏览器、执行器
- **🌐 高质量网页抓取**: 集成 Firecrawl，支持 JS 渲染、智能降级到原生 reqwest
- **⚡ 流式对话**: Server-Sent Events (SSE) 实时响应，降低首字延迟
- **📊 现代化 Web UI**: 玻璃态设计、多会话管理、实时系统监控
- **🔄 任务编排**: 自动任务分解、智能 Agent 选择、Reflexion 自我反思
- **🛡️ 生产就绪**: 基于 Axum + Tokio 的高性能异步架构

## 📁 项目结构

```
sand_agent/
├── src/
│   ├── main.rs                  # 程序入口
│   ├── types/                   # 核心数据结构
│   ├── llm_providers/           # LLM 集成（百度千帆/DeepSeek）
│   ├── orchestrator/            # 智能体编排器
│   │   ├── registry.rs          # 智能体注册中心
│   │   ├── planner.rs           # 任务规划器
│   │   └── reflexion.rs         # 自我反思引擎
│   ├── experts/                 # 专家智能体
│   │   ├── coder.rs             # 代码生成专家
│   │   ├── researcher.rs        # 自动研究专家
│   │   ├── search.rs            # 搜索专家（百度千帆）
│   │   ├── browser.rs           # 浏览器专家（Firecrawl）
│   │   ├── filesystem.rs        # 文件系统专家
│   │   └── ...
│   ├── services/                # 外部服务集成
│   │   └── firecrawl.rs         # Firecrawl HTTP 客户端
│   ├── memory/                  # 记忆系统
│   │   ├── state.rs             # 状态管理
│   │   ├── episodic.rs          # 对话历史
│   │   ├── semantic.rs          # 语义记忆
│   │   └── rules.rs             # 规则引擎
│   ├── handlers/                # API 处理器
│   │   ├── chat.rs              # 聊天接口
│   │   ├── ingest.rs            # 数据摄入（预留）
│   │   └── analyze.rs           # 深度分析（预留）
│   └── mcp/                     # MCP 工具协议支持
├── static/                      # Web UI
│   ├── index.html               # 主页面
│   ├── app.js                   # 前端逻辑
│   └── style.css                # 样式表
├── .agent/                      # Agent 数据目录
│   ├── rules/                   # 项目规则文件
│   └── state/                   # 会话状态存储
├── Cargo.toml                   # Rust 依赖配置
├── .env                         # 环境变量配置
├── .gitignore                   # Git 忽略文件
├── FIRECRAWL_INTEGRATION.md     # Firecrawl 集成文档
└── README.md                    # 本文档
```

## 🚀 快速开始

### 1. 环境准备

**系统要求:**
- Rust 1.75+ ([安装指南](https://www.rust-lang.org/tools/install))
- Git
- (可选) Firecrawl API Key - [注册获取](https://firecrawl.dev)
- (可选) 百度千帆 API Key - [获取方式](https://cloud.baidu.com/doc/WENXINWORKSHOP/index.html)

### 2. 克隆项目

```bash
git clone https://github.com/your-username/sand_agent.git
cd sand_agent
```

### 3. 配置环境变量

```bash
# 复制环境变量模板
cp .env.example .env

# 编辑 .env 文件，填入你的 API Keys
# Windows: notepad .env
# Linux/macOS: nano .env
```

**最小配置 (.env):**
```bash
# 百度千帆配置（必需）
BAIDU_API_KEY=your-baidu-api-key-here
BAIDU_BASE_URL=https://aip.baidubce.com

# 服务配置
GATEWAY_PORT=3000
GATEWAY_HOST=0.0.0.0
LLM_TIMEOUT_SECS=300

# 日志级别
RUST_LOG=sand_agent=info,tower_http=debug
```

**完整配置（包含 Firecrawl）:**
```bash
# Firecrawl 配置（可选，启用高级网页抓取）
FIRECRAWL_API_KEY=fc-your-api-key
FIRECRAWL_ENABLED=true
SEARCH_AGENT_USE_FIRECRAWL=false  # 搜索Agent是否使用Firecrawl

# 向量数据库（可选，用于语义记忆）
QDRANT_URL=http://localhost:6333
```

### 4. 编译运行

```bash
# 开发模式（带调试信息）
cargo run

# 生产模式（优化编译）
cargo build --release
./target/release/sand_agent  # Linux/macOS
# 或
.\target\release\sand_agent.exe  # Windows
```

启动成功后会看到:
```
🚀 Sand Agent 启动成功
🌐 服务地址: http://0.0.0.0:3000
🔥 Firecrawl: 已启用
```

### 5. 访问 Web UI

打开浏览器访问: **http://localhost:3000**

开始对话即可体验智能体编排！

## 📡 API 接口

### 核心接口

| 接口 | 方法 | 说明 |
|------|------|------|
| `/chat` | POST | 实时对话（非流式） |
| `/chat/stream` | POST | 流式对话（SSE） |
| `/chat/:id` | GET | 获取会话历史 |
| `/chat/:id` | DELETE | 删除会话 |
| `/health` | GET | 健康检查 |
| `/status` | GET | 系统状态 |

### 示例：流式对话

```bash
curl -X POST http://localhost:3000/chat/stream \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "session_123",
    "messages": [
      {
        "role": "user",
        "content": [{"type": "text", "data": "搜索最新的Rust 1.75新特性"}]
      }
    ],
    "agent_type": "search"
  }'
```

**SSE 响应格式:**
```
data: {"type":"chunk","content":"正在搜索"}
data: {"type":"chunk","content":"..."}
data: {"type":"done","total_tokens":150}
```

### 预留接口（501）

| 接口 | 说明 |
|------|------|
| `/ingest` | 数据摄入与向量化 |
| `/analyze` | 深度分析任务 |
| `/agents/*` | Agent 管理 |
| `/tools/*` | 工具调用 |
| `/workflows/*` | 工作流编排 |
| `/memory/*` | 记忆搜索 |

## 🤖 专家智能体

| Agent ID | 名称 | 核心能力 | 使用场景示例 |
|----------|------|----------|--------------|
| `research-001` | 调研专家 | 多轮联网调研、信息聚合 | "调研 Rust 1.75 的新特性" |
| `coder-001` | 代码专家 | 代码生成、重构、调试 | "用 Rust 写一个 HTTP 服务器" |
| `analyst-001` | 数据分析专家 | 数据处理、可视化、报告 | "分析这份 CSV 数据的趋势" |
| `translator-001` | 翻译专家 | 多语言翻译、本地化 | "翻译这篇文档到英文" |
| `fs-001` | 文件系统专家 | 文件读写、目录操作 | "读取 config.json 文件内容" |
| `researcher-001` | 自动研究专家 | 自动化研究流程 | "研究区块链的共识算法" |
| `search-001` | 搜索专家 | 百度千帆搜索 + DeepSeek 推理 | "搜索最新的 AI 政策法规" |
| `browser-001` | 浏览器专家 | Firecrawl 抓取 / 原生 reqwest | "抓取 https://example.com 的内容" |
| `executor-001` | 执行专家 | 通用任务执行器 | 自动选择合适的专家执行任务 |

### 使用示例

**场景 1: 搜索任务（自动路由到 SearchAgent）**
```bash
curl -X POST http://localhost:3000/chat/stream \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "search_demo",
    "messages": [{
      "role": "user",
      "content": [{"type": "text", "data": "搜索 Rust 异步编程最佳实践"}]
    }],
    "agent_type": "search"
  }'
```

**场景 2: 代码生成（自动路由到 CoderAgent）**
```bash
curl -X POST http://localhost:3000/chat \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "code_demo",
    "messages": [{
      "role": "user",
      "content": [{"type": "text", "data": "写一个快速排序算法的 Rust 实现"}]
    }],
    "agent_type": "coder"
  }'
```

**场景 3: 网页抓取（BrowserAgent + Firecrawl）**
```bash
curl -X POST http://localhost:3000/chat/stream \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "browser_demo",
    "messages": [{
      "role": "user",
      "content": [{"type": "text", "data": "抓取 https://rust-lang.org 的内容"}]
    }],
    "agent_type": "browser"
  }'
```

## 🔥 Firecrawl 集成

### 功能特性

- **智能降级**: Firecrawl 失败时自动降级到原生 reqwest
- **JS 渲染**: 支持动态网页抓取（SPA、AJAX）
- **搜索增强**: 一次请求返回搜索结果 + 页面内容
- **LLM-Ready**: 返回清洁的 Markdown 格式

### 配置方式

**方案 A: 使用官方 API**
```bash
# 注册获取 API Key: https://firecrawl.dev
FIRECRAWL_API_KEY=fc-your-api-key
FIRECRAWL_ENABLED=true
```

**方案 B: 自托管部署**
```bash
# 部署 Firecrawl 服务后
FIRECRAWL_API_KEY=your-self-hosted-key
FIRECRAWL_BASE_URL=http://your-server:3001
FIRECRAWL_ENABLED=true
```

详细文档见: [FIRECRAWL_INTEGRATION.md](FIRECRAWL_INTEGRATION.md)

## 🧠 三层记忆系统

### 1. State Memory（状态层）
- **作用**: 会话级状态管理
- **存储**: `.agent/state/sessions/{session_id}.json`
- **内容**: 当前会话上下文、用户偏好

### 2. Episodic Memory（情景层）
- **作用**: 对话历史记录
- **存储**: 内存 + localStorage（前端）
- **内容**: 完整对话消息、时间戳

### 3. Semantic Memory（语义层）
- **作用**: 长期知识存储
- **存储**: 向量数据库（Qdrant）
- **内容**: 文档片段、知识图谱

### 4. Rules（规则层）
- **作用**: 项目级规则引擎
- **存储**: `.agent/rules/*.md`
- **内容**: 代码规范、业务规则

## 🎨 Web UI 特性

### 功能列表
- ✅ 多会话管理（新建、切换、删除）
- ✅ 会话重命名（双击编辑）
- ✅ 流式消息显示
- ✅ Toast 通知系统
- ✅ 玻璃态 UI 设计
- ✅ 响应式布局
- ✅ LocalStorage 持久化

### 界面预览
- **左侧边栏**: 会话列表 + 新建对话按钮
- **主对话区**: 消息气泡 + 输入框
- **右侧监控**: CPU 负载、模型状态、日志面板

## 📊 架构设计

### 数据流

```
用户请求 → Axum Router → Intent Parser → Agent Selector
                                              ↓
                        ┌──────────────────────┴──────────────────────┐
                        │  Orchestrator (智能体编排器)                   │
                        │  - Registry: 智能体注册                        │
                        │  - Planner: 任务分解                           │
                        │  - Reflexion: 自我评估                         │
                        └──────────────────────┬──────────────────────┘
                                              ↓
        ┌─────────────┬─────────────┬─────────────┬─────────────┐
        │ SearchAgent │ BrowserAgent│ CoderAgent  │  其他 Agents  │
        │  (百度搜索)   │ (Firecrawl) │  (代码生成)   │              │
        └─────────────┴─────────────┴─────────────┴─────────────┘
                                              ↓
                        ┌──────────────────────┴──────────────────────┐
                        │  Memory System (三层记忆)                     │
                        │  State | Episodic | Semantic | Rules        │
                        └──────────────────────────────────────────────┘
```

### 技术栈

- **Web 框架**: Axum 0.7
- **异步运行时**: Tokio
- **序列化**: Serde
- **HTTP 客户端**: reqwest
- **日志**: tracing
- **前端**: Vanilla JavaScript + Glass Morphism CSS

## 🔧 开发指南

### 开发环境设置

```bash
# 安装 Rust 工具链
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装开发工具
cargo install cargo-watch  # 自动重新编译
cargo install cargo-edit   # 依赖管理工具
```

### 本地开发

```bash
# 监听文件变化自动重启
cargo watch -x run

# 或使用标准方式
cargo run
```

### 代码质量检查

```bash
# 运行单元测试
cargo test

# 代码静态分析
cargo clippy -- -D warnings

# 格式化代码
cargo fmt

# 检查编译警告
cargo check 2>&1 | grep warning

# 代码覆盖率（需安装 tarpaulin）
cargo tarpaulin --out Html
```

### 添加新的 Agent

1. 在 `src/experts/` 下创建新文件 `my_agent.rs`
2. 实现 `Agent` trait:
```rust
use crate::types::{Agent, AgentCapability, AgentMetadata};

pub struct MyAgent;

impl Agent for MyAgent {
    fn metadata(&self) -> AgentMetadata {
        AgentMetadata {
            id: "my-agent-001".to_string(),
            name: "我的专家".to_string(),
            capabilities: vec![AgentCapability::Custom("my_skill".to_string())],
        }
    }

    async fn execute(&self, task: &str) -> Result<String, Box<dyn std::error::Error>> {
        // 实现你的逻辑
        Ok(format!("执行结果: {}", task))
    }
}
```
3. 在 `src/orchestrator/registry.rs` 中注册
4. 重新编译运行

### 环境变量参考

| 变量名 | 说明 | 默认值 | 必需 |
|--------|------|--------|------|
| `BAIDU_API_KEY` | 百度千帆 API 密钥 | - | ✅ |
| `BAIDU_BASE_URL` | 百度千帆 API 地址 | `https://aip.baidubce.com` | ✅ |
| `FIRECRAWL_API_KEY` | Firecrawl API 密钥 | - | ❌ |
| `FIRECRAWL_ENABLED` | 是否启用 Firecrawl | `false` | ❌ |
| `FIRECRAWL_BASE_URL` | Firecrawl 服务地址 | `https://api.firecrawl.dev` | ❌ |
| `SEARCH_AGENT_USE_FIRECRAWL` | 搜索Agent使用Firecrawl | `false` | ❌ |
| `GATEWAY_PORT` | 服务监听端口 | `3000` | ❌ |
| `GATEWAY_HOST` | 服务监听地址 | `0.0.0.0` | ❌ |
| `LLM_TIMEOUT_SECS` | LLM 调用超时时间（秒） | `300` | ❌ |
| `RUST_LOG` | 日志级别 | `info` | ❌ |
| `QDRANT_URL` | Qdrant 向量数据库地址 | `http://localhost:6333` | ❌ |
| `REDIS_URL` | Redis 地址（预留） | - | ❌ |
| `DATABASE_URL` | PostgreSQL 地址（预留） | - | ❌ |

## 🐛 故障排查

### 问题 1: 端口 3000 已被占用
```bash
# Windows
netstat -ano | findstr :3000
taskkill /F /PID <进程ID>

# Linux/macOS
lsof -i :3000
kill -9 <进程ID>
```

### 问题 2: Firecrawl 未启用
检查日志是否显示:
```
🌐 BrowserAgent: 使用原生 reqwest 模式
```

**解决方案**:
```bash
# 确保 .env 配置正确
FIRECRAWL_API_KEY=fc-xxx
FIRECRAWL_ENABLED=true
```

### 问题 3: 编译失败
```bash
# 清理缓存重新编译
cargo clean
cargo build --release
```

## 🚀 部署指南

### Docker 部署（推荐）

```bash
# 构建镜像
docker build -t sand-agent:latest .

# 运行容器
docker run -d \
  --name sand-agent \
  -p 3000:3000 \
  -e BAIDU_API_KEY=your-key \
  -e FIRECRAWL_API_KEY=your-key \
  -v $(pwd)/.agent:/app/.agent \
  sand-agent:latest
```

### 使用 Docker Compose

```yaml
# docker-compose.yml
version: '3.8'
services:
  sand-agent:
    build: .
    ports:
      - "3000:3000"
    environment:
      - BAIDU_API_KEY=${BAIDU_API_KEY}
      - FIRECRAWL_API_KEY=${FIRECRAWL_API_KEY}
    volumes:
      - ./.agent:/app/.agent
    restart: unless-stopped
```

```bash
docker-compose up -d
```

### 裸机部署

```bash
# 1. 编译 Release 版本
cargo build --release

# 2. 复制二进制文件到生产目录
sudo cp target/release/sand_agent /usr/local/bin/

# 3. 创建 systemd 服务（Linux）
sudo nano /etc/systemd/system/sand-agent.service
```

**systemd 服务配置:**
```ini
[Unit]
Description=Sand Agent Multi-Agent Orchestration System
After=network.target

[Service]
Type=simple
User=sand-agent
WorkingDirectory=/opt/sand-agent
EnvironmentFile=/opt/sand-agent/.env
ExecStart=/usr/local/bin/sand_agent
Restart=always

[Install]
WantedBy=multi-user.target
```

```bash
# 启动服务
sudo systemctl daemon-reload
sudo systemctl enable sand-agent
sudo systemctl start sand-agent
```

## ❓ FAQ

### Q1: 如何更换 LLM 模型？
A: 修改 `src/llm_providers/` 下的配置，支持百度千帆、DeepSeek 等多种模型。

### Q2: Firecrawl 是必需的吗？
A: 不是。系统会智能降级到原生 reqwest，功能不受影响（但抓取质量会下降）。

### Q3: 如何启用语义记忆（向量搜索）？
A:
1. 安装 Qdrant: `docker run -p 6333:6333 qdrant/qdrant`
2. 配置 `.env`: `QDRANT_URL=http://localhost:6333`
3. 重启服务

### Q4: 支持哪些 LLM 模型？
A:
- 百度千帆系列（必需）
- DeepSeek（推荐用于推理任务）
- 其他模型可通过扩展 `llm_providers` 支持

### Q5: 如何调试 Agent 执行流程？
A: 设置环境变量 `RUST_LOG=sand_agent=debug,axum=trace` 查看详细日志。

### Q6: Web UI 支持移动端吗？
A: 支持响应式设计，但建议使用桌面浏览器以获得最佳体验。

## 🤝 贡献指南

我们欢迎所有形式的贡献！

### 如何贡献

1. **Fork** 本项目
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 **Pull Request**

### 代码规范

- 遵循 Rust 标准代码风格 (`cargo fmt`)
- 通过所有 lint 检查 (`cargo clippy`)
- 为新功能添加测试
- 更新相关文档

### 提交信息规范

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Type 类型:**
- `feat`: 新功能
- `fix`: Bug 修复
- `docs`: 文档更新
- `style`: 代码格式调整
- `refactor`: 重构
- `test`: 测试相关
- `chore`: 构建/工具链更新

## 📝 License

MIT License - 详见 [LICENSE](LICENSE) 文件

## 🔗 相关文档

- [Firecrawl 集成文档](FIRECRAWL_INTEGRATION.md)
- [模型配置说明](MODEL_CONFIG.md)
- [安装指南 (Windows)](INSTALL_Windows.md)
- [下一步计划](NEXT_STEPS.md)

## 📚 技术参考

- [Axum 框架文档](https://docs.rs/axum/)
- [Tokio 异步运行时](https://tokio.rs/)
- [Firecrawl 官网](https://firecrawl.dev)
- [百度千帆文档](https://cloud.baidu.com/doc/WENXINWORKSHOP/index.html)

---

**Made with ❤️ using Rust**
