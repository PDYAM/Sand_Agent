//! 终端执行专家智能体
//!
//! 负责在本地沙箱/终端中执行 shell 命令、脚本、编译等任务，并返回执行结果。

use crate::experts::ExpertAgent;
use crate::types::a2a::{AgentCard, AgentResult, AgentTask};
use crate::types::intent::UserIntent;
use anyhow::{Context, Result};
use async_trait::async_trait;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::time::timeout;

pub struct ExecutorAgent;

impl ExecutorAgent {
    pub fn new() -> Self {
        Self {}
    }

    /// 执行单条 shell 命令
    async fn execute_command(&self, command: &str, cwd: Option<&str>, max_duration: Duration) -> Result<String> {
        let mut cmd = if cfg!(target_os = "windows") {
            let mut c = Command::new("powershell");
            c.arg("-Command").arg(command);
            c
        } else {
            let mut c = Command::new("bash");
            c.arg("-c").arg(command);
            c
        };

        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }

        cmd.stdout(Stdio::piped())
           .stderr(Stdio::piped());

        let mut child = cmd.spawn().context("无法启动进程")?;

        let mut stdout = child.stdout.take().expect("Failed to open stdout");
        let mut stderr = child.stderr.take().expect("Failed to open stderr");

        let mut out_bytes = Vec::new();
        let mut err_bytes = Vec::new();

        // 异步读取输出，带超时控制（使用字节读取避免 UTF-8 错误）
        let read_stdout = async { stdout.read_to_end(&mut out_bytes).await };
        let read_stderr = async { stderr.read_to_end(&mut err_bytes).await };
        let wait_child = async { child.wait().await };

        let run_all = async {
            tokio::join!(read_stdout, read_stderr, wait_child)
        };

        match timeout(max_duration, run_all).await {
            Ok((stdout_res, stderr_res, status_res)) => {
                stdout_res?;
                stderr_res?;
                let status: std::process::ExitStatus = status_res?;

                // 使用 from_utf8_lossy 容忍非 UTF-8 字符
                let out_str = String::from_utf8_lossy(&out_bytes);
                let err_str = String::from_utf8_lossy(&err_bytes);

                let mut result = String::new();
                if !out_str.trim().is_empty() {
                    result.push_str(&format!("STDOUT:\n{}\n", out_str.trim()));
                }
                if !err_str.trim().is_empty() {
                    result.push_str(&format!("STDERR:\n{}\n", err_str.trim()));
                }
                result.push_str(&format!("EXIT STATUS: {:?}", status.code()));

                // 截断过长的输出
                if result.len() > 30000 {
                    result.truncate(30000);
                    result.push_str("\n... [输出过长已截断]");
                }

                Ok(result)
            }
            Err(_) => {
                // 超时，尝试终止进程
                let _ = child.kill().await;
                let out_str = String::from_utf8_lossy(&out_bytes);
                let err_str = String::from_utf8_lossy(&err_bytes);
                Ok(format!("命令执行超时 (>{:?})\n已部分捕获到的输出:\nSTDOUT:\n{}\nSTDERR:\n{}", max_duration, out_str, err_str))
            }
        }
    }
}

#[async_trait]
impl ExpertAgent for ExecutorAgent {
    fn agent_card(&self) -> AgentCard {
        AgentCard {
            agent_id: "executor-001".to_string(),
            name: "执行专家".to_string(),
            description: "负责在终端中执行 shell 命令（编译、运行脚本等）并返回结果".to_string(),
            capabilities: vec!["shell_execution".to_string(), "compile".to_string(), "run_script".to_string()],
            accepted_intents: vec!["execute_command".to_string()],
            preferred_model: None, // 工具型 Agent，不需要调用 LLM
        }
    }

    async fn execute(&self, task: &AgentTask) -> Result<AgentResult> {
        let start = std::time::Instant::now();
        tracing::info!("💻 执行专家开始工作 | Task: {}", task.task_id);

        let result_text = match &task.intent {
            UserIntent::ExecuteCommand { command, cwd } => {
                // 默认超时 5 分钟
                let max_dur = Duration::from_secs(300);
                self.execute_command(command, cwd.as_deref(), max_dur).await?
            }
            _ => "不支持的意图类型".to_string(),
        };

        let duration = start.elapsed().as_millis() as u64;
        tracing::info!("✅ 执行专家完成 | Task: {} | {}ms", task.task_id, duration);

        Ok(AgentResult::success(
            &task.task_id,
            "executor-001",
            serde_json::json!({ "text": result_text }),
            duration,
        ))
    }

    fn supported_intents(&self) -> Vec<&str> {
        vec!["execute_command"]
    }
}
