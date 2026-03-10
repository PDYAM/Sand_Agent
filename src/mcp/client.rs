use super::{JsonRpcRequest, JsonRpcResponse, McpClient, McpTool};
use anyhow::{Context, Result};
use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::process::{Child, Command};
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};
use tokio::sync::Mutex;
use tracing::{debug, info};

/// 基于标准输入输出 (Stdio) 通信的 MCP 客户端实现
pub struct StdioMcpClient {
    name: String,
    request_id_counter: AtomicUsize,
    // 因为我们需要同时读写而且确保请求响应匹配，简单起见在原型中使用全局 Mutex 锁住收发通道。
    // 在生产环境中推荐为每个请求 spawn 监听对，这里使用简化的同步锁等待模型
    transport: Arc<Mutex<StdioTransport>>,
    _child_process: Arc<Mutex<Child>>, // 保持子进程句柄存活
}

struct StdioTransport {
    writer: FramedWrite<tokio::process::ChildStdin, LinesCodec>,
    reader: FramedRead<tokio::process::ChildStdout, LinesCodec>,
}

impl StdioMcpClient {
    /// 启动一个本地子进程作为 MCP Server
    pub async fn spawn(name: &str, command: &str, args: &[&str]) -> Result<Self> {
        info!("启动本地 MCP Server [{}]: {} {:?}", name, command, args);
        
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit()) // stderr 直接透传到当前网关控制台方便调试
            .spawn()
            .with_context(|| format!("无法拉起 MCP 进程: {}", command))?;

        let stdin = child.stdin.take().expect("Failed to open stdin");
        let stdout = child.stdout.take().expect("Failed to open stdout");

        let writer = FramedWrite::new(stdin, LinesCodec::new());
        let reader = FramedRead::new(stdout, LinesCodec::new());

        Ok(Self {
            name: name.to_string(),
            request_id_counter: AtomicUsize::new(1),
            transport: Arc::new(Mutex::new(StdioTransport { writer, reader })),
            _child_process: Arc::new(Mutex::new(child)),
        })
    }

    /// 发送 JSON-RPC 请求并等待对应 ID 的响应
    async fn send_request(&self, method: &str, params: Option<Value>) -> Result<Value> {
        let req_id = self.request_id_counter.fetch_add(1, Ordering::SeqCst).to_string();
        
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: req_id.clone(),
            method: method.to_string(),
            params,
        };

        let req_str = serde_json::to_string(&request)?;
        debug!(">> MCP Request [{}]: {}", self.name, req_str);

        // 锁定传输层，确保一发一收顺序不串（简化模型）
        let mut transport = self.transport.lock().await;

        transport.writer.send(req_str).await
            .with_context(|| "向 MCP Server 写入请求失败")?;

        // 等待响应
        while let Some(line_result) = transport.reader.next().await {
            let line = line_result.with_context(|| "读取 MCP Server 响应失败")?;
            debug!("<< MCP Response [{}]: {}", self.name, line);

            let response: JsonRpcResponse = serde_json::from_str(&line)
                .with_context(|| format!("解析 JSON-RPC 响应失败: {}", line))?;

            if response.id == req_id {
                if let Some(err) = response.error {
                    return Err(anyhow::anyhow!("MCP 内部错误 ({}): {}", err.code, err.message));
                }
                return Ok(response.result.unwrap_or(Value::Null));
            } else {
                debug!("忽略不匹配的响应 ID: expected {}, got {}", req_id, response.id);
            }
        }

        Err(anyhow::anyhow!("MCP Server 在返回匹配响应前断开连接"))
    }
}

#[async_trait]
impl McpClient for StdioMcpClient {
    fn name(&self) -> &str {
        &self.name
    }

    async fn list_tools(&self) -> Result<Vec<McpTool>> {
        let result = self.send_request("tools/list", None).await?;
        
        // 按照 MCP 规范，tools/list 返回的 result 里通常包含 tools 数组
        let tools_array = result.get("tools")
            .and_then(|v| v.as_array())
            .context("tools/list 返回非法的 tools 格式")?;

        let tools = tools_array.iter()
            .map(|t| {
                Ok(McpTool {
                    name: t.get("name").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
                    description: t.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    input_schema: t.get("inputSchema").cloned().unwrap_or(serde_json::json!({})),
                })
            })
            .collect::<Result<Vec<McpTool>>>()?;

        Ok(tools)
    }

    async fn call_tool(&self, name: &str, arguments: Value) -> Result<Value> {
        let params = serde_json::json!({
            "name": name,
            "arguments": arguments
        });

        let result = self.send_request("tools/call", Some(params)).await?;
        
        // tools/call 通常返回一个内容数组
        let content = result.get("content")
            .cloned()
            .unwrap_or_else(|| result.clone());

        Ok(content)
    }
}
