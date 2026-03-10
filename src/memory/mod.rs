//! 三层记忆管理架构
//!
//! - **StateMemory**: 高频读写的会话状态缓存
//! - **EpisodicMemory**: 仅追加的事件日志（审计 + 反思）
//! - **SemanticMemory**: 跨会话的长期知识向量检索
//! - **MemoryManager**: 统一管理器 + 记忆压缩

pub mod state;
pub mod episodic;
pub mod semantic;
pub mod compressor;
pub mod rules;

use crate::memory::rules::RuleManager;
use tokio::sync::RwLock;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ============== 事件日志结构 ==============

/// 情景记忆事件日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLog {
    /// 时间戳 (ISO 8601)
    pub timestamp: String,
    /// 事件类型: "user_input", "agent_call", "tool_call", "llm_response", "error"
    pub event_type: String,
    /// 触发事件的 Agent ID（可选）
    pub agent_id: Option<String>,
    /// 关联的 session ID
    pub session_id: String,
    /// 事件负载（自由格式 JSON）
    pub payload: serde_json::Value,
}

impl EventLog {
    pub fn new(
        session_id: impl Into<String>,
        event_type: impl Into<String>,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            timestamp: chrono::Utc::now().to_rfc3339(),
            event_type: event_type.into(),
            agent_id: None,
            session_id: session_id.into(),
            payload,
        }
    }

    pub fn with_agent(mut self, agent_id: impl Into<String>) -> Self {
        self.agent_id = Some(agent_id.into());
        self
    }

    /// 快捷方式：记录用户输入
    pub fn user_input(session_id: &str, text: &str) -> Self {
        Self::new(session_id, "user_input", serde_json::json!({ "text": text }))
    }

    /// 快捷方式：记录 LLM 响应
    pub fn llm_response(session_id: &str, text: &str, model: &str) -> Self {
        Self::new(session_id, "llm_response", serde_json::json!({
            "text": text,
            "model": model,
        }))
    }

    /// 快捷方式：记录错误
    pub fn error(session_id: &str, error: &str) -> Self {
        Self::new(session_id, "error", serde_json::json!({ "error": error }))
    }
}

// ============== 语义记忆条目 ==============

/// 语义记忆中的知识条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeEntry {
    /// 唯一 ID
    pub id: String,
    /// 知识文本
    pub text: String,
    /// 元数据（来源 session、Agent 等）
    pub metadata: serde_json::Value,
    /// 存储时间
    pub stored_at: String,
}

// ============== Trait 定义 ==============

/// 状态记忆 Trait —— 高频读写，内存级别
#[async_trait]
pub trait StateMemory: Send + Sync {
    /// 设置会话变量
    async fn set_variable(&self, session_id: &str, key: &str, value: &str) -> anyhow::Result<()>;
    /// 获取会话变量
    async fn get_variable(&self, session_id: &str, key: &str) -> anyhow::Result<Option<String>>;
    /// 获取会话的完整上下文（所有变量拼接）
    async fn get_context(&self, session_id: &str) -> anyhow::Result<String>;
    /// 清空某个会话的全部状态
    async fn clear_state(&self, session_id: &str) -> anyhow::Result<()>;
    /// 估算当前上下文的 Token 数
    async fn estimate_tokens(&self, session_id: &str) -> anyhow::Result<usize>;
}

/// 情景记忆 Trait —— 仅追加模式
#[async_trait]
pub trait EpisodicMemory: Send + Sync {
    /// 追加事件（不可修改已有事件）
    async fn append_event(&self, event: EventLog) -> anyhow::Result<()>;
    /// 获取某个会话最近 N 条事件
    async fn get_trajectory(&self, session_id: &str, limit: usize) -> anyhow::Result<Vec<EventLog>>;
    /// 获取某个会话的完整事件轨迹
    async fn get_full_trajectory(&self, session_id: &str) -> anyhow::Result<Vec<EventLog>>;
}

/// 语义记忆 Trait —— 长期知识检索
#[async_trait]
pub trait SemanticMemory: Send + Sync {
    /// 存储知识条目
    async fn store_knowledge(&self, text: &str, metadata: serde_json::Value) -> anyhow::Result<()>;
    /// 检索与 query 最相关的 top_k 条知识
    async fn retrieve_relevant(&self, query: &str, top_k: usize) -> anyhow::Result<Vec<KnowledgeEntry>>;
}

// ============== MemoryManager ==============

/// 统一记忆管理器
pub struct MemoryManager {
    pub state: Arc<dyn StateMemory>,
    pub episodic: Arc<dyn EpisodicMemory>,
    pub semantic: Arc<dyn SemanticMemory>,
    pub rules: Arc<RwLock<RuleManager>>,
}

impl MemoryManager {
    pub fn new(
        state: Arc<dyn StateMemory>,
        episodic: Arc<dyn EpisodicMemory>,
        semantic: Arc<dyn SemanticMemory>,
        workdir: std::path::PathBuf,
    ) -> Self {
        let mut rules = RuleManager::new(workdir);
        let _ = rules.reload();
        Self { 
            state, 
            episodic, 
            semantic,
            rules: Arc::new(RwLock::new(rules))
        }
    }

    /// 创建全内存实现的 MemoryManager（用于开发/测试）
    pub fn in_memory() -> Self {
        Self {
            state: Arc::new(state::InMemoryStateMemory::new()),
            episodic: Arc::new(episodic::InMemoryEpisodicMemory::new()),
            semantic: Arc::new(semantic::InMemorySemanticMemory::new()),
            rules: Arc::new(RwLock::new(RuleManager::new("."))),
        }
    }

    /// 创建带文件持久化状态的 MemoryManager
    pub fn file_backed(state_path: impl Into<std::path::PathBuf>, workdir: std::path::PathBuf) -> Self {
        let mut rules = RuleManager::new(workdir);
        let _ = rules.reload();
        Self {
            state: Arc::new(state::InMemoryStateMemory::file_backed(state_path)),
            episodic: Arc::new(episodic::InMemoryEpisodicMemory::new()),
            semantic: Arc::new(semantic::InMemorySemanticMemory::new()),
            rules: Arc::new(RwLock::new(rules)),
        }
    }

    /// 记录用户输入事件
    pub async fn log_user_input(&self, session_id: &str, text: &str) -> anyhow::Result<()> {
        self.episodic.append_event(EventLog::user_input(session_id, text)).await
    }

    /// 记录 LLM 响应事件
    pub async fn log_llm_response(&self, session_id: &str, text: &str, model: &str) -> anyhow::Result<()> {
        self.episodic.append_event(EventLog::llm_response(session_id, text, model)).await
    }

    /// 检查是否需要记忆压缩
    pub async fn check_compression_needed(&self, session_id: &str, threshold: usize) -> anyhow::Result<bool> {
        let tokens = self.state.estimate_tokens(session_id).await?;
        Ok(tokens >= threshold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_log_creation() {
        let event = EventLog::user_input("sess-1", "你好");
        assert_eq!(event.event_type, "user_input");
        assert_eq!(event.session_id, "sess-1");
        assert!(event.agent_id.is_none());
    }

    #[test]
    fn test_event_log_with_agent() {
        let event = EventLog::new("sess-1", "agent_call", serde_json::json!({}))
            .with_agent("coder-001");
        assert_eq!(event.agent_id, Some("coder-001".to_string()));
    }

    #[test]
    fn test_knowledge_entry_serialization() {
        let entry = KnowledgeEntry {
            id: "k-1".to_string(),
            text: "用户偏好 Rust".to_string(),
            metadata: serde_json::json!({"session": "s-1"}),
            stored_at: chrono::Utc::now().to_rfc3339(),
        };
        let json = serde_json::to_string(&entry).unwrap();
        assert!(json.contains("用户偏好 Rust"));
    }
}
