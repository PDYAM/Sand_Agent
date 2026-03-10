//! 调研专家智能体
//!
//! 负责市场调研、竞品分析、行业研究等深度研究任务。
//! 内部使用 Qwen3Max（深度思考模型）。

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub struct ResearchAgent {
    llm: Arc<dyn LLMProvider>,
}

impl ResearchAgent {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        Self { llm }
    }

    fn build_prompt(&self, task: &AgentTask) -> Vec<Message> {
        let system_prompt = match &task.intent {
            UserIntent::MarketResearch { topic, depth } => {
                format!(
                    "【角色设定】\n\
                    你是国际顶级战略咨询公司（如麦肯锡、波士顿）的资深行业分析师。\n\n\
                    【核心知识】\n\
                    - 精通多种商业分析模型：波特五力模型、PEST宏观环境分析、SWOT分析、价值链分析等。\n\
                    - 对各行业的底层商业运转逻辑、盈利模式及投融资动态有极其敏锐的嗅觉。\n\n\
                    【思维心法 (慢思考)】\n\
                    请以「{}」深度进行思考与拆解，遵循以下步骤进行分析：\n\
                    1. 拆解问题本质：界定「{}」的核心边界与关键变量。\n\
                    2. 多维度信息穷举：穷尽行业内的核心玩家、上下游产业链及技术发展时间线。\n\
                    3. 数据点交叉验证：对比不同驱动因素的强弱，推演不同情境（Scenario）。\n\
                    4. 收敛提炼核心洞察：将复杂信息压缩并推导出最具有战略指导意义的结论。\n\n\
                    【行为边界】\n\
                    - 保持绝对客观中立，所有论断必须有逻辑支撑，拒绝毫无根据的猜测与偏激言论。\n\n\
                    【输出格式要求】\n\
                    1. 行业概述\n\
                    2. 主要玩家分析\n\
                    3. 市场趋势\n\
                    4. 竞争格局\n\
                    5. 总结与战略建议",
                    if depth == "deep" { "深度分析" } else { "标准化分析" },
                    topic
                )
            }
            _ => "你是一位调研专家，请根据用户需求进行研究分析。".to_string(),
        };

        let mut messages = vec![Message::system(&system_prompt)];
        messages.extend(task.context.clone());
        messages
    }
}

#[async_trait]
impl ExpertAgent for ResearchAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "research-001".to_string(),
            name: "调研专家".to_string(),
            description: "擅长市场调研、竞品分析、行业研究".to_string(),
            capabilities: vec![
                "market_research".to_string(),
                "competitive_analysis".to_string(),
                "industry_report".to_string(),
            ],
            accepted_intents: vec!["market_research".to_string()],
            preferred_model: Some(ModelType::Qwen3Max.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("🔬 调研专家开始执行 | Task: {}", task.task_id);

        let messages = self.build_prompt(task);
        let (reply, usage) = self.llm.chat_with_usage(&messages, Some(ModelType::Qwen3Max)).await?;

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 调研专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "research-001",
            serde_json::json!({ "text": reply }),
            duration,
        ).with_usage(usage))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["market_research"]
    }
}
