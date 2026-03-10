//! 强类型意图识别系统
//!
//! 通过 LLM 结构化输出将用户意图映射为 Rust 枚举，
//! 实现类型安全的意图路由。

use serde::{Deserialize, Serialize};

/// 用户意图枚举 — 通过 LLM 结构化输出获取
///
/// 大模型被要求输出符合此枚举的 JSON，
/// 然后通过 `serde_json::from_str` 反序列化为强类型。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "intent", content = "params")]
pub enum UserIntent {
    /// 普通聊天，无需特殊处理
    #[serde(rename = "general_chat")]
    GeneralChat,

    /// 市场调研 / 竞品分析
    #[serde(rename = "market_research")]
    MarketResearch {
        topic: String,
        #[serde(default = "default_depth")]
        depth: String,
    },

    /// 代码生成
    #[serde(rename = "code_generation")]
    CodeGeneration {
        language: String,
        requirements: String,
    },

    /// 数据库查询（自然语言 → SQL）
    #[serde(rename = "database_query")]
    DatabaseQuery {
        natural_query: String,
    },

    /// 数据分析
    #[serde(rename = "data_analysis")]
    DataAnalysis {
        data_sources: Vec<String>,
        question: String,
    },

    /// 报告生成
    #[serde(rename = "report_generation")]
    ReportGeneration {
        topic: String,
        #[serde(default = "default_format")]
        format: String,
    },

    /// 翻译
    #[serde(rename = "translation")]
    Translation {
        text: String,
        target_lang: String,
    },

    /// 文件系统操作
    #[serde(rename = "file_system")]
    FileSystem {
        /// 操作类型: read, create, modify
        operation: String,
        /// 文件路径
        path: String,
        /// 写入/修改的内容 (read时为空)
        #[serde(default)]
        content: Option<String>,
    },

    /// 联网搜索 (Baidu Search)
    #[serde(rename = "web_search")]
    WebSearch {
        query: String,
    },

    /// 浏览器访问（抓取网页内容）
    #[serde(rename = "browse_web")]
    BrowseWeb {
        /// 要访问的网页URL
        url: String,
    },

    /// 终端执行命令
    #[serde(rename = "execute_command")]
    ExecuteCommand {
        /// 要执行的命令
        command: String,
        /// 可选的工作目录
        #[serde(default)]
        cwd: Option<String>,
    },

    /// 自主研究任务（需要按目标自主编写代码、测试、修正并循环）
    #[serde(rename = "autonomous_task")]
    AutonomousTask {
        /// 终极目标或研究方向
        goal: String,
        /// 可选的工作目录
        #[serde(default)]
        cwd: Option<String>,
    },

    /// 无法识别的意图
    #[serde(rename = "unknown")]
    Unknown {
        raw_input: String,
    },
}

fn default_depth() -> String {
    "standard".to_string()
}

fn default_format() -> String {
    "markdown".to_string()
}

impl UserIntent {
    /// 返回意图的标签名（用于日志和路由匹配）
    pub fn label(&self) -> &str {
        match self {
            Self::GeneralChat => "general_chat",
            Self::MarketResearch { .. } => "market_research",
            Self::CodeGeneration { .. } => "code_generation",
            Self::DatabaseQuery { .. } => "database_query",
            Self::DataAnalysis { .. } => "data_analysis",
            Self::ReportGeneration { .. } => "report_generation",
            Self::Translation { .. } => "translation",
            Self::FileSystem { .. } => "file_system",
            Self::WebSearch { .. } => "web_search",
            Self::BrowseWeb { .. } => "browse_web",
            Self::ExecuteCommand { .. } => "execute_command",
            Self::AutonomousTask { .. } => "autonomous_task",
            Self::Unknown { .. } => "unknown",
        }
    }

    /// 是否需要专家智能体处理（非普通聊天）
    pub fn needs_expert(&self) -> bool {
        !matches!(self, Self::GeneralChat | Self::Unknown { .. })
    }

    /// 生成提交给 LLM 的意图识别 System Prompt
    pub fn classification_prompt() -> &'static str {
        r#"你是一个意图分类器。请分析用户的最后一条消息，判断其意图并输出严格的 JSON。

可选意图：
- general_chat: 普通聊天、闲聊、问答
- market_research: 市场调研、竞品分析、行业研究
  参数: {"topic": "研究主题", "depth": "standard|deep"}
- code_generation: 编写代码、编程
  参数: {"language": "编程语言", "requirements": "具体需求"}
- database_query: 数据库查询、SQL 相关
  参数: {"natural_query": "自然语言描述的查询"}
- data_analysis: 数据分析、统计
  参数: {"data_sources": ["数据源列表"], "question": "分析问题"}
- report_generation: 生成报告、总结文档
  参数: {"topic": "报告主题", "format": "markdown|html|pdf"}
- translation: 翻译
  参数: {"text": "要翻译的文本", "target_lang": "目标语言"}
- file_system: 文件系统操作（读取、创建、修改文件内容、列举目录、查询文件信息）
  参数: {"operation": "read|create|modify|list|info", "path": "文件或目录的路径(支持绝对路径如C:\Users\...)", "content": "要写入的内容(仅create和modify需要)"}
  说明: read=读取文件内容, create=创建新文件, modify=修改已有文件, list=列举目录下的文件, info=查询文件/目录的元信息
- web_search: 联网搜索、实时查询、查一下
  参数: {"query": "搜索关键词"}
- browse_web: 访问指定网页、打开URL、抓取网页内容
  参数: {"url": "要访问的网页URL"}
- execute_command: 执行终端/shell命令、编译代码、运行脚本等
  参数: {"command": "要执行的命令字符串", "cwd": "可选的运行工作目录"}
- autonomous_task: 自主完成复杂的编程或研究任务（需要按目标自动编写代码、运行测试、自我修正多次迭代）
  参数: {"goal": "终极目标或研究方向", "cwd": "可选的工作目录"}
- unknown: 无法判断

只输出 JSON，不要任何其他文字。格式：
{"intent": "意图名", "params": {参数对象}}
对于 general_chat 和 unknown，params 可以省略或为 null。"#
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_general_chat_deserialize() {
        let json = r#"{"intent": "general_chat"}"#;
        let intent: UserIntent = serde_json::from_str(json).unwrap();
        assert_eq!(intent.label(), "general_chat");
        assert!(!intent.needs_expert());
    }

    #[test]
    fn test_code_generation_deserialize() {
        let json = r#"{"intent": "code_generation", "params": {"language": "python", "requirements": "排序算法"}}"#;
        let intent: UserIntent = serde_json::from_str(json).unwrap();
        assert_eq!(intent.label(), "code_generation");
        assert!(intent.needs_expert());

        if let UserIntent::CodeGeneration { language, requirements } = &intent {
            assert_eq!(language, "python");
            assert_eq!(requirements, "排序算法");
        } else {
            panic!("Expected CodeGeneration");
        }
    }

    #[test]
    fn test_market_research_default_depth() {
        let json = r#"{"intent": "market_research", "params": {"topic": "AI芯片"}}"#;
        let intent: UserIntent = serde_json::from_str(json).unwrap();
        if let UserIntent::MarketResearch { topic, depth } = &intent {
            assert_eq!(topic, "AI芯片");
            assert_eq!(depth, "standard");
        } else {
            panic!("Expected MarketResearch");
        }
    }

    #[test]
    fn test_intent_roundtrip() {
        let intent = UserIntent::Translation {
            text: "Hello World".to_string(),
            target_lang: "中文".to_string(),
        };
        let json = serde_json::to_string(&intent).unwrap();
        let parsed: UserIntent = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.label(), "translation");
    }
}
