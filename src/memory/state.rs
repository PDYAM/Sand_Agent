//! 状态记忆 — 基于 DashMap 的高并发内存实现
//!
//! 存储当前会话的临时变量和上下文缓存。
//! 特点：高频读写、低延迟、可变（Mutable）。

use crate::memory::StateMemory;
use async_trait::async_trait;
use dashmap::DashMap;
use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;

/// 内存状态记忆实现（支持本地文件持久化）
///
/// 每个 session_id 对应一个 HashMap<key, value>，
/// 使用 DashMap 支持高并发无锁读写，并可选择同步到 JSON 文件中。
pub struct InMemoryStateMemory {
    /// session_id → { key → value }
    store: DashMap<String, HashMap<String, String>>,
    /// 持久化文件路径
    file_path: Option<PathBuf>,
}

impl InMemoryStateMemory {
    pub fn new() -> Self {
        Self {
            store: DashMap::new(),
            file_path: None,
        }
    }

    /// 从文件加载状态并启用文件持久化
    pub fn file_backed(path: impl Into<PathBuf>) -> Self {
        let file_path = path.into();
        let store = DashMap::new();

        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if let Ok(data) = serde_json::from_str::<HashMap<String, HashMap<String, String>>>(&content) {
                    for (k, v) in data {
                        store.insert(k, v);
                    }
                    tracing::info!("已从本地文件恢复 {} 个会话的记忆上下文", store.len());
                }
            }
        }
        
        Self {
            store,
            file_path: Some(file_path),
        }
    }

    /// 异步持久化到文件
    async fn save_to_disk(&self) {
        if let Some(path) = &self.file_path {
            let data: HashMap<String, HashMap<String, String>> = self.store
                .iter()
                .map(|kv| (kv.key().clone(), kv.value().clone()))
                .collect();
            
            // 异步非阻塞写入
            let path_clone = path.clone();
            tokio::spawn(async move {
                if let Ok(json) = serde_json::to_string_pretty(&data) {
                    let _ = tokio::fs::write(path_clone, json).await;
                }
            });
        }
    }
}

impl Default for InMemoryStateMemory {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StateMemory for InMemoryStateMemory {
    async fn set_variable(&self, session_id: &str, key: &str, value: &str) -> anyhow::Result<()> {
        self.store
            .entry(session_id.to_string())
            .or_insert_with(HashMap::new)
            .insert(key.to_string(), value.to_string());
        
        // 触发异步持久化
        self.save_to_disk().await;
        
        Ok(())
    }

    async fn get_variable(&self, session_id: &str, key: &str) -> anyhow::Result<Option<String>> {
        Ok(self.store
            .get(session_id)
            .and_then(|vars| vars.get(key).cloned()))
    }

    async fn get_context(&self, session_id: &str) -> anyhow::Result<String> {
        let context = self.store
            .get(session_id)
            .map(|vars| {
                vars.iter()
                    .map(|(k, v)| format!("{}: {}", k, v))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        Ok(context)
    }

    async fn clear_state(&self, session_id: &str) -> anyhow::Result<()> {
        self.store.remove(session_id);
        tracing::debug!("已清空状态记忆 | Session: {}", session_id);
        
        // 触发异步持久化
        self.save_to_disk().await;

        Ok(())
    }

    async fn estimate_tokens(&self, session_id: &str) -> anyhow::Result<usize> {
        let char_count = self.store
            .get(session_id)
            .map(|vars| {
                vars.iter()
                    .map(|(k, v)| k.len() + v.len() + 2) // key: value\n
                    .sum::<usize>()
            })
            .unwrap_or(0);

        // 粗略估算：中文约 1 字 ≈ 1.5 token，英文约 4 字符 ≈ 1 token
        // 简化处理：字符数 / 2
        Ok(char_count / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_set_and_get_variable() {
        let mem = InMemoryStateMemory::new();
        mem.set_variable("s1", "name", "Alice").await.unwrap();
        let val = mem.get_variable("s1", "name").await.unwrap();
        assert_eq!(val, Some("Alice".to_string()));
    }

    #[tokio::test]
    async fn test_get_nonexistent_variable() {
        let mem = InMemoryStateMemory::new();
        let val = mem.get_variable("s1", "missing").await.unwrap();
        assert_eq!(val, None);
    }

    #[tokio::test]
    async fn test_get_context() {
        let mem = InMemoryStateMemory::new();
        mem.set_variable("s1", "lang", "Rust").await.unwrap();
        mem.set_variable("s1", "topic", "AI").await.unwrap();
        let ctx = mem.get_context("s1").await.unwrap();
        assert!(ctx.contains("lang: Rust"));
        assert!(ctx.contains("topic: AI"));
    }

    #[tokio::test]
    async fn test_clear_state() {
        let mem = InMemoryStateMemory::new();
        mem.set_variable("s1", "key", "val").await.unwrap();
        mem.clear_state("s1").await.unwrap();
        let val = mem.get_variable("s1", "key").await.unwrap();
        assert_eq!(val, None);
    }

    #[tokio::test]
    async fn test_estimate_tokens() {
        let mem = InMemoryStateMemory::new();
        mem.set_variable("s1", "data", "a]").await.unwrap();
        let tokens = mem.estimate_tokens("s1").await.unwrap();
        assert!(tokens > 0);
    }

    #[tokio::test]
    async fn test_empty_session_tokens() {
        let mem = InMemoryStateMemory::new();
        let tokens = mem.estimate_tokens("empty").await.unwrap();
        assert_eq!(tokens, 0);
    }
}
