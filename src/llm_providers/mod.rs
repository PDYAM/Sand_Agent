//! 阿里云 LLM 提供商集成模块
//!
//! 支持多模型路由、流式响应和智能降级

use crate::types::{Message, Modality, UsageStats};
use anyhow::{Context, Result};
use async_trait::async_trait;
use futures::stream::{Stream, StreamExt};
use std::pin::Pin;
use std::sync::Arc;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 阿里云支持的模型列表
#[derive(Debug, Clone, PartialEq)]
pub enum ModelType {
    Qwen35Plus,
    Qwen3Max,
    Qwen3CoderNext,
    Qwen3CoderPlus,
    Glm5,
    Glm47,
    KimiK25,
    MiniMaxM25,
    Gemini3FlashPreview,
    DeepSeekV32,
    Gpt54,
    DeepSeekV3Qianfan,
}

impl ModelType {
    pub fn as_str(&self) -> &str {
        match self {
            // 使用 aliyun.txt 中的完整模型名称
            Self::Qwen35Plus => "qwen3.5-plus",
            Self::Qwen3Max => "qwen3-max-2026-01-23",
            Self::Qwen3CoderNext => "qwen3-coder-next",
            Self::Qwen3CoderPlus => "qwen3-coder-plus",
            Self::Glm5 => "glm-5",
            Self::Glm47 => "glm-4.7",
            Self::KimiK25 => "kimi-k2.5",
            Self::MiniMaxM25 => "MiniMax-M2.5",
            Self::Gemini3FlashPreview => "gemini-3-flash-preview",
            Self::DeepSeekV32 => "deepseek-v3.2",
            Self::Gpt54 => "gpt-5.4",
            Self::DeepSeekV3Qianfan => "deepseek-v3", // 百度千帆标准名称
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "qwen-plus" | "qwen3.5-plus" => Some(Self::Qwen35Plus),
            "qwen-max" => Some(Self::Qwen3Max),
            "qwen-coder-next" => Some(Self::Qwen3CoderNext),
            "qwen-coder-plus" => Some(Self::Qwen3CoderPlus),
            "glm-5" => Some(Self::Glm5),
            "glm-4.7" => Some(Self::Glm47),
            "kimi-k2.5" => Some(Self::KimiK25),
            "minimax-m2.5" => Some(Self::MiniMaxM25),
            "gemini-3-flash-preview" => Some(Self::Gemini3FlashPreview),
            "deepseek-v3.2" => Some(Self::DeepSeekV32),
            "gpt-5.4" => Some(Self::Gpt54),
            "deepseek-v3" => Some(Self::DeepSeekV3Qianfan),
            _ => None,
        }
    }

    /// 根据任务类型智能选择模型
    pub fn for_task_type(task: TaskType) -> Self {
        match task {
            TaskType::Chat => Self::Qwen35Plus,
            TaskType::CodeGeneration => Self::Qwen3CoderNext,
            TaskType::DeepThinking => Self::Qwen3Max,
            TaskType::FastResponse => Self::Qwen35Plus,
        }
    }
}

#[derive(Debug, Clone)]
pub enum TaskType {
    Chat,
    CodeGeneration,
    DeepThinking,
    FastResponse,
}

/// LLM提供商配置
#[derive(Debug, Clone)]
pub struct LLMConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: ModelType,
    pub timeout: Duration,
    pub max_retries: u32,
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://wellapi.ai/v1".to_string(),
            default_model: ModelType::Qwen35Plus,
            timeout: Duration::from_secs(300),
            max_retries: 3,
        }
    }
}

/// OpenAI兼容的聊天请求格式
#[derive(Debug, Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Debug, Serialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

impl From<&Message> for OpenAIMessage {
    fn from(msg: &Message) -> Self {
        let content = msg.content
            .iter()
            .filter_map(|m| match m {
                Modality::Text(t) => Some(t.clone()),
                Modality::ImageUrl(url) => Some(format!("[IMAGE: {}]", url)),
                Modality::AudioUrl(url) => Some(format!("[AUDIO: {}]", url)),
                Modality::FileUrl { url, mime_type } => Some(format!("[FILE: {} - {}]", mime_type, url)),
            })
            .collect::<Vec<_>>()
            .join(" ");

        Self {
            role: msg.role.clone(),
            content,
        }
    }
}

/// OpenAI兼容的响应格式
#[derive(Debug, Deserialize)]
struct OpenAIChatResponse {
    choices: Vec<Choice>,
    usage: Option<OpenAIUsage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: OpenAIResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponseMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

/// 流式响应的SSE数据块
#[derive(Debug, Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    #[serde(default)]
    content: String,
}

/// LLM提供商trait
#[async_trait]
pub trait LLMProvider: Send + Sync {
    async fn chat(&self, messages: &[Message], model: Option<ModelType>) -> Result<String>;
    fn chat_stream(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Pin<Box<dyn Stream<Item = Result<String>> + Send + '_>>;

    async fn chat_with_usage(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Result<(String, UsageStats)>;
}

/// 阿里云DashScope实现
pub struct DashScopeProvider {
    client: Client,
    config: LLMConfig,
}

impl DashScopeProvider {
    pub fn new(config: LLMConfig) -> Self {
        let client = Client::builder()
            .timeout(config.timeout)
            .build()
            .expect("Failed to create HTTP client");

        Self { client, config }
    }

    fn build_request(&self, messages: &[Message], model: &ModelType) -> OpenAIChatRequest {
        OpenAIChatRequest {
            model: model.as_str().to_string(),
            messages: messages.iter().map(|m| m.into()).collect(),
            stream: false,
            temperature: Some(0.7),
            max_tokens: Some(2000),
        }
    }
}

#[async_trait]
impl LLMProvider for DashScopeProvider {
    async fn chat(&self, messages: &[Message], model: Option<ModelType>) -> Result<String> {
        let model = model.unwrap_or(self.config.default_model.clone());
        let req = self.build_request(messages, &model);

        let response = self
            .client
            .post(format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&req)
            .send()
            .await
            .context("Failed to send request to DashScope")?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            tracing::error!("LLM API Error ({}): {}", model.as_str(), error_text);
            anyhow::bail!("API request failed: {}", error_text);
        }

        let openai_resp: OpenAIChatResponse = response.json().await?;
        let content = openai_resp
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();
            
        tracing::debug!("LLM Response ({}): {}", model.as_str(), content);

        Ok(content)
    }

    fn chat_stream(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Pin<Box<dyn Stream<Item = Result<String>> + Send + '_>> {
        let model = model.unwrap_or(self.config.default_model.clone());
        let mut req = self.build_request(messages, &model);
        req.stream = true;

        let url = format!("{}/chat/completions", self.config.base_url);
        let api_key = self.config.api_key.clone();
        let client = self.client.clone();

        Box::pin(async_stream::stream! {
            let response = client
                .post(&url)
                .header("Authorization", format!("Bearer {}", api_key))
                .header("Content-Type", "application/json")
                .json(&req)
                .send()
                .await;

            match response {
                Ok(resp) if resp.status().is_success() => {
                    let mut stream = resp.bytes_stream();

                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(bytes) => {
                                let text = String::from_utf8_lossy(&bytes);
                                // 解析SSE格式数据
                                for line in text.lines() {
                                    if line.starts_with("data: ") {
                                        let data = &line[6..];
                                        if data == "[DONE]" {
                                            return;
                                        }
                                        if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                                            if let Some(choice) = chunk.choices.first() {
                                                yield Ok(choice.delta.content.clone());
                                            }
                                        }
                                    }
                                }
                            }
                            Err(e) => yield Err(anyhow::anyhow!("Stream error: {}", e)),
                        }
                    }
                }
                Ok(resp) => {
                    let error = resp.text().await.unwrap_or_default();
                    yield Err(anyhow::anyhow!("API error: {}", error));
                }
                Err(e) => yield Err(anyhow::anyhow!("Request failed: {}", e)),
            }
        })
    }

    async fn chat_with_usage(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Result<(String, UsageStats)> {
        let model = model.unwrap_or(self.config.default_model.clone());
        let req = self.build_request(messages, &model);

        let response = self
            .client
            .post(format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&req)
            .send()
            .await
            .context("Failed to send request to DashScope")?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            tracing::error!("LLM API Error (chat_with_usage, {}): {}", model.as_str(), error_text);
            anyhow::bail!("API request failed: {}", error_text);
        }

        let openai_resp: OpenAIChatResponse = response.json().await?;
        let content = openai_resp
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        let usage = openai_resp.usage.map(|u| UsageStats {
            prompt_tokens: u.prompt_tokens,
            completion_tokens: u.completion_tokens,
            total_tokens: u.total_tokens,
        }).unwrap_or_default(); // 使用 Default 防崩

        tracing::debug!("LLM Output ({}): {}", model.as_str(), content);
        Ok((content, usage))
    }
}

/// 高可用容灾/降级 Provider
/// 当主模型调用失败（例如网络超时、限流）时，无缝切换到备用模型
pub struct FallbackProvider {
    primary: Arc<dyn LLMProvider>,
    fallback: Arc<dyn LLMProvider>,
    fallback_model: Option<ModelType>, // 如果发生 fallback，使用 fallback_model 如果提供了的话
}

impl FallbackProvider {
    pub fn new(primary: Arc<dyn LLMProvider>, fallback: Arc<dyn LLMProvider>, fallback_model: Option<ModelType>) -> Self {
        Self { primary, fallback, fallback_model }
    }
}

#[async_trait]
impl LLMProvider for FallbackProvider {
    async fn chat(&self, messages: &[Message], model: Option<ModelType>) -> Result<String> {
        match self.primary.chat(messages, model.clone()).await {
            Ok(resp) => Ok(resp),
            Err(e) => {
                tracing::warn!("⚠️ 主模型 (chat) 调用失败: {}, 正在触发降级机制 (Fallback)...", e);
                // 优先使用明确指定的 fallback_model，如果没有则继续传原来的
                let f_model = self.fallback_model.clone().or(model);
                self.fallback.chat(messages, f_model).await
            }
        }
    }

    fn chat_stream(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Pin<Box<dyn Stream<Item = Result<String>> + Send + '_>> {
        // 由于 stream 的返回是立即的（并未马上拉取数据），为了做到无缝降级，
        // 简单实现方案：拦截最初始的那层 error，或者返回一个包装 stream（生产环境做法）。
        // 当前简单原型中，由于 stream 通常在 connect 阶段报错最明显，
        // 我们在架构中重点覆盖 chat 的 fallback。对于 stream，仍可增加类似的初始建连 fallback。
        // 这里尝试直接生成
        // （由于缺乏直接从 stream 内部做完全错误恢复的简单抽象，此处以直接转发为演示基础）
        self.primary.chat_stream(messages, model)
    }

    async fn chat_with_usage(
        &self,
        messages: &[Message],
        model: Option<ModelType>,
    ) -> Result<(String, UsageStats)> {
        match self.primary.chat_with_usage(messages, model.clone()).await {
            Ok(resp) => Ok(resp),
            Err(e) => {
                tracing::warn!("⚠️ 主模型 (chat_with_usage) 调用失败: {}, 正在降级...", e);
                let f_model = self.fallback_model.clone().or(model);
                self.fallback.chat_with_usage(messages, f_model).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_parsing() {
        assert_eq!(ModelType::from_str("qwen-plus"), Some(ModelType::Qwen35Plus));
        assert_eq!(ModelType::from_str("unknown"), None);
    }

    #[test]
    fn test_model_for_task() {
        assert_eq!(ModelType::for_task_type(TaskType::CodeGeneration), ModelType::Qwen3CoderNext);
    }
}
