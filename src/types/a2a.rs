//! Agent-to-Agent (A2A) 通信协议
//!
//! 定义智能体之间的标准化通信格式，
//! 包括 Agent 能力卡片、任务传递和执行结果。

use crate::types::intent::UserIntent;
use crate::types::{Message, TaskPriority, UsageStats};
use serde::{Deserialize, Serialize};

/// Agent 能力卡片 — 描述一个智能体的身份和能力
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCard {
    /// 唯一标识
    pub agent_id: String,
    /// 显示名称
    pub name: String,
    /// 简要描述
    pub description: String,
    /// 能力标签列表
    pub capabilities: Vec<String>,
    /// 可处理的意图类型列表（对应 UserIntent 的 label）
    pub accepted_intents: Vec<String>,
    /// 首选模型（可选）
    pub preferred_model: Option<String>,
}

/// Agent 任务状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AgentTaskStatus {
    /// 已创建，等待执行
    Queued,
    /// 正在执行
    Running,
    /// 执行成功
    Completed,
    /// 执行失败
    Failed,
    /// 已取消
    Cancelled,
}

/// Agent 间任务传递 Payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTask {
    /// 任务唯一 ID
    pub task_id: String,
    /// 发起方 Agent ID（"user" 表示来自用户）
    pub from_agent: String,
    /// 目标 Agent ID
    pub to_agent: String,
    /// 解析出的用户意图
    pub intent: UserIntent,
    /// 对话上下文
    pub context: Vec<Message>,
    /// 期待的输出 JSON Schema（可选）
    pub expected_output_schema: Option<serde_json::Value>,
    /// 任务优先级
    pub priority: TaskPriority,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl AgentTask {
    /// 创建新任务
    pub fn new(
        from_agent: impl Into<String>,
        to_agent: impl Into<String>,
        intent: UserIntent,
        context: Vec<Message>,
    ) -> Self {
        Self {
            task_id: uuid::Uuid::new_v4().to_string(),
            from_agent: from_agent.into(),
            to_agent: to_agent.into(),
            intent,
            context,
            expected_output_schema: None,
            priority: TaskPriority::default(),
            created_at: chrono::Utc::now(),
        }
    }

    /// 设置优先级
    pub fn with_priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }

    /// 设置期待的输出 Schema
    pub fn with_output_schema(mut self, schema: serde_json::Value) -> Self {
        self.expected_output_schema = Some(schema);
        self
    }
}

/// Agent 执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResult {
    /// 对应的任务 ID
    pub task_id: String,
    /// 执行者 Agent ID
    pub agent_id: String,
    /// 执行状态
    pub status: AgentTaskStatus,
    /// 输出内容（结构化 JSON）
    pub output: serde_json::Value,
    /// Token 使用统计
    pub usage: Option<UsageStats>,
    /// 执行耗时（毫秒）
    pub duration_ms: u64,
}

impl AgentResult {
    /// 创建成功结果
    pub fn success(task_id: &str, agent_id: &str, output: serde_json::Value, duration_ms: u64) -> Self {
        Self {
            task_id: task_id.to_string(),
            agent_id: agent_id.to_string(),
            status: AgentTaskStatus::Completed,
            output,
            usage: None,
            duration_ms,
        }
    }

    /// 创建失败结果
    pub fn failure(task_id: &str, agent_id: &str, error: &str, duration_ms: u64) -> Self {
        Self {
            task_id: task_id.to_string(),
            agent_id: agent_id.to_string(),
            status: AgentTaskStatus::Failed,
            output: serde_json::json!({ "error": error }),
            usage: None,
            duration_ms,
        }
    }

    /// 设置 usage
    pub fn with_usage(mut self, usage: UsageStats) -> Self {
        self.usage = Some(usage);
        self
    }

    /// 提取文本输出（如果是纯文本结果）
    pub fn text_output(&self) -> Option<&str> {
        self.output.get("text").and_then(|v| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_card_serialization() {
        let card = AgentCard {
            agent_id: "coder-001".to_string(),
            name: "代码专家".to_string(),
            description: "擅长多语言代码生成".to_string(),
            capabilities: vec!["code_generation".to_string(), "code_review".to_string()],
            accepted_intents: vec!["code_generation".to_string()],
            preferred_model: Some("qwen3-coder-next".to_string()),
        };

        let json = serde_json::to_string_pretty(&card).unwrap();
        assert!(json.contains("coder-001"));
        assert!(json.contains("code_generation"));
    }

    #[test]
    fn test_agent_task_creation() {
        let task = AgentTask::new(
            "router",
            "coder-001",
            UserIntent::CodeGeneration {
                language: "rust".to_string(),
                requirements: "实现快速排序".to_string(),
            },
            vec![Message::user("帮我用Rust写一个快速排序")],
        );

        assert_eq!(task.from_agent, "router");
        assert_eq!(task.to_agent, "coder-001");
        assert!(!task.task_id.is_empty());
    }

    #[test]
    fn test_agent_result_success() {
        let result = AgentResult::success(
            "task-123",
            "coder-001",
            serde_json::json!({ "text": "fn quick_sort() { ... }" }),
            1500,
        );

        assert_eq!(result.status, AgentTaskStatus::Completed);
        assert_eq!(result.text_output(), Some("fn quick_sort() { ... }"));
    }

    #[test]
    fn test_agent_result_failure() {
        let result = AgentResult::failure("task-456", "research-001", "API rate limited", 200);
        assert_eq!(result.status, AgentTaskStatus::Failed);
        assert_eq!(result.duration_ms, 200);
    }
}
