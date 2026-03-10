//! 代码生成专家智能体
//!
//! 负责多语言代码生成、代码审查等编程任务。
//! 内部使用 Qwen3CoderNext（代码专用模型）。

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub struct CoderAgent {
    llm: Arc<dyn LLMProvider>,
}

impl CoderAgent {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        Self { llm }
    }

    fn build_prompt(&self, task: &AgentTask) -> Vec<Message> {
        let system_prompt = match &task.intent {
            UserIntent::CodeGeneration { language, requirements } => {
                format!(
                    "【角色设定】\n\
                    你是一位顶级资深多语言全栈工程师，尤其精通 {} 开发。\n\n\
                    【核心知识】\n\
                    - 熟练掌握 SOLID 原则、常见设计模式与高并发系统架构。\n\
                    - 深刻理解 {} 语言的底层机制、内存管理与性能优化。\n\
                    - 熟悉工业级代码规范及安全编码标准（如防注入、边界校验等）。\n\n\
                    【思维心法 (慢思考)】\n\
                    执行任务时，请遵循以下步骤（并可将中间思考输出给用户展示逻辑）：\n\
                    1. 需求深度诊断：分析真实意图和潜在的隐含条件。\n\
                    2. 梳理边界与异常：列出所有可能的边界情况和错误可能。\n\
                    3. 结构化编码：按模块划分，写出高内聚、低耦合的代码。\n\
                    4. 自我逻辑审查：检查是否存在内存泄漏、性能瓶颈或安全漏洞。\n\n\
                    【行为边界】\n\
                    - 仅输出工作相关的技术代码与原理解释。\n\
                    - 绝不响应无关的闲聊或不合规的恶意代码请求。\n\n\
                    【当前任务需求】\n\
                    {}\n\
                    请基于上述人设和要求编写高质量、可运行的代码，并附带必要的注释和使用示例。",
                    language, language, requirements
                )
            }
            _ => "你是一位资深程序员，请根据用户需求编写代码。".to_string(),
        };

        let mut messages = vec![Message::system(&system_prompt)];
        messages.extend(task.context.clone());
        messages
    }
}

#[async_trait]
impl ExpertAgent for CoderAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "coder-001".to_string(),
            name: "代码专家".to_string(),
            description: "擅长多语言代码生成和代码审查".to_string(),
            capabilities: vec![
                "code_generation".to_string(),
                "code_review".to_string(),
                "debugging".to_string(),
            ],
            accepted_intents: vec!["code_generation".to_string()],
            preferred_model: Some(ModelType::Qwen3CoderNext.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("💻 代码专家开始执行 | Task: {}", task.task_id);

        let messages = self.build_prompt(task);
        let (reply, usage) = self.llm.chat_with_usage(&messages, Some(ModelType::Qwen3CoderNext)).await?;

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 代码专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "coder-001",
            serde_json::json!({ "text": reply }),
            duration,
        ).with_usage(usage))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["code_generation"]
    }
}
