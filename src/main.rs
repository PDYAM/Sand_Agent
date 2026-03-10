//! Sand Agent - 标准化神经总线
//!
//! 一个类型安全、高性能的AI智能体网关系统
//! 提供三大核心接口：/chat、/ingest、/analyze

mod agents;
mod handlers;
mod llm_providers;
mod storage;
mod types;
mod experts;
mod orchestrator;
mod memory;
mod mcp;
mod services;

use agents::SessionManager;
use handlers::ingest::IngestManager;
use handlers::analyze::TaskPlanner;
use memory::MemoryManager;
use memory::compressor::MemoryCompressor;
use mcp::manager::McpToolManager;
use orchestrator::registry::AgentRegistry;
use orchestrator::router::ModelRouter;
use std::sync::Arc;

// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub session_manager: Arc<SessionManager>,
    pub ingest_manager: Arc<IngestManager>,
    pub task_planner: Arc<TaskPlanner>,
    pub agent_registry: Arc<AgentRegistry>,
    pub memory_manager: Arc<MemoryManager>,
    pub mcp_manager: Arc<McpToolManager>,
    pub input_guard: Arc<crate::orchestrator::guard::InputGuard>,
    pub output_guard: Arc<crate::orchestrator::guard::OutputGuard>,
    pub reflexion_engine: Arc<crate::orchestrator::reflexion::ReflexionEngine>,
}

use axum::{
    routing::{get, post},
    Router,
};
use llm_providers::{LLMConfig, ModelType};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sand_agent=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🚀 正在启动 Sand Agent...");

    // 加载环境变量
    dotenv::dotenv().ok();

    // 初始化配置
    let timeout_secs = std::env::var("LLM_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(300);

    let llm_config = LLMConfig {
        api_key: std::env::var("ALIYUN_API_KEY")
            .unwrap_or_else(|_| "sk-Mg4PRXJ1P6ufbbNZU02pMyDnon2j7Mil1Zs5ZJ4bXyL1N9GX".to_string()),
        base_url: std::env::var("ALIYUN_BASE_URL")
            .unwrap_or_else(|_| "https://wellapi.ai/v1".to_string()),
        default_model: ModelType::Gpt54, 
        timeout: std::time::Duration::from_secs(timeout_secs),
        max_retries: 3,
    };

    // 初始化三层记忆系统 (带文件持久化)
    let current_dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let memory_manager = Arc::new(MemoryManager::file_backed("data/state_memory.json", current_dir));
    tracing::info!("🧠 三层记忆系统已初始化 (State | Episodic | Semantic | Rules)");

    // 初始化智能路由器
    let model_router = Arc::new(ModelRouter::new(0.2));
    tracing::info!("🔀 动态模型路由器已配置，算力分级阈值: 0.2");

    // 配置基础模型与备用降级模型
    let primary_provider = Arc::new(llm_providers::DashScopeProvider::new(llm_config.clone()));
    let mut fallback_config = llm_config.clone();
    fallback_config.default_model = ModelType::DeepSeekV32; // 降级模型
    let fallback_provider = Arc::new(llm_providers::DashScopeProvider::new(fallback_config));
    
    // 组装具有高可用自动转移能力的 Fallback Provider
    let llm_arc: Arc<dyn llm_providers::LLMProvider> = Arc::new(
        llm_providers::FallbackProvider::new(
            primary_provider, 
            fallback_provider, 
            Some(ModelType::DeepSeekV32)
        )
    );

    // 初始化安全护栏
    let input_guard = Arc::new(crate::orchestrator::guard::InputGuard::new());
    let output_guard = Arc::new(crate::orchestrator::guard::OutputGuard::new());

    // 初始化反思引擎
    let reflexion_engine = Arc::new(crate::orchestrator::reflexion::ReflexionEngine::new(llm_arc.clone()));

    // 1. 初始化 Agent 注册中心
    let mut registry = AgentRegistry::new();
    registry.register(Arc::new(experts::research::ResearchAgent::new(llm_arc.clone())));
    registry.register(Arc::new(experts::coder::CoderAgent::new(llm_arc.clone())));
    registry.register(Arc::new(experts::analyst::AnalystAgent::new(llm_arc.clone())));
    registry.register(Arc::new(experts::translator::TranslatorAgent::new(llm_arc.clone())));
    registry.register(Arc::new(experts::filesystem::FileSystemAgent::new()));
    
    // 为搜索专家配置专用的百度千帆 LLM (使用同款 BAIDU_API_KEY)
    let qianfan_llm: Arc<dyn llm_providers::LLMProvider> = if let Ok(baidu_key) = std::env::var("BAIDU_API_KEY") {
        let q_config = llm_providers::LLMConfig {
            api_key: baidu_key,
            base_url: "https://qianfan.baidubce.com/v2".to_string(),
            default_model: ModelType::DeepSeekV3Qianfan,
            timeout: std::time::Duration::from_secs(60),
            max_retries: 2,
        };
        Arc::new(llm_providers::DashScopeProvider::new(q_config))
    } else {
        llm_arc.clone()
    };
    
    let researcher_agent = Arc::new(experts::researcher::ResearcherAgent::new(
        llm_arc.clone(),
        reflexion_engine.clone(),
    ));
    registry.register(researcher_agent.clone());
    registry.register(Arc::new(experts::search::SearchAgent::new(qianfan_llm)));
    registry.register(Arc::new(experts::browser::BrowserAgent::new()));
    registry.register(Arc::new(experts::executor::ExecutorAgent::new()));

    tracing::info!("🤖 已注册 {} 个专家智能体", registry.count());
    let agent_registry = Arc::new(registry);

    // 2. 初始化 SessionManager (现在需要 agent_registry)
    let session_manager = Arc::new(
        SessionManager::new(
            llm_arc.clone(), 
            model_router.clone(), 
            memory_manager.clone(),
            input_guard.clone(),
            output_guard.clone(),
            agent_registry.clone(),
        ).expect("Failed to create session manager")
    );

    let ingest_manager = Arc::new(handlers::ingest::IngestManager::new());
    let task_planner = Arc::new(handlers::analyze::TaskPlanner::new());
    
    // 给 ResearcherAgent 注入 Registry 的弱引用和 MemoryManager
    researcher_agent.set_registry(Arc::downgrade(&agent_registry)).await;
    researcher_agent.set_memory(memory_manager.clone()).await;

    // 启动记忆压缩器后台监控
    let compressor = Arc::new(MemoryCompressor::with_defaults(llm_arc.clone()));
    // 这里以 session:global 为演示（实际项目中可按活跃 session 扫描或分片）
    compressor.start_background_monitor("global-session".to_string(), memory_manager.clone(), 60);

    // 初始化 MCP 工具管理器
    let mcp_manager = Arc::new(McpToolManager::new());
    // (未来此处可自动扫描配置目录拉起各类 Stdio Server 或连接远程 SSE Server)
    tracing::info!("🛠️ MCP 工具管理器已初始化");

    let app_state = AppState {
        session_manager: session_manager.clone(),
        ingest_manager,
        task_planner,
        agent_registry,
        memory_manager,
        mcp_manager,
        input_guard,
        output_guard,
        reflexion_engine,
    };

    // 构建API路由
    let app = Router::new()
        // /chat 相关接口
        // /chat 相关接口
        .route("/", get(|| async { 
            axum::response::Response::builder()
                .header("content-type", "text/html; charset=utf-8")
                .body(axum::body::Body::from(include_str!("../static/index.html")))
                .unwrap()
        }))
        .route("/chat", post(handlers::chat::chat_handler))
        .route("/chat/stream", post(handlers::chat::chat_stream_handler))
        .route("/chat/:session_id", get(handlers::chat::get_session_history)
            .delete(handlers::chat::delete_session))

        // /ingest 相关接口
        .route("/ingest", post(handlers::ingest::ingest_handler))
        .route("/ingest/:job_id", get(handlers::ingest::get_ingest_status))

        // /analyze 相关接口
        .route("/analyze", post(handlers::analyze::analyze_handler))
        .route("/analyze/:job_id", get(handlers::analyze::get_analyze_status))

        // 通用任务查询
        .route("/jobs/:job_id", get(handlers::analyze::get_job_status))

        // ========== 预留接口（501 Not Implemented） ==========

        // Agent 管理
        .route("/agents", post(handlers::reserved::create_agent)
            .get(handlers::reserved::list_agents))
        .route("/agents/:agent_id", get(handlers::reserved::get_agent)
            .delete(handlers::reserved::delete_agent))

        // 工具管理
        .route("/tools", get(handlers::reserved::list_tools))
        .route("/tools/:tool_id/invoke", post(handlers::reserved::invoke_tool))

        // 工作流
        .route("/workflows", post(handlers::reserved::create_workflow))
        .route("/workflows/:workflow_id", get(handlers::reserved::get_workflow))

        // 记忆/知识库
        .route("/memory/search", post(handlers::reserved::search_memory))
        .route("/memory/store", post(handlers::reserved::store_memory))

        // 插件系统
        .route("/plugins", get(handlers::reserved::list_plugins))
        .route("/plugins/:plugin_id", post(handlers::reserved::manage_plugin))

        // 健康检查
        .route("/health", get(health_check))

        // 系统状态
        .route("/status", get(system_status))

        // 静态文件服务
        .nest_service("/static", ServeDir::new("static"))
        .fallback_service(ServeDir::new("static"))

        // 注入共享状态
        .with_state(app_state)

        // 添加中间件
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http());

    // 启动服务器
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("✅ Sand Agent 已启动");
    tracing::info!("📡 监听地址: http://{}", addr);
    tracing::info!("🔑 使用的模型: {}", llm_config.default_model.as_str());
    tracing::info!("");
    tracing::info!("📚 可用接口:");
    tracing::info!("  POST   /chat              - 实时对话");
    tracing::info!("  POST   /chat/stream       - 流式对话");
    tracing::info!("  GET    /chat/:id          - 会话历史");
    tracing::info!("  DELETE /chat/:id          - 清除会话");
    tracing::info!("  POST   /ingest            - 数据摄入");
    tracing::info!("  GET    /ingest/:id        - 摄入任务状态");
    tracing::info!("  POST   /analyze           - 深度分析");
    tracing::info!("  GET    /analyze/:id       - 分析任务状态");
    tracing::info!("  GET    /health            - 健康检查");
    tracing::info!("  GET    /status            - 系统状态");
    tracing::info!("");
    tracing::info!("📦 预留接口 (501 Not Implemented):");
    tracing::info!("  POST   /agents            - 创建Agent");
    tracing::info!("  GET    /agents            - Agent列表");
    tracing::info!("  GET    /agents/:id        - Agent详情");
    tracing::info!("  DELETE /agents/:id        - 删除Agent");
    tracing::info!("  GET    /tools             - 工具列表");
    tracing::info!("  POST   /tools/:id/invoke  - 调用工具");
    tracing::info!("  POST   /workflows         - 创建工作流");
    tracing::info!("  GET    /workflows/:id     - 工作流状态");
    tracing::info!("  POST   /memory/search     - 搜索记忆");
    tracing::info!("  POST   /memory/store      - 存储记忆");
    tracing::info!("  GET    /plugins           - 插件列表");
    tracing::info!("  POST   /plugins/:id       - 插件管理");
    tracing::info!("");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// 健康检查接口
async fn health_check() -> &'static str {
    "OK"
}

/// 系统状态接口
async fn system_status() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "running",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime": {
            "start_time": chrono::Utc::now().to_rfc3339(),
        },
        "features": {
            "chat": true,
            "ingest": true,
            "analyze": true,
            "streaming": true
        },
        "models": {
            "default": "gemini-3-flash-preview",
            "available": [
                "gemini-3-flash-preview",
                "qwen-max",
                "glm-4.7",
                "deepseek-v3.2"
            ]
        }
    }))
}
