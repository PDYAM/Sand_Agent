//! Agent 注册中心
//!
//! 管理所有已注册的专家智能体，提供按 ID 或意图查找的能力。

use crate::experts::ExpertAgent;
use crate::types::a2a::AgentCard;
use std::collections::HashMap;
use std::sync::Arc;

/// Agent 注册中心
pub struct AgentRegistry {
    agents: HashMap<String, Arc<dyn ExpertAgent>>,
}

impl AgentRegistry {
    pub fn new() -> Self {
        Self {
            agents: HashMap::new(),
        }
    }

    /// 注册一个专家智能体
    pub fn register(&mut self, agent: Arc<dyn ExpertAgent>) {
        let card = agent.agent_card();
        tracing::info!("📋 注册智能体: {} ({})", card.name, card.agent_id);
        self.agents.insert(card.agent_id, agent);
    }

    /// 通过 ID 获取智能体
    pub fn get(&self, agent_id: &str) -> Option<&Arc<dyn ExpertAgent>> {
        self.agents.get(agent_id)
    }

    /// 根据意图标签查找能处理该意图的智能体
    pub fn find_by_intent(&self, intent_label: &str) -> Option<&Arc<dyn ExpertAgent>> {
        for (id, agent) in &self.agents {
            let supported = agent.supported_intents();
            tracing::info!("🔍 AgentRegistry: 检查智能体 {} | 支持意图: {:?} | 目标意图: {}", id, supported, intent_label);
            if supported.contains(&intent_label) {
                return Some(agent);
            }
        }
        None
    }

    /// 列出所有已注册的智能体卡片
    pub fn list_cards(&self) -> Vec<AgentCard> {
        self.agents.values().map(|a| a.agent_card()).collect()
    }

    /// 已注册智能体数量
    pub fn count(&self) -> usize {
        self.agents.len()
    }
}

impl Default for AgentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
    use anyhow::Result;
    use async_trait::async_trait;

    /// 测试用的 Mock Agent
    struct MockAgent {
        id: String,
        intents: Vec<String>,
    }

    #[async_trait]
    impl ExpertAgent for MockAgent {
        fn agent_card(&self) -> AgentCard {
            AgentCard {
                agent_id: self.id.clone(),
                name: format!("Mock-{}", self.id),
                description: "Test agent".to_string(),
                capabilities: vec![],
                accepted_intents: self.intents.clone(),
                preferred_model: None,
            }
        }

        async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
            Ok(AgentResult::success(&task.task_id, &self.id, serde_json::json!({"ok": true}), 0))
        }

        fn supported_intents(&self) -> Vec<&str> {
            self.intents.iter().map(|s| s.as_str()).collect()
        }
    }

    #[test]
    fn test_registry_register_and_get() {
        let mut reg = AgentRegistry::new();
        reg.register(Arc::new(MockAgent {
            id: "test-001".to_string(),
            intents: vec!["code_generation".to_string()],
        }));

        assert_eq!(reg.count(), 1);
        assert!(reg.get("test-001").is_some());
        assert!(reg.get("nonexistent").is_none());
    }

    #[test]
    fn test_registry_find_by_intent() {
        let mut reg = AgentRegistry::new();
        reg.register(Arc::new(MockAgent {
            id: "coder".to_string(),
            intents: vec!["code_generation".to_string()],
        }));
        reg.register(Arc::new(MockAgent {
            id: "researcher".to_string(),
            intents: vec!["market_research".to_string()],
        }));

        let found = reg.find_by_intent("code_generation");
        assert!(found.is_some());
        assert_eq!(found.unwrap().agent_card().agent_id, "coder");

        assert!(reg.find_by_intent("nonexistent_intent").is_none());
    }

    #[test]
    fn test_registry_list_cards() {
        let mut reg = AgentRegistry::new();
        reg.register(Arc::new(MockAgent {
            id: "a".to_string(),
            intents: vec![],
        }));
        reg.register(Arc::new(MockAgent {
            id: "b".to_string(),
            intents: vec![],
        }));

        let cards = reg.list_cards();
        assert_eq!(cards.len(), 2);
    }
}
