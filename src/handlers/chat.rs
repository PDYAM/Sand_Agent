//! /chat 接口处理器
//!
//! 处理高频实时交互，支持流式和非流式响应

use crate::llm_providers::ModelType;
use crate::types::{ChatRequest, ErrorResponse, Message, Modality};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use futures::stream::{Stream, StreamExt};
use std::pin::Pin;

/// 提取消息中的纯文本内容（辅助函数）
fn extract_text(message: &Message) -> String {
    message.content.iter()
        .filter_map(|c| match c {
            Modality::Text(t) => Some(t.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// /chat 处理器（非流式）
pub async fn chat_handler(
    State(state): State<crate::AppState>,
    Json(payload): Json<ChatRequest>,
) -> Result<Json<serde_json::Value>, ErrorResponse> {
    tracing::info!(
        "收到聊天请求 | Session: {} | Messages: {} | Stream: {}",
        payload.session_id,
        payload.messages.len(),
        payload.stream
    );

    // 验证请求
    if payload.messages.is_empty() {
        return Err(ErrorResponse {
            error: "InvalidRequest".to_string(),
            message: "消息列表不能为空".to_string(),
            details: None,
        });
    }

    // 处理聊天请求
    match state.session_manager.handle_chat(&payload).await {
        Ok(response) => {
            tracing::info!("聊天请求处理成功 | Session: {}", payload.session_id);
            Ok(Json(serde_json::to_value(response).unwrap()))
        }
        Err(e) => {
            tracing::error!("聊天请求处理失败: {}", e);
            Err(ErrorResponse {
                error: "ProcessingError".to_string(),
                message: format!("处理请求时出错: {}", e),
                details: None,
            })
        }
    }
}

/// /chat/stream 处理器（流式响应）
pub async fn chat_stream_handler(
    State(state): State<crate::AppState>,
    Json(payload): Json<ChatRequest>,
) -> Response {
    use axum::response::sse::{Event, Sse};

    tracing::info!(
        "收到流式聊天请求 | Session: {}",
        payload.session_id
    );

    let session_id = payload.session_id.clone();
    
    // 异步块中需要的克隆
    let mm = state.session_manager.memory.clone();
    let llm = state.session_manager.llm_provider.clone();
    let router = state.session_manager.router.clone();
    let agent_registry = state.agent_registry.clone();

    // 创建流式响应
    let stream: Pin<Box<dyn Stream<Item = Result<Event, anyhow::Error>> + Send>> =
        Box::pin(async_stream::try_stream! {
        // 1. 记录用户输入
        if let Some(last_msg) = payload.messages.last() {
            let text = extract_text(last_msg);

            // 0. 安全护栏：前置输入检查
            if let Err(e) = state.input_guard.check_injection(&text) {
                tracing::warn!("流式请求输入被拦截: {}", e);
                let error_data = serde_json::json!({
                    "type": "error",
                    "error": format!("安全拦截: {}", e),
                    "session_id": session_id
                });
                yield Event::default().json_data(error_data)?;
                return;
            }

            if let Err(e) = mm.log_user_input(&session_id, &text).await {
                tracing::warn!("Failed to log user input: {}", e);
            }
        }

        // 2. 提取现有上下文以供 LLM 记忆参考
        let previous_context = mm.state.get_context(&session_id).await.unwrap_or_default();
        let mut final_messages = Vec::new();
        if !previous_context.is_empty() {
            final_messages.push(crate::types::Message::system(format!("以下是历史对话上下文：\n{}", previous_context)));
        }
        final_messages.extend(payload.messages.clone());

        // 更新本次请求的上下文存储
        let mut context_history = previous_context.clone();
        for msg in &payload.messages {
            let text = extract_text(msg);
            let role_prefix = if msg.role == "user" { "User" } else { "Assistant" };
            context_history.push_str(&format!("{}: {}\n", role_prefix, text));
        }
        let _ = mm.state.set_variable(&session_id, "conversation", &context_history).await;

        // 提取最后一段文本用于打分评判
        let last_text = payload.messages.last().map(|m| extract_text(m)).unwrap_or_default();

        // 动态选择模型
        let model = if let Some(model_name) = &payload.model {
            ModelType::from_str(model_name)
        } else {
            let tier = router.route_request(&last_text);
            match tier {
                crate::orchestrator::router::ModelTier::CloudLlm => Some(ModelType::Qwen3Max),
                crate::orchestrator::router::ModelTier::LocalSlm => Some(ModelType::Qwen35Plus),
            }
        };
        
        // 记录模型字符串形式
        let model_str = model.as_ref().map(|m| m.as_str().to_string()).unwrap_or_else(|| "default".to_string());

        // 调用LLM流式接口或专家代理
        let intent_router = crate::orchestrator::intent_router::IntentRouter::new(llm.clone());
        let intent = intent_router.classify_intent(&final_messages).await.unwrap_or(crate::types::intent::UserIntent::GeneralChat);
        
        let mut accumulated = String::new();

        if intent.needs_expert() {
            tracing::info!("🔍 流式聊天请求已通过 IntentRouter 路由到专家: {}", intent.label());
            
            // 先发送一个“正在思考”的状态块，避免用户等待焦虑
            let thinking_data = serde_json::json!({
                "type": "chunk",
                "content": format!("> 🔄 **专家 [{}] 正在深度处理中，请稍候...**\n\n", intent.label()),
                "session_id": session_id
            });
            yield Event::default().json_data(thinking_data)?;

            let result = intent_router.route_and_execute(intent, final_messages.clone(), &agent_registry).await;
            
            let text = match result {
                Ok(res) => res.text_output().unwrap_or("执行完成，未返回文本格式结果。").to_string(),
                Err(e) => format!("执行专家任务时出错: {}", e),
            };
            
            accumulated = text.clone();
            
            let chunk_data = serde_json::json!({
                "type": "chunk",
                "content": text,
                "session_id": session_id
            });
            yield Event::default().json_data(chunk_data)?;
            
        } else {
            // 普通对话，调用LLM流式接口
            let llm_stream = llm.chat_stream(&final_messages, model.clone());
            futures::pin_mut!(llm_stream);

            while let Some(chunk_result) = llm_stream.next().await {
                match chunk_result {
                    Ok(chunk_str) => {
                        if !chunk_str.is_empty() {
                            accumulated.push_str(&chunk_str);

                            // 发送SSE事件
                            let chunk_data = serde_json::json!({
                                "type": "chunk",
                                "content": chunk_str,
                                "session_id": session_id
                            });

                            yield Event::default().json_data(chunk_data)?;
                        }
                    }
                    Err(e) => {
                        let error_data = serde_json::json!({
                            "type": "error",
                            "error": e.to_string(),
                            "session_id": session_id
                        });
                        yield Event::default().json_data(error_data)?;
                        return;
                    }
                }
            }
        }

        // 3. 记录 LLM 响应
        // 4.5 安全护栏：后置输出脱敏
        let accumulated = state.output_guard.redact(&accumulated);
        
        let _ = mm.log_llm_response(&session_id, &accumulated, &model_str).await;
        
        // 4. 追加助手响应到上下文
        context_history.push_str(&format!("Assistant: {}\n", accumulated));
        let _ = mm.state.set_variable(&session_id, "conversation", &context_history).await;

        // 发送完成事件
        let done_data = serde_json::json!({
            "type": "done",
            "session_id": session_id,
            "full_response": accumulated
        });
        yield Event::default().json_data(done_data)?;
    });

    // 返回SSE响应
    Sse::new(stream)
        .keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(std::time::Duration::from_secs(10))
                .text("keepalive"),
        )
        .into_response()
}

/// GET /chat/{session_id} 获取会话历史
pub async fn get_session_history(
    State(state): State<crate::AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, ErrorResponse> {
    // 从 StateMemory 获取聚合的对话内容
    match state.session_manager.memory.state.get_context(&session_id).await {
        Ok(context) => {
            let response = serde_json::json!({
                "session_id": session_id,
                "context": context,
            });
            Ok(Json(response))
        }
        Err(e) => Err(ErrorResponse {
            error: "SessionNotFound".to_string(),
            message: format!("无法获取会话: {}", e),
            details: None,
        }),
    }
}

/// DELETE /chat/{session_id} 清除会话历史
pub async fn delete_session(
    State(state): State<crate::AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, ErrorResponse> {
    // 使用新的 MemoryManager 清空状态
    if let Err(e) = state.session_manager.memory.state.clear_state(&session_id).await {
        return Err(ErrorResponse {
            error: "ClearFailed".to_string(),
            message: format!("清除会话失败: {}", e),
            details: None,
        });
    }

    let response = serde_json::json!({
        "status": "success",
        "message": "会话已清除",
        "session_id": session_id
    });

    Ok(Json(response))
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        let status = match self.error.as_str() {
            "InvalidRequest" => StatusCode::BAD_REQUEST,
            "SessionNotFound" => StatusCode::NOT_FOUND,
            "ProcessingError" | "ClearFailed" => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = Json(self);
        (status, body).into_response()
    }
}
