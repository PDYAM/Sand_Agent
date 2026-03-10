//! 记忆压缩器
//!
//! 监控状态记忆的 Token 用量，当超过阈值时：
//! 1. 调用 LLM 将当前上下文总结为核心事实
//! 2. 将总结存入语义记忆
//! 3. 清空状态记忆
//!
//! 保持系统始终轻盈高效。

use crate::llm_providers::{LLMProvider, ModelType};
use crate::memory::MemoryManager;
use crate::types::Message;
use std::sync::Arc;

/// 记忆压缩器
pub struct MemoryCompressor {
    llm: Arc<dyn LLMProvider>,
    /// Token 阈值（超过此值触发压缩）
    threshold: usize,
}

impl MemoryCompressor {
    pub fn new(llm: Arc<dyn LLMProvider>, threshold: usize) -> Self {
        Self { llm, threshold }
    }

    /// 默认配置（阈值 4000 tokens）
    pub fn with_defaults(llm: Arc<dyn LLMProvider>) -> Self {
        Self::new(llm, 4000)
    }

    /// 检查并在必要时执行压缩
    pub async fn compress_if_needed(
        &self,
        session_id: &str,
        memory: &MemoryManager,
    ) -> anyhow::Result<bool> {
        let tokens = memory.state.estimate_tokens(session_id).await?;

        if tokens < self.threshold {
            return Ok(false);
        }

        tracing::info!(
            "🗜️ 触发记忆压缩 | Session: {} | Tokens: {} / {}",
            session_id,
            tokens,
            self.threshold
        );

        // Step 1: 获取当前上下文
        let context = memory.state.get_context(session_id).await?;

        // Step 2: 调用 LLM 总结
        let summary = self.summarize_context(&context).await?;

        // Step 3: 存入语义记忆
        memory.semantic.store_knowledge(
            &summary,
            serde_json::json!({
                "source": "memory_compression",
                "session_id": session_id,
                "original_tokens": tokens,
                "compressed_at": chrono::Utc::now().to_rfc3339(),
            }),
        ).await?;

        // Step 4: 记录压缩事件到情景记忆
        memory.episodic.append_event(
            crate::memory::EventLog::new(
                session_id,
                "memory_compression",
                serde_json::json!({
                    "original_tokens": tokens,
                    "summary_length": summary.len(),
                }),
            ),
        ).await?;

        // Step 5: 清空状态记忆
        memory.state.clear_state(session_id).await?;

        tracing::info!(
            "✅ 记忆压缩完成 | Session: {} | {} tokens → {} chars summary",
            session_id,
            tokens,
            summary.len()
        );

        Ok(true)
    }

    /// 调用 LLM 将长上下文总结为核心事实
    async fn summarize_context(&self, context: &str) -> anyhow::Result<String> {
        let messages = vec![
            Message::system(
                "你是一个记忆压缩专家。请将以下对话上下文总结为简洁的核心事实列表。\n\
                要求：\n\
                1. 保留关键信息：用户偏好、重要决定、技术细节\n\
                2. 删除重复和冗余内容\n\
                3. 使用简短的要点格式\n\
                4. 总结不超过 500 字"
            ),
            Message::user(format!("请总结以下上下文：\n\n{}", context)),
        ];

        let summary = self.llm
            .chat(&messages, Some(ModelType::Qwen35Plus))
            .await?;

        Ok(summary)
    }

    /// 启动后台定期压缩监控任务
    pub fn start_background_monitor(
        self: Arc<Self>,
        session_id: String,
        memory: Arc<MemoryManager>,
        interval_secs: u64,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(
                tokio::time::Duration::from_secs(interval_secs),
            );

            loop {
                interval.tick().await;

                match self.compress_if_needed(&session_id, &memory).await {
                    Ok(true) => {
                        tracing::debug!("后台压缩已执行 | Session: {}", session_id);
                    }
                    Ok(false) => {
                        // 未达到阈值，正常
                    }
                    Err(e) => {
                        tracing::error!("后台压缩失败 | Session: {} | Error: {}", session_id, e);
                    }
                }
            }
        })
    }
}
