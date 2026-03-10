//! 语义记忆 — 长期知识检索
//!
//! 存储跨会话的深层知识、用户偏好和长期经验。
//! 当前为基于关键词重叠度的简单检索实现，
//! 后续可替换为真实向量嵌入 + Qdrant。

use crate::memory::{KnowledgeEntry, SemanticMemory};
use async_trait::async_trait;
use dashmap::DashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// 内存语义记忆实现
///
/// 使用简单的关键词重叠度评分进行检索。
/// 生产环境应替换为向量嵌入 + ANN 搜索。
pub struct InMemorySemanticMemory {
    /// 所有知识条目
    entries: DashMap<String, KnowledgeEntry>,
    /// 自增 ID 计数器
    next_id: AtomicU64,
}

impl InMemorySemanticMemory {
    pub fn new() -> Self {
        Self {
            entries: DashMap::new(),
            next_id: AtomicU64::new(1),
        }
    }

    /// 计算两个文本之间的关键词重叠度得分
    fn relevance_score(query: &str, text: &str) -> f64 {
        let query_chars: std::collections::HashSet<char> = query.chars()
            .filter(|c| !c.is_whitespace() && !c.is_ascii_punctuation())
            .collect();

        if query_chars.is_empty() {
            return 0.0;
        }

        let text_chars: std::collections::HashSet<char> = text.chars()
            .filter(|c| !c.is_whitespace() && !c.is_ascii_punctuation())
            .collect();

        let overlap = query_chars.intersection(&text_chars).count();
        overlap as f64 / query_chars.len() as f64
    }
}

impl Default for InMemorySemanticMemory {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SemanticMemory for InMemorySemanticMemory {
    async fn store_knowledge(&self, text: &str, metadata: serde_json::Value) -> anyhow::Result<()> {
        let id = format!("k-{}", self.next_id.fetch_add(1, Ordering::Relaxed));
        let entry = KnowledgeEntry {
            id: id.clone(),
            text: text.to_string(),
            metadata,
            stored_at: chrono::Utc::now().to_rfc3339(),
        };
        tracing::debug!("存储知识: {} | {}", id, &text[..text.len().min(50)]);
        self.entries.insert(id, entry);
        Ok(())
    }

    async fn retrieve_relevant(&self, query: &str, top_k: usize) -> anyhow::Result<Vec<KnowledgeEntry>> {
        let mut scored: Vec<(f64, KnowledgeEntry)> = self.entries
            .iter()
            .map(|entry| {
                let score = Self::relevance_score(query, &entry.text);
                (score, entry.value().clone())
            })
            .filter(|(score, _)| *score > 0.0)
            .collect();

        // 按得分降序排列
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let results: Vec<KnowledgeEntry> = scored
            .into_iter()
            .take(top_k)
            .map(|(_, entry)| entry)
            .collect();

        tracing::debug!(
            "语义检索: query='{}' | 匹配 {} 条（top_k={}）",
            &query[..query.len().min(30)],
            results.len(),
            top_k
        );

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_and_retrieve() {
        let mem = InMemorySemanticMemory::new();

        mem.store_knowledge("用户偏好使用 Rust 语言进行后端开发", serde_json::json!({})).await.unwrap();
        mem.store_knowledge("项目采用微服务架构设计模式", serde_json::json!({})).await.unwrap();
        mem.store_knowledge("数据库选择 PostgreSQL 作为主存储", serde_json::json!({})).await.unwrap();

        let results = mem.retrieve_relevant("Rust 后端", 2).await.unwrap();
        assert!(!results.is_empty());
        // Rust 相关的应该排在前面
        assert!(results[0].text.contains("Rust"));
    }

    #[tokio::test]
    async fn test_empty_query() {
        let mem = InMemorySemanticMemory::new();
        mem.store_knowledge("一些知识", serde_json::json!({})).await.unwrap();

        let results = mem.retrieve_relevant("   ", 5).await.unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_no_match() {
        let mem = InMemorySemanticMemory::new();
        mem.store_knowledge("Python 机器学习", serde_json::json!({})).await.unwrap();

        let results = mem.retrieve_relevant("zzzzzzz", 5).await.unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_top_k_limit() {
        let mem = InMemorySemanticMemory::new();

        for i in 0..10 {
            mem.store_knowledge(&format!("关于 Rust 的知识条目 {}", i), serde_json::json!({}))
                .await.unwrap();
        }

        let results = mem.retrieve_relevant("Rust", 3).await.unwrap();
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_relevance_score() {
        let score = InMemorySemanticMemory::relevance_score("Rust 编程", "Rust 语言编程入门");
        assert!(score > 0.5);

        let score_zero = InMemorySemanticMemory::relevance_score("abc", "xyz");
        assert_eq!(score_zero, 0.0);
    }
}
