//! 会话管理模块
//!
//! 负责整合 MemoryManager 处理 /chat 路由的核心逻辑

use crate::llm_providers::{LLMProvider, ModelType};
use crate::orchestrator::router::{ModelRouter, ModelTier};
use crate::memory::MemoryManager;
use crate::types::{ChatRequest, ChatResponse, Message, Modality};
use anyhow::Result;
use std::sync::Arc;

use crate::orchestrator::guard::{InputGuard, OutputGuard};

/// 会话管理器
pub struct SessionManager {
    pub llm_provider: Arc<dyn LLMProvider>,
    pub router: Arc<ModelRouter>,
    pub memory: Arc<MemoryManager>,
    pub input_guard: Arc<InputGuard>,
    pub output_guard: Arc<OutputGuard>,
    pub agent_registry: Arc<crate::orchestrator::registry::AgentRegistry>,
}

impl SessionManager {
    pub fn new(
        llm_provider: Arc<dyn LLMProvider>, 
        router: Arc<ModelRouter>, 
        memory: Arc<MemoryManager>,
        input_guard: Arc<InputGuard>,
        output_guard: Arc<OutputGuard>,
        agent_registry: Arc<crate::orchestrator::registry::AgentRegistry>,
    ) -> Result<Self> {
        Ok(Self {
            llm_provider,
            router,
            memory,
            input_guard,
            output_guard,
            agent_registry,
        })
    }

    /// 提取消息中的纯文本内容
    fn extract_text(message: &Message) -> String {
        message.content.iter()
            .filter_map(|c| match c {
                Modality::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 处理聊天请求（非流式）
    pub async fn handle_chat(&self, request: &ChatRequest) -> Result<ChatResponse> {
        let session_id = &request.session_id;

        // 1. 记录用户输入到 Episodic Memory
        // 提取并记录最后一条用户消息
        if let Some(last_msg) = request.messages.last() {
            let text = Self::extract_text(last_msg);
            
            // 0. 安全护栏：前置输入检查
            if let Err(e) = self.input_guard.check_injection(&text) {
                tracing::warn!("输入被拦截: {}", e);
                return Err(anyhow::anyhow!("安全拦截: {}", e));
            }

            self.memory.log_user_input(session_id, &text).await?;
        }

        let mut context_history = String::new();
        // 获取现有的上文
        if let Ok(ctx) = self.memory.state.get_context(session_id).await {
            context_history = ctx;
        }

        let mut llm_messages = Vec::new();
        if !context_history.is_empty() {
            llm_messages.push(Message::system(format!("以下是历史对话上下文：\n{}", context_history)));
        }
        llm_messages.extend(request.messages.clone());

        let mut current_messages = Vec::new();
        for msg in &request.messages {
            let text = Self::extract_text(msg);
            let role_prefix = if msg.role == "user" { "User" } else { "Assistant" };
            let line = format!("{}: {}", role_prefix, text);
            context_history.push_str(&line);
            context_history.push('\n');
            current_messages.push(msg.clone());
        }

        // 覆盖保存更新后的 State Memory
        self.memory.state.set_variable(session_id, "conversation", &context_history).await?;

        // 提取最后一条用户消息用于路由打分
        let last_text = request.messages.last().map(|m| Self::extract_text(m)).unwrap_or_default();

        // 动态智能选择模型
        let model = if let Some(model_name) = &request.model {
            ModelType::from_str(model_name)
        } else {
            let tier = self.router.route_request(&last_text);
            match tier {
                ModelTier::CloudLlm => Some(ModelType::Qwen3Max),  // 高级模型
                ModelTier::LocalSlm => Some(ModelType::Qwen35Plus), // 基础模型(模拟本地小模型)
            }
        };

        // 4. 调用 IntentRouter 进行意图识别
        let intent_router = crate::orchestrator::intent_router::IntentRouter::new(self.llm_provider.clone());
        let intent = intent_router.classify_intent(&llm_messages).await.unwrap_or(crate::types::intent::UserIntent::GeneralChat);

        let (reply, usage) = if intent.needs_expert() {
            tracing::info!("🔍 处理聊天请求已通过 IntentRouter 路由到专家: {}", intent.label());
            let result = intent_router.route_and_execute(intent, llm_messages, &self.agent_registry).await?;
            (
                result.text_output().unwrap_or("执行完成，未返回文本结果").to_string(),
                crate::types::UsageStats::default() // 专家任务暂时无法穿透获取底层 token
            )
        } else {
            // 普通对话
            self.llm_provider
                .chat_with_usage(&llm_messages, model.clone())
                .await?
        };

        // 4.5 安全护栏：后置输出脱敏
        let reply = self.output_guard.redact(&reply);

        // 5. 记录 LLM 响应到 Episodic Memory 和 State Memory
        let model_str = model.as_ref().map(|m| m.as_str().to_string()).unwrap_or_else(|| "default".to_string());
        self.memory.log_llm_response(session_id, &reply, &model_str).await?;

        context_history.push_str(&format!("Assistant: {}\n", reply));
        self.memory.state.set_variable(session_id, "conversation", &context_history).await?;

        // 6. 异步触发记忆压缩检查（不阻塞当前请求）
        // 已经在 MemoryCompressor 中通过后台任务实现，此处无需主动触发
        // (在 main.rs 中会启动 compressor 的后台轮询)

        Ok(ChatResponse {
            status: "success".to_string(),
            session_id: session_id.clone(),
            reply,
            usage: Some(usage),
        })
    }
}
