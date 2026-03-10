//! 浏览器访问专家智能体
//!
//! 负责抓取网页内容，提取正文文本，供其他智能体或用户使用。
//! 支持两种模式：
//! 1. Firecrawl（高质量，支持 JS 渲染和复杂交互）
//! 2. 原生 reqwest（轻量级，静态页面）

use crate::experts::ExpertAgent;
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::services::firecrawl::FirecrawlClient;
use anyhow::{Context, Result};
use async_trait::async_trait;
use regex::Regex;
use std::sync::Arc;

pub struct BrowserAgent {
    client: reqwest::Client,
    firecrawl: Option<Arc<FirecrawlClient>>,
}

impl BrowserAgent {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        // 尝试从环境变量初始化 Firecrawl
        let firecrawl = std::env::var("FIRECRAWL_API_KEY")
            .ok()
            .filter(|key| !key.is_empty() && std::env::var("FIRECRAWL_ENABLED").unwrap_or_else(|_| "true".to_string()) == "true")
            .map(|api_key| {
                let base_url = std::env::var("FIRECRAWL_BASE_URL").ok();
                Arc::new(FirecrawlClient::new(api_key, base_url))
            });

        if firecrawl.is_some() {
            tracing::info!("🔥 BrowserAgent: Firecrawl 已启用");
        } else {
            tracing::info!("🌐 BrowserAgent: 使用原生 reqwest 模式");
        }

        Self { client, firecrawl }
    }

    /// 使用 Firecrawl 抓取网页（高质量模式）
    async fn fetch_with_firecrawl(&self, url: &str) -> Result<String> {
        let firecrawl = self.firecrawl.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Firecrawl not configured"))?;

        tracing::info!("🔥 使用 Firecrawl 抓取: {}", url);

        let markdown = firecrawl.scrape_markdown(url).await
            .context("Firecrawl scrape failed")?;

        // 截断过长的内容
        let max_chars = 40_000; // Firecrawl 输出更干净，可以保留更多
        let (display, truncated) = if markdown.chars().count() > max_chars {
            (markdown.chars().take(max_chars).collect::<String>(), true)
        } else {
            (markdown, false)
        };

        let truncate_note = if truncated {
            "\n\n[... 内容已截断，仅显示前40000字符 ...]"
        } else {
            ""
        };

        Ok(format!(
            "🔥 Firecrawl 高质量抓取成功\n\nURL: {}\n\n--- 页面内容 (Markdown 格式) ---\n\n{}{}",
            url, display, truncate_note
        ))
    }

    /// 从 HTML 中提取纯文本正文
    fn extract_text_from_html(html: &str) -> String {
        // 移除 script 和 style 标签及其内容
        let script_re = Regex::new(r"(?is)<script[^>]*>.*?</script>").unwrap();
        let style_re = Regex::new(r"(?is)<style[^>]*>.*?</style>").unwrap();
        let comment_re = Regex::new(r"(?is)<!--.*?-->").unwrap();

        let cleaned = script_re.replace_all(html, "");
        let cleaned = style_re.replace_all(&cleaned, "");
        let cleaned = comment_re.replace_all(&cleaned, "");

        // 移除所有 HTML 标签
        let tag_re = Regex::new(r"<[^>]+>").unwrap();
        let text = tag_re.replace_all(&cleaned, " ");

        // 解码常见 HTML 实体
        let text = text
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&#39;", "'")
            .replace("&nbsp;", " ");

        // 压缩多余空白
        let whitespace_re = Regex::new(r"\s+").unwrap();
        let text = whitespace_re.replace_all(&text, " ");

        text.trim().to_string()
    }

    /// 提取页面标题
    fn extract_title(html: &str) -> Option<String> {
        let title_re = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap();
        title_re.captures(html).map(|caps| {
            caps.get(1)
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_default()
        })
    }

    /// 抓取网页并返回结构化文本结果
    async fn fetch_page(&self, url: &str) -> Result<String> {
        // 验证 URL 格式
        let url = if !url.starts_with("http://") && !url.starts_with("https://") {
            format!("https://{}", url)
        } else {
            url.to_string()
        };

        tracing::info!("🌐 正在抓取网页: {}", url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context(format!("Failed to fetch URL: {}", url))?;

        let status = response.status();
        if !status.is_success() {
            anyhow::bail!(
                "HTTP request failed with status {}: {}",
                status.as_u16(),
                status.canonical_reason().unwrap_or("Unknown")
            );
        }

        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let body = response
            .text()
            .await
            .context("Failed to read response body")?;

        // 根据内容类型决定处理方式
        if content_type.contains("text/html") || content_type.contains("application/xhtml") {
            let title = Self::extract_title(&body).unwrap_or_else(|| "No title".to_string());
            let text = Self::extract_text_from_html(&body);

            // 截断过长的内容
            let max_chars = 30_000;
            let (text_display, truncated) = if text.chars().count() > max_chars {
                (
                    text.chars().take(max_chars).collect::<String>(),
                    true,
                )
            } else {
                (text, false)
            };

            let truncate_note = if truncated {
                "\n\n[... 内容已截断，仅显示前30000字符 ...]"
            } else {
                ""
            };

            Ok(format!(
                "🌐 网页抓取成功\n\nURL: {}\nTitle: {}\nContent-Type: {}\n\n--- 页面正文 ---\n\n{}{}",
                url, title, content_type, text_display, truncate_note
            ))
        } else if content_type.contains("application/json") {
            let max_chars = 20_000;
            let display = if body.chars().count() > max_chars {
                format!(
                    "{}...\n\n[JSON 内容已截断]",
                    body.chars().take(max_chars).collect::<String>()
                )
            } else {
                body
            };

            Ok(format!(
                "🌐 JSON 数据获取成功\n\nURL: {}\nContent-Type: {}\n\n{}",
                url, content_type, display
            ))
        } else if content_type.contains("text/") {
            let max_chars = 30_000;
            let display = if body.chars().count() > max_chars {
                format!(
                    "{}...\n\n[文本内容已截断]",
                    body.chars().take(max_chars).collect::<String>()
                )
            } else {
                body
            };

            Ok(format!(
                "🌐 文本内容获取成功\n\nURL: {}\nContent-Type: {}\n\n{}",
                url, content_type, display
            ))
        } else {
            Ok(format!(
                "🌐 内容获取成功\n\nURL: {}\nContent-Type: {}\n内容大小: {} bytes\n\n注意：该内容非文本格式（{}），无法直接显示。",
                url,
                content_type,
                body.len(),
                content_type
            ))
        }
    }
}

#[async_trait]
impl ExpertAgent for BrowserAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "browser-001".to_string(),
            name: "浏览器专家".to_string(),
            description: "抓取并解析网页内容，提取页面正文文本。支持HTML、JSON、纯文本等格式。"
                .to_string(),
            capabilities: vec![
                "web_fetch".to_string(),
                "html_parse".to_string(),
                "text_extract".to_string(),
            ],
            accepted_intents: vec!["browse_web".to_string()],
            preferred_model: None,
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("🌐 浏览器专家开始执行 | Task: {}", task.task_id);

        if let UserIntent::BrowseWeb { url } = &task.intent {
            // 策略：优先使用 Firecrawl，失败时降级到 reqwest
            let result = if self.firecrawl.is_some() {
                match self.fetch_with_firecrawl(url).await {
                    Ok(text) => Ok(text),
                    Err(e) => {
                        tracing::warn!("⚠️ Firecrawl 失败，降级到 reqwest: {}", e);
                        self.fetch_page(url).await
                    }
                }
            } else {
                self.fetch_page(url).await
            };

            let duration = start.elapsed().as_millis() as u64;
            match result {
                Ok(text) => {
                    tracing::info!(
                        "✅ 浏览器专家完成 | Task: {} | URL: {} | {}ms",
                        task.task_id,
                        url,
                        duration
                    );
                    Ok(AgentResult::success(
                        &task.task_id,
                        "browser-001",
                        serde_json::json!({ "text": text }),
                        duration,
                    ))
                }
                Err(e) => {
                    tracing::error!(
                        "❌ 浏览器专家失败 | Task: {} | Error: {}",
                        task.task_id,
                        e
                    );
                    Ok(AgentResult::failure(
                        &task.task_id,
                        "browser-001",
                        &format!("网页抓取失败: {}", e),
                        duration,
                    ))
                }
            }
        } else {
            Ok(AgentResult::failure(
                &task.task_id,
                "browser-001",
                "Invalid intent routed to BrowserAgent",
                start.elapsed().as_millis() as u64,
            ))
        }
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["browse_web"]
    }
}
