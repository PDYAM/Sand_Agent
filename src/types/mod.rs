//! 核心数据结构模块 - Layer 1
//!
//! 强类型系统确保数据安全性，所有API请求都会被严格校验

pub mod intent;
pub mod a2a;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 多模态内容枚举：强制规范输入类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Modality {
    #[serde(rename = "text")]
    Text(String),

    #[serde(rename = "image_url")]
    ImageUrl(String),

    #[serde(rename = "audio_url")]
    AudioUrl(String),

    #[serde(rename = "file_url")]
    FileUrl { url: String, mime_type: String },
}

/// 标准化消息对象
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: Vec<Modality>,
}

impl Message {
    pub fn new(role: impl Into<String>, content: Vec<Modality>) -> Self {
        Self {
            role: role.into(),
            content,
        }
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self::new("user", vec![Modality::Text(text.into())])
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self::new("assistant", vec![Modality::Text(text.into())])
    }

    pub fn system(text: impl Into<String>) -> Self {
        Self::new("system", vec![Modality::Text(text.into())])
    }
}

/// /chat 接口的请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub session_id: String,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub stream: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
}

/// /chat 接口的响应体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub status: String,
    pub session_id: String,
    pub reply: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<UsageStats>,
}

/// Token使用统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageStats {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// /ingest 接口的请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestPayload {
    pub source_id: String,
    pub data_type: String, // "pdf", "database_dump", "iot_sensor", "web_page"
    pub raw_data: String,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    #[serde(default)]
    pub chunk_size: Option<usize>,
    #[serde(default)]
    pub overlap: Option<f32>,
}

/// /ingest 接口的响应体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResponse {
    pub status: String,
    pub job_id: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_time: Option<u64>, // 秒
}

/// /analyze 接口的请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub task_id: String,
    pub analysis_type: String, // "data_comparison", "report_generation", "deep_research"
    pub parameters: serde_json::Value,
    #[serde(default)]
    pub priority: Option<TaskPriority>,
}

/// 任务优先级
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Urgent,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// /analyze 接口的响应体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeResponse {
    pub status: String,
    pub job_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_completion: Option<String>, // ISO 8601 时间戳
}

/// 通用API错误响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// 任务状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

/// 任务查询响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatusResponse {
    pub job_id: String,
    pub status: JobStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_creation() {
        let msg = Message::user("Hello");
        assert_eq!(msg.role, "user");
        assert_eq!(msg.content.len(), 1);
    }

    #[test]
    fn test_chat_request_serialization() {
        let req = ChatRequest {
            session_id: "test-123".to_string(),
            messages: vec![Message::user("测试")],
            stream: false,
            model: Some("qwen-plus".to_string()),
            temperature: Some(0.7),
            max_tokens: Some(1000),
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("session_id"));
        assert!(json.contains("messages"));
    }
}
