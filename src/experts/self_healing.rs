//! 自愈分析专家 (Self-Healing Analyst Agent)
//! 
//! 利用 Reflexion 机制在执行失败时自动反思重试

use crate::orchestrator::reflexion::AutoHealingAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::Message;
use std::sync::Arc;
use anyhow::{Result, anyhow};

pub struct SelfHealingAnalyst {
    pub llm_provider: Arc<dyn LLMProvider>,
    pub healer: AutoHealingAgent,
}

impl SelfHealingAnalyst {
    pub fn new(llm_provider: Arc<dyn LLMProvider>, healer: AutoHealingAgent) -> Self {
        Self {
            llm_provider,
            healer,
        }
    }

    /// 执行分析任务，如果失败会进入 Reflexion 循环
    pub async fn run_analysis(&self, task: &str) -> Result<String> {
        let llm = self.llm_provider.clone();
        
        // 我们定义一个闭包作为 Actor
        self.healer.execute_with_reflexion(task, |input| {
            let llm = llm.clone();
            async move {
                tracing::info!("Actor 正在尝试执行任务...");
                
                // 模拟一个极其困难的任务，第一次可能会失败
                if input.contains("任务目标: 故障模拟") {
                    return Err(anyhow!("模拟故障: LLM 生成了无效的 SQL，缺少 'timestamp' 字段"));
                }

                let messages = vec![Message {
                    role: "user".to_string(),
                    content: vec![crate::types::Modality::Text(input)],
                }];

                let (reply, _) = llm.chat_with_usage(&messages, Some(ModelType::Qwen35Plus)).await?;
                Ok(reply)
            }
        }).await
    }
}
