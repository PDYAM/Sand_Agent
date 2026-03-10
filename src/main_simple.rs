//! Sand Agent - 简化版（无需外部依赖）
//!
//! 这是一个可以在没有 Redis/PostgreSQL 的情况下运行的版本
//! 所有数据存储在内存中

// 注意: 简化版只使用 types 模块，不引入 handlers/agents/llm_providers
// 因为那些模块依赖 Redis 等外部服务
mod types;

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// 简化的会话存储（内存版）
type SessionStore = Arc<RwLock<HashMap<String, Vec<types::Message>>>>;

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

    tracing::info!("🚀 正在启动 Sand Agent (简化版)...");

    // 加载环境变量
    dotenv::dotenv().ok();

    // 创建内存存储
    let sessions: SessionStore = Arc::new(RwLock::new(HashMap::new()));

    // 构建API路由（简化版）
    let app = Router::new()
        // /chat 接口
        .route("/chat", post(chat_handler))
        .route("/health", get(health_check))
        .route("/status", get(system_status))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .with_state(sessions);

    // 启动服务器
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("✅ Sand Agent 已启动 (简化版)");
    tracing::info!("📡 监听地址: http://{}", addr);
    tracing::info!("⚠️  注意: 使用内存存储，重启后数据会丢失");
    tracing::info!("");
    tracing::info!("📚 可用接口:");
    tracing::info!("  POST   /chat       - 实时对话");
    tracing::info!("  GET    /health     - 健康检查");
    tracing::info!("  GET    /status     - 系统状态");
    tracing::info!("");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// 简化的聊天处理器（内存存储）
async fn chat_handler(
    State(sessions): State<SessionStore>,
    Json(payload): Json<types::ChatRequest>,
) -> Result<Json<serde_json::Value>, SimpleErrorResponse> {
    tracing::info!(
        "收到聊天请求 | Session: {} | Messages: {}",
        payload.session_id,
        payload.messages.len()
    );

    // 验证请求
    if payload.messages.is_empty() {
        return Err(SimpleErrorResponse {
            error: "InvalidRequest".to_string(),
            message: "消息列表不能为空".to_string(),
            details: None,
        });
    }

    // 保存消息到内存
    let mut sessions = sessions.write().await;
    let session_messages = sessions.entry(payload.session_id.clone()).or_insert_with(Vec::new);
    session_messages.extend(payload.messages.clone());

    // 模拟AI回复（实际应该调用阿里云API）
    let reply = if let Some(last_msg) = payload.messages.last() {
        match last_msg.content.first() {
            Some(types::Modality::Text(text)) => {
                format!("收到你的消息: {} (这是模拟回复，请配置阿里云API)", text)
            }
            _ => "收到你的消息 (这是模拟回复)".to_string(),
        }
    } else {
        "你好！这是简化版的响应。请配置阿里云API以使用完整功能。".to_string()
    };

    tracing::info!("返回回复: {}", reply);

    Ok(Json(serde_json::json!({
        "status": "success",
        "session_id": payload.session_id,
        "reply": reply,
        "mode": "memory_only"
    })))
}

/// 健康检查
async fn health_check() -> &'static str {
    "OK"
}

/// 系统状态
async fn system_status() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "running",
        "version": env!("CARGO_PKG_VERSION"),
        "mode": "simplified",
        "features": {
            "chat": true,
            "streaming": false,
            "persistency": false,
            "note": "这是简化版本，请安装 Redis 和 Docker 以使用完整功能"
        }
    }))
}

/// 简化版错误响应（独立于 types::ErrorResponse，避免 Deserialize 要求）
#[derive(serde::Serialize)]
struct SimpleErrorResponse {
    error: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<serde_json::Value>,
}

impl IntoResponse for SimpleErrorResponse {
    fn into_response(self) -> axum::response::Response {
        let status = match self.error.as_str() {
            "InvalidRequest" => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(self)).into_response()
    }
}
