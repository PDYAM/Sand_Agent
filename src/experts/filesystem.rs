//! 文件系统操作专家智能体
//!
//! 负责本地文件的读取、创建、安全修改（自动备份）、目录列举和文件信息查询。
//! 支持系统范围内任意路径访问。严格禁止任何删除操作。

use crate::experts::ExpertAgent;
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use anyhow::{Context, Result};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tokio::fs;

pub struct FileSystemAgent {
    base_dir: PathBuf,
}

impl FileSystemAgent {
    pub fn new() -> Self {
        let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self { base_dir }
    }

    /// 解析路径 — 支持绝对路径和相对路径，无目录限制
    fn resolve_path(&self, requested_path: &str) -> Result<PathBuf> {
        let requested = Path::new(requested_path);
        let absolute_requested = if requested.is_absolute() {
            requested.to_path_buf()
        } else {
            self.base_dir.join(requested)
        };

        // 规范化路径以解析 "../" 等
        let mut normalized = PathBuf::new();
        for component in absolute_requested.components() {
            match component {
                std::path::Component::ParentDir => {
                    normalized.pop();
                }
                std::path::Component::Normal(c) => normalized.push(c),
                std::path::Component::RootDir | std::path::Component::Prefix(_) => {
                    normalized.push(component)
                }
                _ => {}
            }
        }

        Ok(normalized)
    }

    /// 读取文件内容
    async fn handle_read(&self, path: &Path) -> Result<String> {
        if !path.exists() {
            anyhow::bail!("File does not exist: {}", path.display());
        }
        if !path.is_file() {
            anyhow::bail!("Path is not a regular file: {}", path.display());
        }

        // 尝试以 UTF-8 文本读取；若失败则报告为二进制文件
        match fs::read_to_string(path).await {
            Ok(content) => {
                let char_count = content.chars().count();
                if char_count > 50_000 {
                    let truncated: String = content.chars().take(50_000).collect();
                    Ok(format!(
                        "File read successfully (truncated, showing first 50000 of {} chars).\nContent:\n{}",
                        char_count, truncated
                    ))
                } else {
                    Ok(format!("File read successfully.\nContent:\n{}", content))
                }
            }
            Err(_) => {
                let bytes = fs::read(path).await.context("Failed to read file as bytes")?;
                Ok(format!(
                    "File is binary ({} bytes). Cannot display as text.\nPath: {}",
                    bytes.len(),
                    path.display()
                ))
            }
        }
    }

    /// 创建新文件
    async fn handle_create(&self, path: &Path, content: Option<&String>) -> Result<String> {
        if path.exists() {
            anyhow::bail!("Cannot create: File already exists at {}", path.display());
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .await
                .context("Failed to create parent directories")?;
        }

        let write_content = content.map(|s| s.as_str()).unwrap_or("");
        fs::write(path, write_content)
            .await
            .context("Failed to write to new file")?;
        Ok(format!(
            "File created successfully at: {}",
            path.display()
        ))
    }

    /// 修改文件（自动备份）
    async fn handle_modify(&self, path: &Path, content: Option<&String>) -> Result<String> {
        if !path.exists() {
            anyhow::bail!("Cannot modify: File does not exist at {}", path.display());
        }
        if !path.is_file() {
            anyhow::bail!(
                "Cannot modify: Path is not a regular file: {}",
                path.display()
            );
        }

        // 创建带时间戳的备份文件
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let backup_ext = format!("bak.{}", timestamp);
        let backup_path = path.with_extension(backup_ext);

        fs::copy(path, &backup_path)
            .await
            .context("Failed to create backup before modifying")?;

        let write_content = content.map(|s| s.as_str()).unwrap_or("");
        fs::write(path, write_content)
            .await
            .context("Failed to overwrite file content")?;

        Ok(format!(
            "File successfully modified.\nOriginal file backed up at: {}\nModified file: {}",
            backup_path.display(),
            path.display()
        ))
    }

    /// 列举目录内容
    async fn handle_list(&self, path: &Path) -> Result<String> {
        if !path.exists() {
            anyhow::bail!("Directory does not exist: {}", path.display());
        }
        if !path.is_dir() {
            anyhow::bail!("Path is not a directory: {}", path.display());
        }

        let mut entries = Vec::new();
        let mut dir = fs::read_dir(path)
            .await
            .context("Failed to read directory")?;

        let mut count = 0u32;
        while let Some(entry) = dir.next_entry().await.context("Failed to read entry")? {
            count += 1;
            if count > 500 {
                entries.push("... (truncated, more than 500 entries)".to_string());
                break;
            }

            let metadata = entry.metadata().await;
            let file_type = if entry.path().is_dir() {
                "📁 DIR "
            } else {
                "📄 FILE"
            };

            let size_info = match &metadata {
                Ok(m) => {
                    if m.is_file() {
                        let size = m.len();
                        if size > 1_048_576 {
                            format!("{:.1} MB", size as f64 / 1_048_576.0)
                        } else if size > 1024 {
                            format!("{:.1} KB", size as f64 / 1024.0)
                        } else {
                            format!("{} B", size)
                        }
                    } else {
                        "-".to_string()
                    }
                }
                Err(_) => "?".to_string(),
            };

            let modified = match &metadata {
                Ok(m) => match m.modified() {
                    Ok(t) => {
                        let dt: chrono::DateTime<chrono::Local> = t.into();
                        dt.format("%Y-%m-%d %H:%M").to_string()
                    }
                    Err(_) => "-".to_string(),
                },
                Err(_) => "-".to_string(),
            };

            let name = entry.file_name().to_string_lossy().to_string();
            entries.push(format!(
                "{} {:>10}  {}  {}",
                file_type, size_info, modified, name
            ));
        }

        Ok(format!(
            "Directory listing of: {}\nTotal entries: {}\n\n{}",
            path.display(),
            count,
            entries.join("\n")
        ))
    }

    /// 查询文件/目录信息
    async fn handle_info(&self, path: &Path) -> Result<String> {
        if !path.exists() {
            anyhow::bail!("Path does not exist: {}", path.display());
        }

        let metadata = fs::metadata(path)
            .await
            .context("Failed to read metadata")?;

        let file_type = if metadata.is_dir() {
            "Directory"
        } else if metadata.is_file() {
            "File"
        } else {
            "Other"
        };

        let size = metadata.len();
        let size_str = if size > 1_048_576 {
            format!("{} bytes ({:.1} MB)", size, size as f64 / 1_048_576.0)
        } else if size > 1024 {
            format!("{} bytes ({:.1} KB)", size, size as f64 / 1024.0)
        } else {
            format!("{} bytes", size)
        };

        let modified = match metadata.modified() {
            Ok(t) => {
                let dt: chrono::DateTime<chrono::Local> = t.into();
                dt.format("%Y-%m-%d %H:%M:%S").to_string()
            }
            Err(_) => "Unknown".to_string(),
        };

        let readonly = metadata.permissions().readonly();

        Ok(format!(
            "File Information:\n  Path: {}\n  Type: {}\n  Size: {}\n  Modified: {}\n  Read-only: {}",
            path.display(),
            file_type,
            size_str,
            modified,
            if readonly { "Yes" } else { "No" }
        ))
    }
}

#[async_trait]
impl ExpertAgent for FileSystemAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "fs-001".to_string(),
            name: "文件系统专家".to_string(),
            description: "处理文件读取、创建、安全修改、目录列举和文件信息查询。支持系统全路径访问。不支持删除操作。".to_string(),
            capabilities: vec![
                "file_read".to_string(),
                "file_create".to_string(),
                "file_modify".to_string(),
                "file_list".to_string(),
                "file_info".to_string(),
            ],
            accepted_intents: vec!["file_system".to_string()],
            preferred_model: None,
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("📁 文件专家开始执行 | Task: {}", task.task_id);

        if let UserIntent::FileSystem {
            operation,
            path,
            content,
        } = &task.intent
        {
            let safe_path = match self.resolve_path(path) {
                Ok(p) => p,
                Err(e) => {
                    return Ok(AgentResult::failure(
                        &task.task_id,
                        "fs-001",
                        &e.to_string(),
                        start.elapsed().as_millis() as u64,
                    ))
                }
            };

            let result_msg = match operation.as_str() {
                "read" => self.handle_read(&safe_path).await,
                "create" => self.handle_create(&safe_path, content.as_ref()).await,
                "modify" => self.handle_modify(&safe_path, content.as_ref()).await,
                "list" => self.handle_list(&safe_path).await,
                "info" => self.handle_info(&safe_path).await,
                "delete" => Err(anyhow::anyhow!(
                    "File deletion is strictly prohibited by system guards."
                )),
                _ => Err(anyhow::anyhow!(
                    "Unsupported file system operation: {}",
                    operation
                )),
            };

            let duration = start.elapsed().as_millis() as u64;
            match result_msg {
                Ok(msg) => {
                    tracing::info!(
                        "✅ 文件专家完成 | Task: {} | Op: {} | {}ms",
                        task.task_id,
                        operation,
                        duration
                    );
                    Ok(AgentResult::success(
                        &task.task_id,
                        "fs-001",
                        serde_json::json!({ "text": msg }),
                        duration,
                    ))
                }
                Err(e) => {
                    tracing::error!("❌ 文件专家失败 | Task: {} | Error: {}", task.task_id, e);
                    Ok(AgentResult::failure(
                        &task.task_id,
                        "fs-001",
                        &e.to_string(),
                        duration,
                    ))
                }
            }
        } else {
            Ok(AgentResult::failure(
                &task.task_id,
                "fs-001",
                "Invalid intent routed to FileSystemAgent",
                start.elapsed().as_millis() as u64,
            ))
        }
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["file_system"]
    }
}
