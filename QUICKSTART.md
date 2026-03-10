# 🚀 Sand Agent - 快速开始指�?

## 📦 项目文件清单

```
sand_agent/
├── Cargo.toml                   # Rust依赖配置
├── Cargo.lock                   # 依赖锁定文件
├── Dockerfile                   # Docker镜像构建
├── docker-compose.yml           # 多容器编�?
├── Makefile                     # 开发命令快捷方�?
├── README.md                    # 完整文档
├── QUICKSTART.md               # 本文�?
├── init.sql                    # 数据库初始化脚本
├── .env.example                # 环境变量模板
├── .gitignore                  # Git忽略配置
�?
└── src/
    ├── main.rs                 # 程序入口
    �?
    ├── types/
    �?  └── mod.rs              # 核心数据结构
    �?                           # - Modality (多模态枚�?
    �?                           # - Message (消息对象)
    �?                           # - ChatRequest/Response
    �?                           # - IngestPayload/Response
    �?                           # - AnalyzeRequest/Response
    �?
    ├── llm_providers/
    �?  └── mod.rs              # 阿里云LLM集成
    �?                           # - DashScope Provider
    �?                           # - 流式/非流式调�?
    �?                           # - 智能模型路由
    �?
    ├── agents/
    �?  └── mod.rs              # 会话管理
    �?                           # - SessionManager
    �?                           # - 意图识别
    �?                           # - 上下文管�?
    �?
    ├── handlers/
    �?  ├── mod.rs              # 处理器模块导�?
    �?  ├── chat.rs             # /chat 接口
    �?  �?                       # - 普通对�?
    �?  �?                       # - 流式对话 (SSE)
    �?  �?                       # - 会话历史查询
    �?  �?
    �?  ├── ingest.rs           # /ingest 接口
    �?  �?                       # - 数据摄入任务提交
    �?  �?                       # - 异步处理队列
    �?  �?                       # - 任务状态查�?
    �?  �?
    �?  └── analyze.rs          # /analyze 接口
    �?                           # - 深度分析任务
    �?                           # - DAG任务规划
    �?                           # - 任务状态查�?
    �?
    └── storage/
        ├── mod.rs              # 存储模块导出
        ├── redis.rs            # Redis管理
        ├── postgres.rs         # PostgreSQL管理
        └── vector.rs           # 向量数据�?
```

## 🎯 下一步行�?

### 1. 环境准备

```bash
# 安装Rust工具�?
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装Docker
# Windows: https://docs.docker.com/desktop/install/windows-install/
# Mac: https://docs.docker.com/desktop/install/mac-install/
# Linux: curl -fsSL https://get.docker.com | sh
```

### 2. 配置阿里云API

```bash
# 复制环境变量模板
cp .env.example .env

# 编辑.env文件，确认以下配置：
# ALIYUN_API_KEY=sk-sp-cc44e907810e4e149455a8c3a4a58193
# ALIYUN_BASE_URL=https://coding.dashscope.aliyuncs.com/v1
```

### 3. 启动服务

**方式A: Docker部署（推荐）**

```bash
# 启动所有服�?
docker-compose up -d

# 查看启动日志
docker-compose logs -f gateway

# 等待服务就绪后测�?
curl http://localhost:3000/health
```

**方式B: 本地开�?*

```bash
# 仅启动依赖服�?
docker-compose up redis postgres qdrant -d

# 本地运行Rust项目
cargo run

# 或者使用Make命令
make run
```

### 4. 测试接口

```bash
# 健康检�?
curl http://localhost:3000/health

# 测试/chat接口
curl -X POST http://localhost:3000/chat \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "test-123",
    "messages": [
      {"role": "user", "content": [{"type": "text", "data": "你好，请介绍一下你自己"}]}
    ]
  }'

# 测试/ingest接口
curl -X POST http://localhost:3000/ingest \
  -H "Content-Type: application/json" \
  -d '{
    "source_id": "doc-001",
    "data_type": "pdf",
    "raw_data": "test data"
  }'

# 测试/analyze接口
curl -X POST http://localhost:3000/analyze \
  -H "Content-Type: application/json" \
  -d '{
    "task_id": "task-001",
    "analysis_type": "report_generation",
    "parameters": {"topic": "AI技术趋�?}
  }'
```

## 📊 架构亮点

### 类型安全优势

```rust
// �?正确的请�?
let req = ChatRequest {
    session_id: "user-123".to_string(),
    messages: vec![Message::user("你好")],
    stream: false,
};

// �?错误的请求会在编译时被拒绝！
// let req = ChatRequest {
//     session_id: "",  // 空字符串会导致运行时错误
//     messages: vec![], // 空消息会在handler层被拦截
// };
```

### 流式响应示例

```bash
# 测试流式对话
curl -N -X POST http://localhost:3000/chat/stream \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "test",
    "messages": [
      {"role": "user", "content": [{"type": "text", "data": "用Python写一个快速排�?}]}
    ],
    "stream": true,
    "model": "qwen-coder-next"
  }'
```

## 🔧 开发命�?

```bash
make help        # 查看所有可用命�?
make build       # 编译项目
make run         # 运行项目
make test        # 运行测试
make fmt         # 格式化代�?
make clean       # 清理构建文件

docker-compose up        # 启动所有服�?
docker-compose down      # 停止所有服�?
docker-compose logs -f   # 查看日志
```

## 🐛 故障排查

### 问题1: 编译错误

```bash
# 更新Rust工具�?
rustup update stable

# 清理并重新编�?
cargo clean && cargo build
```

### 问题2: Redis连接失败

```bash
# 检查Redis是否运行
docker-compose ps redis

# 查看Redis日志
docker-compose logs redis
```

### 问题3: API调用失败

```bash
# 检查环境变�?
cat .env

# 查看网关日志
docker-compose logs gateway

# 测试Redis连接
redis-cli -h 127.0.0.1 -p 6379 ping
```

## 📈 性能优化建议

1. **启用Redis缓存**: 会话状态已自动缓存
2. **连接�?*: PostgreSQL和Redis都使用连接池
3. **异步处理**: /ingest�?analyze已使用后台队�?
4. **流式响应**: 大文本生成使用流式接�?

## 🔐 生产部署

```bash
# 1. 使用强密�?
export REDIS_PASSWORD=your_strong_password
export POSTGRES_PASSWORD=your_strong_password

# 2. 配置HTTPS
# 修改nginx.conf添加SSL证书

# 3. 启用Nginx
docker-compose --profile with-nginx up -d

# 4. 配置监控
# TODO: 集成Prometheus + Grafana
```

## 📚 扩展阅读

- [Rust异步编程指南](https://rust-lang.github.io/async-book/)
- [Axum框架文档](https://docs.rs/axum/)
- [阿里云DashScope API文档](https://help.aliyun.com/zh/dashscope/)
- [Redis最佳实践](https://redis.io/docs/manual/patterns/)
- [Qdrant向量数据库](https://qdrant.tech/documentation/)

---

**开始构建你的AI智能体系统吧�?* 🚀
