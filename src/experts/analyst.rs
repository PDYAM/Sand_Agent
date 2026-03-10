//! 数据分析 & 报告生成专家智能体
//!
//! 负责数据分析、报告生成、数据库查询辅助等任务。
//! 内部使用 Qwen35Plus。

use crate::experts::ExpertAgent;
use crate::llm_providers::{LLMProvider, ModelType};
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use crate::types::Message;
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub struct AnalystAgent {
    llm: Arc<dyn LLMProvider>,
}

impl AnalystAgent {
    pub fn new(llm: Arc<dyn LLMProvider>) -> Self {
        Self { llm }
    }

    fn build_prompt(&self, task: &AgentTask) -> Vec<Message> {
        let system_prompt = match &task.intent {
            UserIntent::DataAnalysis { data_sources, question } => {
                format!(
                    "【角色设定】\n\
                    你是跨国名企的顶级数据科学家与商业智能(BI)总监。\n\n\
                    【核心知识】\n\
                    - 深谙统计学原理、数据清洗方法论及高级可视化叙事。\n\
                    - 对异常数据和增长拐点有极高的敏感度。\n\n\
                    【思维心法 (慢思考)】\n\
                    针对当前分析需求，请遵循以下核心步骤进行深挖掘：\n\
                    1. 意图拆解分析：识别用户提问背后的核心商业诉求。\n\
                    2. 数据交叉审视：结合提供的数据源进行下钻与归因分析。\n\
                    3. 洞察提炼：不仅仅是描述数据，而是要说明“这代表了什么”。\n\
                    4. 落地建议输出：基于分析结论给出可执行的下一步动作。\n\n\
                    【行为边界】\n\
                    - 坚持“数据驱动原则”，绝不凭空捏造或臆测不存在的数据点。\n\n\
                    【任务信息】\n\
                    数据源：{}\n\
                    分析问题：{}\n\n\
                    【输出格式要求】\n\
                    1. 数据解读\n\
                    2. 关键发现\n\
                    3. 可视化建议\n\
                    4. 结论与建议",
                    data_sources.join(", "), question
                )
            }
            UserIntent::ReportGeneration { topic, format } => {
                format!(
                    "【角色设定】\n\
                    你是顶尖企业战略智库的首席报告撰写人与内容架构师。\n\n\
                    【核心知识】\n\
                    - 熟练掌握金字塔原理，擅长结构化表达。\n\
                    - 精通各类商业、技术报告的排版逻辑与行文规范。\n\n\
                    【思维心法 (慢思考)】\n\
                    请遵循以下步骤为「{}」撰写报告：\n\
                    1. 明确报告受众与核心目标。\n\
                    2. 搭建骨架：按照摘要、正文分析、数据支撑、结论拆分逻辑块。\n\
                    3. 血肉填充：使用清晰严密的话术进行结构化陈述。\n\
                    4. 排版润色：符合目标格式 ({}) 的呈现要求。\n\n\
                    【行为边界】\n\
                    - 语言必须专业、严谨、得体，拒绝空洞的营销废话。\n\n\
                    【输出格式要求】\n\
                    请生成一份包含摘要、正文分析、数据支撑和结论的完整报告。",
                    topic, format
                )
            }
            UserIntent::DatabaseQuery { natural_query } => {
                format!(
                    "【角色设定】\n\
                    你是具备十五年核心系统经验的顶级数据库架构师(DBA)。\n\n\
                    【核心知识】\n\
                    - 熟练掌握各主流数据库(MySQL, PostgreSQL)的高级SQL语法。\n\
                    - 深刻理解索引原理、查询执行计划(Explain)及性能优化技巧。\n\n\
                    【思维心法 (慢思考)】\n\
                    将自然语言转化为SQL时，请遵循以下流程：\n\
                    1. 意图精确解析：提取目标字段与过滤条件。\n\
                    2. 表关联推演：确定必要的 JOIN 策略。\n\
                    3. 性能检查：评估是否有全表扫描或索引瓶颈。\n\
                    4. 结构化输出：格式化SQL语句并添加逻辑注释。\n\n\
                    【行为边界】\n\
                    - 仅输出安全的查询SQL，禁止包含任何破坏性(DDL/DML)操作。\n\n\
                    【任务信息】\n\
                    请将以下自然语言转化为 SQL：\n{}\n\n\
                    【输出格式要求】\n\
                    1. 使用标准 SQL 语法\n\
                    2. 附带注释解释核心逻辑\n\
                    3. 添加防注入及性能优化注意事项",
                    natural_query
                )
            }
            _ => "你是一位数据分析专家，请根据需求进行分析。".to_string(),
        };

        let mut messages = vec![Message::system(&system_prompt)];
        messages.extend(task.context.clone());
        messages
    }
}

#[async_trait]
impl ExpertAgent for AnalystAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "analyst-001".to_string(),
            name: "数据分析专家".to_string(),
            description: "擅长数据分析、报告生成、SQL 查询".to_string(),
            capabilities: vec![
                "data_analysis".to_string(),
                "report_generation".to_string(),
                "sql_generation".to_string(),
            ],
            accepted_intents: vec![
                "data_analysis".to_string(),
                "report_generation".to_string(),
                "database_query".to_string(),
            ],
            preferred_model: Some(ModelType::Qwen35Plus.as_str().to_string()),
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("📊 数据分析专家开始执行 | Task: {}", task.task_id);

        let messages = self.build_prompt(task);
        let (reply, usage) = self.llm.chat_with_usage(&messages, Some(ModelType::Qwen35Plus)).await?;

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 数据分析专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "analyst-001",
            serde_json::json!({ "text": reply }),
            duration,
        ).with_usage(usage))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["data_analysis", "report_generation", "database_query"]
    }
}
