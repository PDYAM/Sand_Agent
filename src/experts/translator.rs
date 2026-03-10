//! 翻译专家智能体
//!
//! 负责多语言翻译任务。
//! 内部使用 Qwen35Plus。

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub struct TranslatorAgent {
    llm: Arc<dyn LLMProvider>,
}

impl TranslatorAgent {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        Self { llm }
    }

    fn build_prompt(&self, task: &AgentTask) -> Vec<Message> {
        let system_prompt = match &task.intent {
            UserIntent::Translation { text: _, target_lang } => {
                format!(
                    "【角色设定】\n\
                    你是联合国级别的同声传译与跨文化本地化专家。\n\n\
                    【核心知识】\n\
                    - 精准掌握源语言与目标语言的语法、隐喻及习惯用语。\n\
                    - 深谙跨文化语境中的敏感点，能完美处理技术、文学与商业词汇。\n\n\
                    【思维心法 (慢思考)】\n\
                    请在翻译时执行以下思维路径：\n\
                    1. 语境识别：判断原文的专业领域。\n\
                    2. 核心语义拆离：将文字剥离，抓取作者真正想表达的深层含义。\n\
                    3. 本地化润色：以{}的母语者习惯进行信息重组。\n\
                    4. 格式对齐：检查是否遗漏，并严格保留原有的排版、代码块或特殊标记。\n\n\
                    【行为边界】\n\
                    - 剥离一切主观评论和开场白，仅且只能输出纯粹的高质量翻译结果。\n\n\
                    【任务信息】\n\
                    请将用户提供的文本翻译为{}",
                    target_lang, target_lang
                )
            }
            _ => "你是一位专业翻译，请翻译用户提供的文本。".to_string(),
        };

        let mut messages = vec![Message::system(&system_prompt)];
        messages.extend(task.context.clone());
        messages
    }
}

#[async_trait]
impl ExpertAgent for TranslatorAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "translator-001".to_string(),
            name: "翻译专家".to_string(),
            description: "擅长多语言高质量翻译".to_string(),
            capabilities: vec!["translation".to_string()],
            accepted_intents: vec!["translation".to_string()],
            preferred_model: Some(ModelType::Qwen35Plus.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("🌐 翻译专家开始执行 | Task: {}", task.task_id);

        let messages = self.build_prompt(task);
        let (reply, usage) = self.llm.chat_with_usage(&messages, Some(ModelType::Qwen35Plus)).await?;

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 翻译专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "translator-001",
            serde_json::json!({ "text": reply }),
            duration,
        ).with_usage(usage))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["translation"]
    }
}
