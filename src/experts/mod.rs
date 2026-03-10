//! 专家智能体模块
//!
//! 定义 ExpertAgent trait 及内置的专家智能体实现。
//! 每个专家职责单一，通过 A2A 协议接收任务并返回结果。

pub mod research;
pub mod coder;
pub mod analyst;
pub mod translator;
pub mod self_healing;
pub mod filesystem;
pub mod search;
pub mod browser;
pub mod executor;
pub mod researcher;

use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use anyhow::Result;
use async_trait::async_trait;

/// 专家智能体 Trait — 所有 Worker Agent 必须实现
#[async_trait]
pub trait ExpertAgent: Send + Sync {
    /// 返回该 Agent 的能力卡片
    fn agent_card(&self) -> AgentCard;

    /// 执行任务并返回结果
    async fn execute(&self, task: &AgentTask) -> Result<AgentResult>;

    /// 该 Agent 支持处理的意图列表
    fn supported_intents(&self) -> Vec<&str>;
}
