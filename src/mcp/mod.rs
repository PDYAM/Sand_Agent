//! MCP (Model Context Protocol) 模块
//!
//! 负责与外部 MCP Server 进行通信，实现工具的动态发现和调用。

pub mod client;
pub mod manager;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// MCP 工具定义 (对应 MCP Server 返回的工具卡片)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value, // JSON Schema 定义输入参数
}

/// 发送给 MCP Server 的基础结构 (JSON-RPC 2.0 风格)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: String,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// 从 MCP Server 接收的基础结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// MCP 客户端基础特征 (抽象底层传输，如 Stdio / SSE)
#[async_trait]
pub trait McpClient: Send + Sync {
    /// 动态获取 Server 上可用的所有工具
    async fn list_tools(&self) -> anyhow::Result<Vec<McpTool>>;

    /// 执行特定的工具
    async fn call_tool(&self, name: &str, arguments: Value) -> anyhow::Result<Value>;
    
    /// 获取客户端状态/名称
    fn name(&self) -> &str;
}

pub type SharedMcpClient = Arc<dyn McpClient + Send + Sync + 'static>;
