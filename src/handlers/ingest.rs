//! /ingest 接口处理器
//!
//! 处理重负载的异步数据摄入，支持多模态数据清洗与向量化

use crate::types::{IngestPayload, IngestResponse, JobStatus, ErrorResponse};
use axum::{extract::State, Json};
use tokio::sync::mpsc;
use uuid::Uuid;

/// 数据摄入任务
#[derive(Debug, Clone)]
pub struct IngestJob {
    pub job_id: String,
    pub payload: IngestPayload,
    pub status: JobStatus,
}

/// 摄入管理器
pub struct IngestManager {
    job_sender: mpsc::UnboundedSender<IngestJob>,
}

impl IngestManager {
    pub fn new() -> Self {
        let (job_sender, mut job_receiver) = mpsc::unbounded_channel::<IngestJob>();

        // 启动后台处理任务
        tokio::spawn(async move {
            while let Some(job) = job_receiver.recv().await {
                Self::process_job(job).await;
            }
        });

        Self { job_sender }
    }

    /// 提交数据摄入任务
    pub fn submit_job(&self, payload: IngestPayload) -> String {
        let job_id = Uuid::new_v4().to_string();
        let job = IngestJob {
            job_id: job_id.clone(),
            payload,
            status: JobStatus::Pending,
        };

        if let Err(_) = self.job_sender.send(job) {
            tracing::error!("Failed to submit ingest job");
        }

        job_id
    }

    /// 后台处理数据摄入任务
    async fn process_job(job: IngestJob) {
        tracing::info!(
            "开始处理数据摄入任务 | Job: {} | Type: {}",
            job.job_id,
            job.payload.data_type
        );

        // 模拟数据处理流程
        match job.payload.data_type.as_str() {
            "pdf" => {
                tracing::info!("处理PDF文档: {}", job.payload.source_id);
                // 1. 提取文本
                // 2. 分块
                // 3. 向量化
                // 4. 存储到向量数据库
            }
            "database_dump" => {
                tracing::info!("处理数据库转储: {}", job.payload.source_id);
                // 1. 解析SQL/CSV
                // 2. 表结构分析
                // 3. 数据清洗
                // 4. 向量化存储
            }
            "web_page" => {
                tracing::info!("处理网页内容: {}", job.payload.source_id);
                // 1. 爬取网页
                // 2. 清理HTML
                // 3. 提取正文
                // 4. 向量化
            }
            _ => {
                tracing::warn!("未知数据类型: {}", job.payload.data_type);
            }
        }

        // 模拟处理时间
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        tracing::info!("数据摄入任务完成 | Job: {}", job.job_id);
    }
}

impl Default for IngestManager {
    fn default() -> Self {
        Self::new()
    }
}

/// /ingest 处理器
pub async fn ingest_handler(
    State(state): State<crate::AppState>,
    Json(payload): Json<IngestPayload>,
) -> Result<Json<IngestResponse>, ErrorResponse> {
    tracing::info!(
        "收到数据摄入请求 | Source: {} | Type: {}",
        payload.source_id,
        payload.data_type
    );

    // 验证数据类型
    let valid_types = ["pdf", "database_dump", "iot_sensor", "web_page", "text"];
    if !valid_types.contains(&payload.data_type.as_str()) {
        return Err(ErrorResponse {
            error: "InvalidDataType".to_string(),
            message: format!(
                "不支持的数据类型: {}. 支持的类型: {}",
                payload.data_type,
                valid_types.join(", ")
            ),
            details: None,
        });
    }

    // 提交任务到后台队列
    let job_id = state.ingest_manager.submit_job(payload.clone());

    let response = IngestResponse {
        status: "accepted".to_string(),
        job_id: job_id.clone(),
        message: "数据已进入向量化清洗队列".to_string(),
        estimated_time: Some(120), // 预计2分钟
    };

    tracing::info!("数据摄入任务已提交 | Job: {}", job_id);

    Ok(Json(response))
}

/// GET /ingest/{job_id} 查询任务状态
pub async fn get_ingest_status(
    axum::extract::Path(job_id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, ErrorResponse> {
    // 这里应该从数据库或缓存中查询实际状态
    let response = serde_json::json!({
        "job_id": job_id,
        "status": "processing",
        "progress": 65,
        "message": "正在向量化数据块..."
    });

    Ok(Json(response))
}
