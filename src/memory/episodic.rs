//! 情景记忆 — 仅追加的事件日志
//!
//! 以时间序列记录事件轨迹（用户输入、Agent 调用、工具调用、错误等）。
//! 严格追加模式（Append-only），不可修改已有事件。

use crate::memory::{EpisodicMemory, EventLog};
use async_trait::async_trait;
use dashmap::DashMap;

/// 内存情景记忆实现
///
/// 使用 DashMap<session_id, Vec<EventLog>> 存储，
/// 所有操作仅追加，不支持修改或删除。
pub struct InMemoryEpisodicMemory {
    /// session_id → 事件日志列表（时间顺序）
    logs: DashMap<String, Vec<EventLog>>,
}

impl InMemoryEpisodicMemory {
    pub fn new() -> Self {
        Self {
            logs: DashMap::new(),
        }
    }
}

impl Default for InMemoryEpisodicMemory {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl EpisodicMemory for InMemoryEpisodicMemory {
    async fn append_event(&self, event: EventLog) -> anyhow::Result<()> {
        let session_id = event.session_id.clone();
        self.logs
            .entry(session_id)
            .or_insert_with(Vec::new)
            .push(event);
        Ok(())
    }

    async fn get_trajectory(&self, session_id: &str, limit: usize) -> anyhow::Result<Vec<EventLog>> {
        Ok(self.logs
            .get(session_id)
            .map(|events| {
                let events = events.value();
                if events.len() <= limit {
                    events.clone()
                } else {
                    events[events.len() - limit..].to_vec()
                }
            })
            .unwrap_or_default())
    }

    async fn get_full_trajectory(&self, session_id: &str) -> anyhow::Result<Vec<EventLog>> {
        Ok(self.logs
            .get(session_id)
            .map(|events| events.clone())
            .unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_append_and_get() {
        let mem = InMemoryEpisodicMemory::new();

        mem.append_event(EventLog::user_input("s1", "你好")).await.unwrap();
        mem.append_event(EventLog::user_input("s1", "帮我写代码")).await.unwrap();

        let events = mem.get_full_trajectory("s1").await.unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event_type, "user_input");
    }

    #[tokio::test]
    async fn test_get_trajectory_with_limit() {
        let mem = InMemoryEpisodicMemory::new();

        for i in 0..10 {
            mem.append_event(EventLog::user_input("s1", &format!("msg-{}", i)))
                .await.unwrap();
        }

        let recent = mem.get_trajectory("s1", 3).await.unwrap();
        assert_eq!(recent.len(), 3);
        // 应该是最后3条
        assert!(recent[0].payload.to_string().contains("msg-7"));
    }

    #[tokio::test]
    async fn test_empty_session() {
        let mem = InMemoryEpisodicMemory::new();
        let events = mem.get_full_trajectory("empty").await.unwrap();
        assert!(events.is_empty());
    }

    #[tokio::test]
    async fn test_multiple_sessions() {
        let mem = InMemoryEpisodicMemory::new();

        mem.append_event(EventLog::user_input("s1", "hello")).await.unwrap();
        mem.append_event(EventLog::user_input("s2", "world")).await.unwrap();

        let s1 = mem.get_full_trajectory("s1").await.unwrap();
        let s2 = mem.get_full_trajectory("s2").await.unwrap();
        assert_eq!(s1.len(), 1);
        assert_eq!(s2.len(), 1);
    }

    #[tokio::test]
    async fn test_event_with_agent() {
        let mem = InMemoryEpisodicMemory::new();
        let event = EventLog::new("s1", "agent_call", serde_json::json!({"action": "research"}))
            .with_agent("research-001");

        mem.append_event(event).await.unwrap();
        let events = mem.get_full_trajectory("s1").await.unwrap();
        assert_eq!(events[0].agent_id, Some("research-001".to_string()));
    }
}
