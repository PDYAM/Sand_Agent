//! 联网搜索专家智能体
//!
//! 负责获取实时信息，支持两种模式：
//! 1. Firecrawl Search（搜索+抓取一体化，返回完整内容）
//! 2. 百度千帆 DeepSeek-V3 web_search（AI总结）

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::services::firecrawl::FirecrawlClient;
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;

pub struct SearchAgent {
    llm: Arc<dyn LLMProvider>,
    client: reqwest::Client,
    firecrawl: Option<Arc<FirecrawlClient>>,
}

impl SearchAgent {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        // 尝试从环境变量初始化 Firecrawl
        let firecrawl = std::env::var("FIRECRAWL_API_KEY")
            .ok()
            .filter(|key| !key.is_empty() && std::env::var("SEARCH_AGENT_USE_FIRECRAWL").unwrap_or_else(|_| "false".to_string()) == "true")
            .map(|api_key| {
                let base_url = std::env::var("FIRECRAWL_BASE_URL").ok();
                Arc::new(FirecrawlClient::new(api_key, base_url))
            });

        if firecrawl.is_some() {
            tracing::info!("🔥 SearchAgent: Firecrawl 搜索已启用");
        } else {
            tracing::info!("🔍 SearchAgent: 使用百度千帆 DeepSeek 模式");
        }

        Self {
            llm,
            client: reqwest::Client::new(),
            firecrawl,
        }
    }

    /// 使用 Firecrawl 搜索（返回完整内容）
    async fn search_with_firecrawl(&self, query: &str) -> Result<String> {
        let firecrawl = self.firecrawl.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Firecrawl not configured"))?;

        tracing::info!("🔥 使用 Firecrawl 搜索: {}", query);

        let results = firecrawl.search_with_content(query, 5).await?;

        if results.is_empty() {
            return Ok("没有找到相关搜索结果。".to_string());
        }

        let mut output = format!("🔍 搜索结果：共找到 {} 个相关页面\n\n", results.len());

        for (idx, result) in results.iter().enumerate() {
            output.push_str(&format!("## {}. {}\n", idx + 1, result.title));
            output.push_str(&format!("🔗 {}\n", result.url));

            if let Some(desc) = &result.description {
                output.push_str(&format!("📄 {}\n", desc));
            }

            if let Some(markdown) = &result.markdown {
                // 截取前 2000 字符避免过长
                let preview = if markdown.chars().count() > 2000 {
                    format!("{}\n\n[... 完整内容已截断 ...]\n",
                        markdown.chars().take(2000).collect::<String>())
                } else {
                    markdown.clone()
                };
                output.push_str(&format!("\n### 内容：\n{}\n", preview));
            }

            output.push_str("\n---\n\n");
        }

        Ok(output)
    }
}

#[async_trait]
impl ExpertAgent for SearchAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "search-001".to_string(),
            name: "搜索专家".to_string(),
            description: "通过百度DeepSeek获取实时联网信息并汇总".to_string(),
            capabilities: vec!["web_search".to_string()],
            accepted_intents: vec!["web_search".to_string()],
            preferred_model: Some(ModelType::DeepSeekV3Qianfan.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("🔍 搜索专家开始执行 | Task: {}", task.task_id);

        if let UserIntent::WebSearch { query } = &task.intent {
            // 策略：如果配置了 Firecrawl 且启用，优先使用
            if self.firecrawl.is_some() {
                match self.search_with_firecrawl(query).await {
                    Ok(text) => {
                        let duration = start.elapsed().as_millis() as u64;
                        tracing::info!("✅ Firecrawl 搜索完成 | Task: {} | {}ms", task.task_id, duration);
                        return Ok(AgentResult::success(
                            &task.task_id,
                            "search-001",
                            serde_json::json!({ "text": text }),
                            duration,
                        ));
                    }
                    Err(e) => {
                        tracing::warn!("⚠️ Firecrawl 搜索失败，降级到百度千帆: {}", e);
                        // 继续执行百度千帆方案
                    }
                }
            }

            // 降级方案：使用百度千帆 DeepSeek
            let api_key = std::env::var("BAIDU_API_KEY")
                .context("BAIDU_API_KEY environment variable not set")?;

            let url = "https://qianfan.baidubce.com/v2/chat/completions";
            let body = serde_json::json!({
                "model": "deepseek-v3",
                "messages": [
                    {
                        "role": "user",
                        "content": format!("请帮我搜索关于以下主题的最新实时信息，并给出详细解答：{}", query)
                    }
                ],
                "web_search": {
                    "enable": true
                }
            });

            tracing::debug!("Baidu DeepSeek Search Request: {}", body);

            let response = self.client.post(url)
                .header("Authorization", format!("Bearer {}", api_key))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await?;

            let status = response.status();
            if !status.is_success() {
                let err_text = response.text().await?;
                anyhow::bail!("Baidu DeepSeek Search API failed with status {}: {}", status, err_text);
            }

            let resp_json: Value = response.json().await?;
            tracing::debug!("Baidu DeepSeek Search Raw Response: {}", resp_json);

            let reply = resp_json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or_default()
                .to_string();

            let usage_val = &resp_json["usage"];
            let prompt_tokens = usage_val["prompt_tokens"].as_u64().unwrap_or(0) as u32;
            let completion_tokens = usage_val["completion_tokens"].as_u64().unwrap_or(0) as u32;
            let total_tokens = usage_val["total_tokens"].as_u64().unwrap_or(0) as u32;

            let usage = crate::types::UsageStats {
                prompt_tokens,
                completion_tokens,
                total_tokens,
            };

            let duration = start.elapsed().as_millis() as u64;
            tracing::info!("✅ 搜索专家完成总结 | Task: {} | {}ms", task.task_id, duration);

            let preview = if reply.chars().count() > 200 {
                reply.chars().take(200).collect::<String>() + "..."
            } else {
                reply.clone()
            };

            Ok(AgentResult::success(
                &task.task_id,
                "search-001",
                serde_json::json!({
                    "text": reply,
                    "raw_results_preview": preview
                }),
                duration,
            ).with_usage(usage))
        } else {
            Ok(AgentResult::failure(
                &task.task_id,
                "search-001",
                "Invalid intent routed to SearchAgent",
                start.elapsed().as_millis() as u64,
            ))
        }
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["web_search"]
    }
}
