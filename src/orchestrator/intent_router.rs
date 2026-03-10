//! 意图路由器
//!
//! 调用 LLM 进行结构化意图识别，然后将任务分发给对应的专家智能体。
//! 仅在 /analyze 接口生效，/chat 保持快速通道。

use crate::llm_providers::{LLMProvider, ModelType};
use crate::orchestrator::registry::AgentRegistry;
use crate::types::a2a::{AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::{Context, Result};
use std::sync::Arc;

/// 意图路由器 — 大堂经理角色
pub struct IntentRouter {
    llm: Arc<dyn LLMProvider>,
}

impl IntentRouter {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        Self { llm }
    }

    /// Step 1: 调用 LLM 进行意图识别（结构化输出）
    pub async fn classify_intent(&self, messages: &[Message]) -> Result<UserIntent> {
        // 构造意图分类的对话
        let classify_messages = vec![
            Message::system(UserIntent::classification_prompt()),
            // 提取用户最后一条消息的文本
            Message::user(self.extract_last_user_text(messages)),
        ];

        // 调用 LLM，使用快速模型
        let response = self.llm
            .chat(&classify_messages, Some(ModelType::Qwen35Plus))
            .await
            .context("LLM 意图分类调用失败")?;

        tracing::debug!("意图分类 LLM 原始输出: {}", response);

        // 尝试解析 JSON → UserIntent
        let intent = self.parse_intent_response(&response)?;
        tracing::info!("🎯 识别意图: {}", intent.label());

        Ok(intent)
    }

    /// Step 2: 根据意图查找并执行对应专家
    pub async fn route_and_execute(
        &self,
        intent: UserIntent,
        messages: Vec<Message>,
        registry: &AgentRegistry,
    ) -> Result<AgentResult> {
        let intent_label = intent.label().to_string();

        // 查找能处理该意图的 Agent
        let agent = registry
            .find_by_intent(&intent_label)
            .context(format!("没有找到能处理 '{}' 意图的专家智能体", intent_label))?;

        let agent_card = agent.agent_card();
        tracing::info!(
            "📨 路由任务到: {} ({}) | 意图: {}",
            agent_card.name,
            agent_card.agent_id,
            intent_label
        );

        // 构造 AgentTask
        let task = AgentTask::new("intent-router", &agent_card.agent_id, intent, messages);

        // 执行
        let result = agent.execute(&task).await?;

        Ok(result)
    }

    /// 从消息列表中提取最后一条用户消息的文本
    fn extract_last_user_text(&self, messages: &[Message]) -> String {
        messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .and_then(|m| {
                m.content.iter().find_map(|c| match c {
                    crate::types::Modality::Text(t) => Some(t.clone()),
                    _ => None,
                })
            })
            .unwrap_or_else(|| "未知输入".to_string())
    }

    /// 解析 LLM 的 JSON 输出为 UserIntent
    fn parse_intent_response(&self, response: &str) -> Result<UserIntent> {
        // 尝试从 response 中提取 JSON（LLM 可能在 JSON 前后添加额外文本）
        let json_str = self.extract_json(response);

        serde_json::from_str::<UserIntent>(&json_str)
            .or_else(|_| {
                // 如果解析失败，回退为 GeneralChat
                tracing::warn!("意图解析失败，回退为 GeneralChat | 原始输出: {}", response);
                Ok(UserIntent::GeneralChat)
            })
    }

    /// 从 LLM 输出中提取 JSON 字符串（处理 markdown code block 等情况）
    fn extract_json(&self, text: &str) -> String {
        let trimmed = text.trim();

        // 情况1: 直接就是 JSON
        if trimmed.starts_with('{') {
            return trimmed.to_string();
        }

        // 情况2: 包含在 ```json ... ``` 中
        if let Some(start) = trimmed.find("```json") {
            if let Some(end) = trimmed[start + 7..].find("```") {
                return trimmed[start + 7..start + 7 + end].trim().to_string();
            }
        }

        // 情况3: 包含在 ``` ... ``` 中
        if let Some(start) = trimmed.find("```") {
            if let Some(end) = trimmed[start + 3..].find("```") {
                return trimmed[start + 3..start + 3 + end].trim().to_string();
            }
        }

        // 情况4: 尝试找第一个 { 和最后一个 }
        if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}')) {
            if start < end {
                return trimmed[start..=end].to_string();
            }
        }

        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json_direct() {
        let router = IntentRouter { llm: test_llm() };
        let input = r#"{"intent": "general_chat"}"#;
        assert_eq!(router.extract_json(input), input);
    }

    #[test]
    fn test_extract_json_from_code_block() {
        let router = IntentRouter { llm: test_llm() };
        let input = "```json\n{\"intent\": \"code_generation\", \"params\": {\"language\": \"rust\", \"requirements\": \"排序\"}}\n```";
        let extracted = router.extract_json(input);
        assert!(extracted.contains("code_generation"));
    }

    #[test]
    fn test_extract_json_with_surrounding_text() {
        let router = IntentRouter { llm: test_llm() };
        let input = "根据分析，用户意图为：\n{\"intent\": \"translation\", \"params\": {\"text\": \"hello\", \"target_lang\": \"中文\"}}\n以上是结果。";
        let extracted = router.extract_json(input);
        assert!(extracted.starts_with('{'));
        assert!(extracted.ends_with('}'));
    }

    fn test_llm() -> Arc<dyn LLMProvider> {
        // 使用默认配置创建一个 DashScope provider 仅用于测试 extract_json
        Arc::new(crate::llm_providers::DashScopeProvider::new(
            crate::llm_providers::LLMConfig::default(),
        ))
    }
}
