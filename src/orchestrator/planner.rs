//! 任务规划器
//!
//! 面对复杂任务时，将其拆解为多个子任务并串行执行。
//! 当前为 Phase 2 线性串行版本，Phase 3 将升级为 DAG 并行执行。

use crate::orchestrator::registry::AgentRegistry;
use crate::types::a2a::{AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::Result;

/// 子任务定义
#[derive(Debug, Clone)]
pub struct SubTask {
    pub description: String,
    pub intent: UserIntent,
    pub context_override: Option<Vec<Message>>,
}

/// 任务规划器（线性串行版）
pub struct PlannerAgent;

impl PlannerAgent {
    pub fn new() -> Self {
        Self
    }

    /// 判断任务是否需要拆解（多步骤任务）
    pub fn needs_planning(&self, intent: &UserIntent) -> bool {
        // 当前仅深度研究类任务需要拆解
        matches!(intent, UserIntent::MarketResearch { depth, .. } if depth == "deep")
    }

    /// 将复杂任务拆解为子任务列表（线性顺序）
    pub fn plan(&self, intent: &UserIntent, context: &[Message]) -> Vec<SubTask> {
        match intent {
            UserIntent::MarketResearch { topic, depth } if depth == "deep" => {
                vec![
                    SubTask {
                        description: format!("收集「{}」的行业基础数据和市场规模", topic),
                        intent: UserIntent::MarketResearch {
                            topic: format!("{} 行业概述与市场规模", topic),
                            depth: "standard".to_string(),
                        },
                        context_override: None,
                    },
                    SubTask {
                        description: format!("分析「{}」的竞争格局和主要玩家", topic),
                        intent: UserIntent::MarketResearch {
                            topic: format!("{} 竞争格局分析", topic),
                            depth: "standard".to_string(),
                        },
                        context_override: None,
                    },
                    SubTask {
                        description: format!("综合各阶段数据，生成「{}」的深度研究报告", topic),
                        intent: UserIntent::ReportGeneration {
                            topic: topic.clone(),
                            format: "markdown".to_string(),
                        },
                        context_override: None,
                    },
                ]
            }
            _ => {
                // 不需要拆解，直接返回原任务
                vec![SubTask {
                    description: "直接执行".to_string(),
                    intent: intent.clone(),
                    context_override: Some(context.to_vec()),
                }]
            }
        }
    }

    /// 串行执行子任务列表
    pub async fn execute_plan(
        &self,
        sub_tasks: Vec<SubTask>,
        base_context: Vec<Message>,
        registry: &AgentRegistry,
    ) -> Result<AgentResult> {
        let mut accumulated_context = base_context;
        let mut last_result: Option<AgentResult> = None;
        let total = sub_tasks.len();
        let start = std::time::Instant::now();

        for (i, sub_task) in sub_tasks.into_iter().enumerate() {
            tracing::info!(
                "📋 执行子任务 [{}/{}]: {}",
                i + 1,
                total,
                sub_task.description
            );

            let context = sub_task.context_override.unwrap_or_else(|| accumulated_context.clone());

            // 查找能处理该意图的 Agent
            let intent_label = sub_task.intent.label();
            let agent = match registry.find_by_intent(intent_label) {
                Some(a) => a,
                None => {
                    tracing::warn!("跳过子任务（无对应Agent）: {}", sub_task.description);
                    continue;
                }
            };

            let task = AgentTask::new("planner", &agent.agent_card().agent_id, sub_task.intent, context);
            let result = agent.execute(&task).await?;

            // 将上一步的结果加入上下文（串行传递）
            if let Some(text) = result.text_output() {
                accumulated_context.push(Message::assistant(text));
            }

            last_result = Some(result);
        }

        let duration = start.elapsed().as_millis() as u64;

        // 返回最后一步的结果（如果有多步，最后一步通常是综合报告）
        Ok(last_result.unwrap_or_else(|| {
            AgentResult::failure("plan", "planner", "没有可执行的子任务", duration)
        }))
    }
}

impl Default for PlannerAgent {
    fn default() -> Self {
        Self::new()
    }
}
