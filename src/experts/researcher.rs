//! 自动研究专家智能体 (Researcher Agent)
//!
//! 负责执行自主闭环研究任务：编写代码 -> 运行/测试 -> 提取错误 -> 反思修正 -> 重试。
//! 灵感来自 autoresearch 项目。

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::orchestrator::reflexion::ReflexionEngine;
use crate::orchestrator::registry::AgentRegistry;
use crate::memory::MemoryManager;
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use std::sync::{Arc, Weak};
use tokio::sync::RwLock;


pub struct ResearcherAgent {
    llm: Arc<dyn LLMProvider>,
    reflexion: Arc<ReflexionEngine>,
    registry: Arc<RwLock<Option<Weak<AgentRegistry>>>>,
    memory: Arc<RwLock<Option<Arc<MemoryManager>>>>,
    max_iterations: usize,
}

impl ResearcherAgent {
    pub fn new(
        llm: Arc<dyn LLMProvider>,
        reflexion: Arc<ReflexionEngine>,
    ) -> Self {
        Self {
            llm,
            reflexion,
            registry: Arc::new(RwLock::new(None)),
            memory: Arc::new(RwLock::new(None)),
            max_iterations: 5, // 默认最多重试 5 次
        }
    }

    /// 注册后由外部注入 Registry
    pub async fn set_registry(&self, registry: Weak<AgentRegistry>) {
        let mut reg = self.registry.write().await;
        *reg = Some(registry);
    }

    pub async fn set_memory(&self, memory: Arc<MemoryManager>) {
        let mut mem = self.memory.write().await;
        *mem = Some(memory);
    }

    /// 执行子任务并获取结果（通过内部路由给其他专家）
    async fn delegate_subtask(&self, intent_label: &str, intent: UserIntent, task_context: Vec<Message>) -> Result<String> {
        let registry_weak = {
            let lock = self.registry.read().await;
            lock.clone()
        };
        
        let registry_arc = registry_weak
            .and_then(|w| w.upgrade())
            .context("AgentRegistry 已被释放或未注入")?;        

        tracing::info!("🔄 ResearcherAgent 尝试委派任务 | Intent: {} | Registry Agents: {}", intent_label, registry_arc.count());
        let agent = registry_arc.find_by_intent(intent_label)
            .context(format!("找不到能处理 {} 意图的专家", intent_label))?;
            
        let sub_task = AgentTask::new("researcher-delegation", &agent.agent_card().agent_id, intent, task_context);
        let result = agent.execute(&sub_task).await?;
        
        Ok(result.text_output().unwrap_or_default().to_string())
    }

    /// 核心的研究闭环循环
    async fn run_autonomous_loop(&self, goal: &str, cwd: Option<&str>) -> Result<String> {
        let mut attempt = 1;
        let mut past_context = String::new();
        let mut final_successful_output = String::new();

        loop {
            tracing::info!("🔄 研究专家进入第 {} 次迭代...", attempt);
            
            // 阶段 1：LLM 分析目标与过往经验，决定下一步动作（写代码 还是 运行命令）
            // 2. 注入模块化规则 (Modular Rules)
            let mut rules_context = String::new();
            if let Some(memory_arc) = self.memory.read().await.as_ref() {
                let rules_manager = memory_arc.rules.read().await;
                // 默认匹配当前工作路径或整体项目
                rules_context = rules_manager.get_active_rules(&[".".to_string()]);
            }
            
            let system_prompt = format!(
                "你是一个具备自主研究能力的 AI 专家。\n\
                你的目标: {}\n\
                当前工作目录: {}\n\
                你拥有以下工具: `FileSystemAgent` (读写文件), `ExecutorAgent` (执行终端命令)。\n\
                \n\
                ### 运行规则与项目偏好 (Modular Rules):\n\
                {}\n\
                \n\
                ### 操作指南:\n\
                1. 始终先查看目录结构了解项目情况。\n\
                2. 如果报错，利用 Reflexion 结果进行修正。\n\
                3. 最终必须产出一个结论或确认任务完成。\n\
                \n\
                请以 JSON 格式输出下一步动作: {{\"action\": \"write_file|run_command|finish\", \"params\": {{...}}, \"thought\": \"...\"}}",
                goal,
                cwd.unwrap_or_else(|| ".".into()),
                if rules_context.is_empty() { "暂无特定规则" } else { &rules_context }
            );
            tracing::debug!("Researcher 注入规则长度: {}", rules_context.len());

            let sys_msg = Message::system(system_prompt.clone());
            let user_msg = Message::user(format!(
                "【执行历史与经验】\n{}\n\n请给出下一步行动指令。",
                if past_context.is_empty() { "无近期经验，当前是第一次尝试。" } else { &past_context }
            ));
            let messages = vec![sys_msg, user_msg];
            
            tracing::info!("🧠 正在进行第 {} 次迭代思考...", attempt);
            let (llm_reply, _) = self.llm.chat_with_usage(&messages, Some(ModelType::Gpt54)).await?;
            
            // 解析 JSON Action
            let action_json: serde_json::Value = if let Some(start) = llm_reply.find('{') {
                if let Some(end) = llm_reply.rfind('}') {
                    serde_json::from_str(&llm_reply[start..=end]).unwrap_or(serde_json::json!({}))
                } else {
                    serde_json::json!({})
                }
            } else {
                serde_json::json!({})
            };

            let action_type = action_json["action"].as_str().unwrap_or("");
            let params = &action_json["params"];

            if action_type == "finish" || action_type == "done" {
                tracing::info!("🎉 研究任务已确认完成！");
                final_successful_output = llm_reply;
                break;
            } else if action_type == "run_command" {
                let cmd = params["command"].as_str().unwrap_or("").to_string();
                if cmd.is_empty() { 
                    past_context.push_str("\n[错误: run_command 缺少 command 参数]");
                    continue; 
                }
                tracing::info!("执行命令: {}", cmd);
                
                // 委托给 ExecutorAgent
                let intent = UserIntent::ExecuteCommand {
                    command: cmd.clone(),
                    cwd: cwd.map(|s| s.to_string()),
                };
                let result = self.delegate_subtask("execute_command", intent, vec![]).await?;
                
                let is_error = result.contains("EXIT STATUS: Some(1)") || result.contains("FAIL") || result.contains("error");
                
                if is_error {
                    tracing::warn!("❌ 命令执行失败，进入反思...");
                    let lesson = self.reflexion.generate_reflection(
                        goal,
                        &format!("运行了命令: {}", cmd),
                        &result,
                    ).await?;
                    
                    past_context.push_str(&format!("\n[尝试{}: 运行命令 `{}`，失败。日志摘要: {}。教训: {}]", attempt, cmd, result.chars().take(200).collect::<String>(), lesson));
                } else {
                    tracing::info!("✅ 命令执行成功");
                    past_context.push_str(&format!("\n[尝试{}: 运行命令 `{}`，成功。]", attempt, cmd));
                }
            } else if action_type == "write_file" {
                let path = params["path"].as_str().unwrap_or("");
                let mut content = params["content"].as_str().unwrap_or("").to_string();
                
                if content.is_empty() {
                    content = self.extract_code_block(&llm_reply);
                }
                
                if path.is_empty() || content.is_empty() {
                    past_context.push_str(&format!("\n[尝试{}: 尝试写入文件，但参数缺失。]", attempt));
                } else {
                    tracing::info!("尝试写入文件: {}", path);
                    let intent = UserIntent::FileSystem {
                        operation: "modify".to_string(),
                        path: path.to_string(),
                        content: Some(content),
                    };
                    
                    match self.delegate_subtask("file_system", intent, vec![]).await {
                        Ok(_) => {
                            past_context.push_str(&format!("\n[尝试{}: 成功修改了文件 `{}`。]", attempt, path));
                        }
                        Err(e) => {
                            past_context.push_str(&format!("\n[尝试{}: 修改文件 `{}` 时发生错误：{}]", attempt, path, e));
                        }
                    }
                }
            } else {
                 past_context.push_str(&format!("\n[尝试{}: LLM 没有输出标准的 ACTION 标记，等待下轮修正。]", attempt));
            }

            attempt += 1;
            if attempt > self.max_iterations {
                tracing::warn!("⚠️ 达到最大研究迭代次数 ({})，强制退出循环。", self.max_iterations);
                return Err(anyhow!("未能在 {} 次迭代内完成研究任务。\n最后状态:\n{}", self.max_iterations, past_context));
            }
        }

        Ok(format!("自主研究完成！\n执行总结:\n{}\n\n最终结果:\n{}", past_context, final_successful_output))
    }
    
    fn extract_code_block(&self, text: &str) -> String {
        let mut in_block = false;
        let mut code = String::new();
        for line in text.lines() {
            if line.starts_with("```") {
                in_block = !in_block;
                continue;
            }
            if in_block {
                code.push_str(line);
                code.push('\n');
            }
        }
        code.trim().to_string()
    }
}

#[async_trait]
impl ExpertAgent for ResearcherAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "researcher-001".to_string(),
            name: "自动研究专家".to_string(),
            description: "执行具备自主反思闭环的高级任务（如自动修Bug、运行测试等）".to_string(),
            capabilities: vec!["autonomous_loop".to_string(), "self_correction".to_string()],
            accepted_intents: vec!["autonomous_task".to_string()],
            preferred_model: Some(ModelType::Qwen35Plus.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("🧪 研究专家开始闭环工作 | Task: {}", task.task_id);

        let result_text = match &task.intent {
            UserIntent::AutonomousTask { goal, cwd } => {
                self.run_autonomous_loop(goal, cwd.as_deref()).await?
            }
            _ => "不支持的意图类型".to_string(),
        };

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 研究专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "researcher-001",
            serde_json::json!({ "text": result_text }),
            duration,
        ))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["autonomous_task"]
    }
}
