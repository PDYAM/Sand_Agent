//! Firecrawl HTTP Client
//!
//! 封装 Firecrawl API 调用，提供高质量网页抓取能力

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::Duration;

/// Firecrawl 客户端
#[derive(Clone)]
pub struct FirecrawlClient {
    api_key: String,
    base_url: String,
    client: reqwest::Client,
}

/// 抓取选项
#[derive(Debug, Clone, Serialize)]
pub struct ScrapeOptions {
    pub url: String,
    pub formats: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<Action>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u32>,
}

/// 交互动作
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Click { selector: String },
    Write { text: String },
    Press { key: String },
    Wait { milliseconds: u32 },
    Screenshot,
    Scroll { direction: String },
}

/// 抓取结果
#[derive(Debug, Clone, Deserialize)]
pub struct ScrapeResult {
    pub success: bool,
    pub data: Option<ScrapeData>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScrapeData {
    pub markdown: Option<String>,
    pub html: Option<String>,
    pub screenshot: Option<String>,
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub source_url: Option<String>,
    pub status_code: Option<u16>,
}

/// 搜索选项
#[derive(Debug, Clone, Serialize)]
pub struct SearchOptions {
    pub query: String,
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scrape_options: Option<ScrapeOptionsForSearch>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScrapeOptionsForSearch {
    pub formats: Vec<String>,
}

/// 搜索结果
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResult {
    pub success: bool,
    pub data: Option<SearchData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchData {
    pub web: Vec<WebResult>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebResult {
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub position: Option<u32>,
    pub markdown: Option<String>,
}

/// Map URL 选项
#[derive(Debug, Clone, Serialize)]
pub struct MapOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

/// Map 结果
#[derive(Debug, Clone, Deserialize)]
pub struct MapResult {
    pub success: bool,
    pub links: Option<Vec<String>>,
}

impl FirecrawlClient {
    /// 创建新的 Firecrawl 客户端
    pub fn new(api_key: String, base_url: Option<String>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://api.firecrawl.dev".to_string()),
            client,
        }
    }

    /// 抓取单个页面
    pub async fn scrape(&self, options: ScrapeOptions) -> Result<ScrapeResult> {
        let url = format!("{}/v2/scrape", self.base_url);

        let response = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&options)
            .send()
            .await
            .context("Failed to send scrape request")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Firecrawl API error ({}): {}", status, error_text);
        }

        let result: ScrapeResult = response
            .json()
            .await
            .context("Failed to parse scrape response")?;

        Ok(result)
    }

    /// 搜索并可选地抓取结果
    pub async fn search(&self, options: SearchOptions) -> Result<SearchResult> {
        let url = format!("{}/v2/search", self.base_url);

        let response = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&options)
            .send()
            .await
            .context("Failed to send search request")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Firecrawl search API error ({}): {}", status, error_text);
        }

        let result: SearchResult = response
            .json()
            .await
            .context("Failed to parse search response")?;

        Ok(result)
    }

    /// Map 网站 URL
    pub async fn map_url(&self, url: &str, options: Option<MapOptions>) -> Result<MapResult> {
        let endpoint = format!("{}/v2/map", self.base_url);

        let mut body = json!({ "url": url });
        if let Some(opts) = options {
            if let Some(search) = opts.search {
                body["search"] = json!(search);
            }
        }

        let response = self.client
            .post(&endpoint)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to send map request")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Firecrawl map API error ({}): {}", status, error_text);
        }

        let result: MapResult = response
            .json()
            .await
            .context("Failed to parse map response")?;

        Ok(result)
    }

    /// 简化的抓取方法 - 仅获取 Markdown
    pub async fn scrape_markdown(&self, url: &str) -> Result<String> {
        let options = ScrapeOptions {
            url: url.to_string(),
            formats: vec!["markdown".to_string()],
            actions: None,
            timeout: None,
        };

        let result = self.scrape(options).await?;

        if !result.success {
            anyhow::bail!("Scrape failed: {:?}", result.error);
        }

        result.data
            .and_then(|d| d.markdown)
            .ok_or_else(|| anyhow::anyhow!("No markdown content returned"))
    }

    /// 简化的搜索方法 - 搜索并返回内容
    pub async fn search_with_content(&self, query: &str, limit: u32) -> Result<Vec<WebResult>> {
        let options = SearchOptions {
            query: query.to_string(),
            limit: Some(limit),
            scrape_options: Some(ScrapeOptionsForSearch {
                formats: vec!["markdown".to_string()],
            }),
        };

        let result = self.search(options).await?;

        if !result.success {
            anyhow::bail!("Search failed");
        }

        Ok(result.data.map(|d| d.web).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // 需要真实 API Key
    async fn test_scrape_markdown() {
        let client = FirecrawlClient::new(
            "fc-test-key".to_string(),
            None,
        );

        let result = client.scrape_markdown("https://example.com").await;
        assert!(result.is_ok());
    }
}
