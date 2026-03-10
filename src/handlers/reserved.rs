//! 预留接口处理器
//!
//! 部分接口已激活（Agents列表、记忆系统），
//! 其余接口为 Super Agent 未来功能预留

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};

/// 通用 501 响应
fn not_implemented(feature: &str) -> impl IntoResponse {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(serde_json::json!({
            "error": "NotImplemented",
            "message": format!("{}接口尚未实现，敬请期待", feature),
            "version_planned": "0.2.0"
        })),
    )
}

// ============================================================
// Agent 管理接口
// ============================================================

/// POST /agents — 注册/创建 Agent
pub async fn create_agent(
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    not_implemented("创建Agent")
}

/// GET /agents — 列出所有已注册的 Agent ✅ 已激活
pub async fn list_agents(
    State(state): State<crate::AppState>,
) -> impl IntoResponse {
    let cards = state.agent_registry.list_cards();
    Json(serde_json::json!({
        "status": "success",
        "count": cards.len(),
        "agents": cards
    }))
}

/// GET /agents/:agent_id — 获取 Agent 详情
pub async fn get_agent(
    Path(_agent_id): Path<String>,
) -> impl IntoResponse {
    not_implemented("Agent详情")
}

/// DELETE /agents/:agent_id — 删除 Agent
pub async fn delete_agent(
    Path(_agent_id): Path<String>,
) -> impl IntoResponse {
    not_implemented("删除Agent")
}

// ============================================================
// 工具管理接口 ✅ 已激活 (MCP 集成)
// ============================================================

/// GET /tools — 动态发现并列出可用工具 (通过 MCP)
pub async fn list_tools(
    State(state): State<crate::AppState>,
) -> impl IntoResponse {
    match state.mcp_manager.discover_all_tools().await {
        Ok(tools) => {
            // 组装格式化响应
            let formatted_tools: Vec<_> = tools.into_iter().map(|(server, tool)| {
                serde_json::json!({
                    "server": server,
                    "name": tool.name,
                    "description": tool.description,
                    "input_schema": tool.input_schema,
                })
            }).collect();

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "status": "success",
                    "count": formatted_tools.len(),
                    "tools": formatted_tools
                })),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "DiscoveryFailed",
                "message": format!("工具发现失败: {}", e)
            })),
        ),
    }
}

/// POST /tools/:server_name/:tool_name/invoke — 调用对应的 MCP Server 工具
/// 为了区分相同工具名的不同 Server，修改路由为使用 Query 或者增加 server_name
/// 给简化实现，当前以 Payload 中指定 server 为主。
pub async fn invoke_tool(
    State(state): State<crate::AppState>,
    Path(tool_name): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    // 从请求中提取需要路由到的 server 名
    let server_name = payload.get("server")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    
    let arguments = payload.get("arguments")
        .cloned()
        .unwrap_or(serde_json::json!({}));

    if server_name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "InvalidRequest",
                "message": "需在 payload 中提供 `server` 字段以指定 MCP Server"
            })),
        );
    }

    match state.mcp_manager.execute_tool(server_name, &tool_name, arguments).await {
        Ok(result) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "success",
                "tool": tool_name,
                "server": server_name,
                "result": result
            })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "ExecutionFailed",
                "message": format!("工具执行失败: {}", e)
            })),
        ),
    }
}

// ============================================================
// 工作流接口
// ============================================================

/// POST /workflows — 创建工作流
pub async fn create_workflow(
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    not_implemented("创建工作流")
}

/// GET /workflows/:workflow_id — 获取工作流状态
pub async fn get_workflow(
    Path(_workflow_id): Path<String>,
) -> impl IntoResponse {
    not_implemented("工作流状态")
}

// ============================================================
// 记忆/知识库接口 ✅ 已激活
// ============================================================

/// POST /memory/search — 搜索语义记忆
pub async fn search_memory(
    State(state): State<crate::AppState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let query = payload.get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let top_k = payload.get("top_k")
        .and_then(|v| v.as_u64())
        .unwrap_or(5) as usize;

    match state.memory_manager.semantic.retrieve_relevant(query, top_k).await {
        Ok(results) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "success",
                "query": query,
                "count": results.len(),
                "results": results
            })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "SearchFailed",
                "message": format!("搜索失败: {}", e)
            })),
        ),
    }
}

/// POST /memory/store — 存储知识到语义记忆
pub async fn store_memory(
    State(state): State<crate::AppState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let text = payload.get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let metadata = payload.get("metadata")
        .cloned()
        .unwrap_or(serde_json::json!({}));

    if text.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "InvalidRequest",
                "message": "text 字段不能为空"
            })),
        );
    }

    match state.memory_manager.semantic.store_knowledge(text, metadata).await {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": "success",
                "message": "知识已存储到语义记忆"
            })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "StoreFailed",
                "message": format!("存储失败: {}", e)
            })),
        ),
    }
}

// ============================================================
// 插件系统接口
// ============================================================

/// GET /plugins — 列出插件
pub async fn list_plugins() -> impl IntoResponse {
    not_implemented("插件列表")
}

/// POST /plugins/:plugin_id — 安装/启用插件
pub async fn manage_plugin(
    Path(_plugin_id): Path<String>,
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    not_implemented("插件管理")
}

