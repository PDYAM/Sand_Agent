use super::{McpTool, SharedMcpClient};
use anyhow::{Context, Result};
use dashmap::DashMap;
use serde_json::Value;
use tracing::{info, warn};

/// 管理多个 MCP 连接和工具分发
#[derive(Default)]
pub struct McpToolManager {
    // 维护不同 MCP Server 的名称 -> 客户端连接的映射
    clients: DashMap<String, SharedMcpClient>,
}

impl McpToolManager {
    pub fn new() -> Self {
        Self {
            clients: DashMap::new(),
        }
    }

    /// 注册一个新的 MCP Client (Server)
    pub fn register_client(&self, client: SharedMcpClient) {
        let name = client.name().to_string();
        info!("🔌 注册 MCP Server: {}", name);
        self.clients.insert(name, client);
    }

    /// 动态获取所有已连接 Server 的可用工具列表
    pub async fn discover_all_tools(&self) -> Result<Vec<(String, McpTool)>> {
        let mut all_tools = Vec::new();

        // 收集所有 client 引用以避免跨 await 借用 DashMap 的 Ref
        let snapshots: Vec<(String, SharedMcpClient)> = self.clients
            .iter()
            .map(|kv| (kv.key().clone(), kv.value().clone()))
            .collect();

        // 遍历所有连接的 Client，请求 tools/list
        for (server_name, client) in snapshots {
            match client.list_tools().await {
                Ok(tools) => {
                    info!("🔍 从 MCP Server [{}] 发现了 {} 个工具", server_name, tools.len());
                    for tool in tools {
                        all_tools.push((server_name.clone(), tool));
                    }
                }
                Err(e) => {
                    warn!("⚠️ 无法从 MCP Server [{}] 获取工具列表: {}", server_name, e);
                }
            }
        }

        Ok(all_tools)
    }

    /// 跨所有 Server 执行特定的工具
    pub async fn execute_tool(&self, server_name: &str, tool_name: &str, arguments: Value) -> Result<Value> {
        let client = self.clients
            .get(server_name)
            .with_context(|| format!("未找到 MCP Server 连接: {}", server_name))?
            .clone();

        info!("⚙️ 正在通过 MCP 执行 {} 上的工具 {}...", server_name, tool_name);
        
        let inner_args = arguments.clone();
        
        // 发送给目标 Server
        let result = client.call_tool(tool_name, inner_args).await?;
        
        Ok(result)
    }
}
