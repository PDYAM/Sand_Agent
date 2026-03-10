//! 自我反思进化模块 (Reflexion Engine)
//! 
//! 包含评估者 (Evaluator) 和反思引擎，支持智能体的自我修正循环

use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::Message;
use std::sync::Arc;
use anyhow::{anyhow, Result};

/// 评估结果
#[derive(Debug, Clone)]
pub struct Evaluation {
    pub is_success: bool,
    pub feedback: String,
}

/// 反思引擎
pub struct ReflexionEngine {
    pub llm_provider: Arc<dyn LLMProvider>,
}

impl ReflexionEngine {
    pub fn new(llm_provider: Arc<dyn LLMProvider>) -> Self {
        Self { llm_provider }
    }

    /// 生成结构化的反思反馈（经验教训）
    pub async fn generate_reflection(
        &self,
        task: &str,
        last_attempt: &str,
        error_feedback: &str,
    ) -> Result<String> {
        let prompt = format!(
            "任务目标: {}\n\
             上一次尝试执行的动作: {}\n\
             得到的运行反馈/报错日志: {}\n\n\
             请作为‘高级工程评估专家’反思失败的根本原因，并给出指导下一次重试的具体建议。\n\
             必须使用如下格式输出：\n\
             【失败原因】: (简明扼要的一句话总结错误本质)\n\
             【改进建议】: (明确指出下一步应该怎么做，例如：安装对应的依赖、修改哪行代码的变量名等)",
            task, last_attempt, error_feedback
        );

        let messages = vec![Message {
            role: "user".to_string(),
            content: vec![crate::types::Modality::Text(prompt)],
        }];

        // 使用基础模型进行反思即可
        let (reflection, _) = self.llm_provider.chat_with_usage(&messages, Some(ModelType::Qwen35Plus)).await?;
        Ok(reflection)
    }
}

/// 具备自愈能力的智能体包装器
pub struct AutoHealingAgent {
    pub reflexion_engine: Arc<ReflexionEngine>,
    pub max_retries: usize,
}

impl AutoHealingAgent {
    pub fn new(reflexion_engine: Arc<ReflexionEngine>, max_retries: usize) -> Self {
        Self {
            reflexion_engine,
            max_retries,
        }
    }

    /// 执行任务并带反思重试机制
    pub async fn execute_with_reflexion<F, Fut>(
        &self,
        task: &str,
        mut actor: F,
    ) -> Result<String>
    where
        F: FnMut(String) -> Fut,
        Fut: std::future::Future<Output = Result<String>>,
    {
        let mut current_context = String::new();
        let mut attempt = 0;

        loop {
            attempt += 1;
            tracing::info!("Reflexion Loop: 第 {} 次尝试...", attempt);

            let input = if current_context.is_empty() {
                task.to_string()
            } else {
                format!("{}\n\n[系统反思记录]: {}", task, current_context)
            };

            match actor(input).await {
                Ok(output) => {
                    tracing::info!("任务执行成功！");
                    return Ok(output);
                }
                Err(e) => {
                    if attempt >= self.max_retries {
                        return Err(anyhow!("达到最大重试次数 ({}): {}", self.max_retries, e));
                    }

                    tracing::warn!("任务执行失败，开始反思: {}", e);
                    let lesson = self.reflexion_engine
                        .generate_reflection(task, "（执行失败）", &e.to_string())
                        .await?;

                    current_context = format!("前一次失败教训: {}", lesson);
                    tracing::info!("反思获得教训: {}", lesson);
                }
            }
        }
    }
}
