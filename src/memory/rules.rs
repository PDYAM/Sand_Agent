use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use glob::Pattern;
use tracing::debug;

/// 模块化规则元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleMetadata {
    /// 匹配路径的 Glob 模式数组
    pub paths: Vec<String>,
    /// 规则优先级（数字越大越高）
    #[serde(default)]
    pub priority: i32,
}

/// 模块化规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRule {
    pub id: String,
    pub content: String,
    pub metadata: RuleMetadata,
    pub source: String, // "project" 或 "user"
}

/// 模块化规则管理器
pub struct RuleManager {
    rules: Vec<MemoryRule>,
    workdir: PathBuf,
}

impl RuleManager {
    pub fn new(workdir: impl Into<PathBuf>) -> Self {
        Self {
            rules: Vec::new(),
            workdir: workdir.into(),
        }
    }

    /// 扫描指定目录下的规则文件 (.md)
    pub fn discover_rules(&mut self, dir: &Path, source: &str) -> anyhow::Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        debug!("正在扫描 {} 规则目录: {}", source, dir.display());

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("md") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(rule) = self.parse_rule(&content, &path, source) {
                        debug!("已加载规则: {} (来自 {})", rule.id, source);
                        self.rules.push(rule);
                    }
                }
            }
        }
        Ok(())
    }

    /// 解析带有 Frontmatter 的规则文件
    fn parse_rule(&self, content: &str, path: &Path, source: &str) -> anyhow::Result<MemoryRule> {
        // 简单的 Markdown Frontmatter 解析 (支持 --- 分割)
        if !content.starts_with("---") {
            return Err(anyhow::anyhow!("缺少 Frontmatter"));
        }

        let parts: Vec<&str> = content.splitn(3, "---").collect();
        if parts.len() < 3 {
            return Err(anyhow::anyhow!("无效的规则格式"));
        }

        let metadata: RuleMetadata = serde_yaml::from_str(parts[1])?;
        let body = parts[2].trim().to_string();
        
        Ok(MemoryRule {
            id: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            content: body,
            metadata,
            source: source.to_string(),
        })
    }

    /// 根据当前处理的文件路径列表，获取生效的全部规则
    pub fn get_active_rules(&self, paths_in_context: &[String]) -> String {
        let mut active_content = String::new();
        let mut matched_rules: Vec<&MemoryRule> = Vec::new();

        for rule in &self.rules {
            let mut is_match = false;
            
            // 如果没写 paths，默认全局生效
            if rule.metadata.paths.is_empty() {
                is_match = true;
            } else {
                for pattern_str in &rule.metadata.paths {
                    if let Ok(pattern) = Pattern::new(pattern_str) {
                        for target in paths_in_context {
                            if pattern.matches(target) {
                                is_match = true;
                                break;
                            }
                        }
                    }
                    if is_match { break; }
                }
            }

            if is_match {
                matched_rules.push(rule);
            }
        }

        // 按优先级排序
        matched_rules.sort_by_key(|r| std::cmp::Reverse(r.metadata.priority));

        for rule in matched_rules {
            active_content.push_str(&format!("\n### RULE: {}\n{}\n", rule.id, rule.content));
        }

        active_content
    }

    /// 重新加载
    pub fn reload(&mut self) -> anyhow::Result<()> {
        self.rules.clear();
        let project_rules = self.workdir.join(".agent").join("rules");
        self.discover_rules(&project_rules, "project")?;
        // 这里后续可以扩展 HOME 目录下的全局规则
        Ok(())
    }
}
