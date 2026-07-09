use std::path::PathBuf;

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{manager::DumpRange, mcp::ZellijMcpServer};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WriteRequest {
    /// 要写入的文本。支持 \n、\t、\r、\e 和 \xNN 等转义序列。
    pub text: String,
    /// 是否在文本后追加换行。默认值为 true。
    #[serde(default = "default_true")]
    pub add_newline: bool,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WriteMultipleRequest {
    /// 要写入的命令列表。每条命令都会自动追加换行。
    pub commands: Vec<String>,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendKeyRequest {
    /// 要发送的按键。支持 ctrl+c、ctrl+d、ctrl+z、ctrl+l、插入符控制键、alt
    /// 加单个字符、enter、tab、backspace、escape、delete、insert、home、end、pageup、pagedown、
    /// 方向键、f1 到 f12，以及单个字符。
    pub key: String,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DumpScreenRequest {
    /// 返回最后 N 行。不能与 start 和 end 同时使用。
    pub lines: Option<usize>,
    /// 起始行号，从 1 开始。必须与 end 同时使用，且不能与 lines 同时使用。
    pub start: Option<usize>,
    /// 结束行号，从 1 开始。必须与 start 同时使用，且不能与 lines 同时使用。
    pub end: Option<usize>,
    /// 导出完整 viewport 时是否包含 scrollback。默认值为 false。
    #[serde(default)]
    pub include_scrollback: bool,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetLogDirRequest {
    /// dump_screen 写入持久化 screen dump 的目录。
    pub path: PathBuf,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[tool_router(router = readwrite_tools)]
impl ZellijMcpServer {
    /// 向当前 tab 写入文本，可选择是否追加换行，并返回最近的屏幕输出。
    #[tool]
    async fn write(
        &self,
        Parameters(request): Parameters<WriteRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                manager.write_text(&request.text, request.add_newline)
            }) {
            Ok(content) => {
                let action = if request.add_newline {
                    "command"
                } else {
                    "text"
                };
                Ok(success(format!("Sent {}\n{}", action, content)))
            }
            Err(error) => Ok(failure(format!("Failed to write: {}", error))),
        }
    }

    /// 向当前 tab 写入多条命令，每条命令都会自动追加换行。
    #[tool]
    async fn write_multiple(
        &self,
        Parameters(request): Parameters<WriteMultipleRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let command_count = request.commands.len();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                manager.write_multiple(&request.commands)
            }) {
            Ok(content) => Ok(success(format!(
                "Sent {} commands\n{}",
                command_count, content
            ))),
            Err(error) => Ok(failure(format!("Failed to write commands: {}", error))),
        }
    }

    /// 发送特殊按键，例如 enter、ctrl+c 或 f1。
    #[tool]
    async fn send_key(
        &self,
        Parameters(request): Parameters<SendKeyRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.with_session(request.session_name, |manager| {
            manager.send_key_string(&request.key)
        }) {
            Ok(key_name) => Ok(success(format!("Sent key: {}", key_name))),
            Err(error) => Ok(failure(format!("Failed to send key: {}", error))),
        }
    }

    /// 导出当前屏幕内容，可选择最后若干行或从 1 开始计数的行范围。
    #[tool]
    async fn dump_screen(
        &self,
        Parameters(request): Parameters<DumpScreenRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let range = match dump_range(&request) {
            Ok(range) => range,
            Err(error) => return Ok(failure(format!("Invalid dump range: {}", error))),
        };

        match self
            .manager
            .with_session(request.session_name, |manager| manager.dump_screen(range))
        {
            Ok((content, Some(path))) => Ok(success(format!(
                "Dumped screen to {}\n{}",
                path.display(),
                content
            ))),
            Ok((content, None)) => Ok(success(content)),
            Err(error) => Ok(failure(format!("Failed to dump screen: {}", error))),
        }
    }

    /// 设置持久化 screen dump 文件的输出目录。
    #[tool]
    async fn set_log_dir(
        &self,
        Parameters(request): Parameters<SetLogDirRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .set_session_log_dir(request.session_name, request.path.clone())
        {
            Ok(()) => Ok(success(format!(
                "Log directory set to {}",
                request.path.display()
            ))),
            Err(error) => Ok(failure(format!("Failed to set log directory: {}", error))),
        }
    }
}

pub fn tool_router() -> ToolRouter<ZellijMcpServer> {
    ZellijMcpServer::readwrite_tools()
}

fn dump_range(request: &DumpScreenRequest) -> anyhow::Result<DumpRange> {
    match (request.lines, request.start, request.end) {
        (Some(lines), None, None) => Ok(DumpRange::Last(lines)),
        (None, Some(start), Some(end)) => Ok(DumpRange::Range { start, end }),
        (None, None, None) => Ok(DumpRange::Viewport(request.include_scrollback)),
        (Some(_), Some(_), _) | (Some(_), _, Some(_)) => {
            anyhow::bail!("lines cannot be combined with start or end")
        }
        (None, Some(_), None) | (None, None, Some(_)) => {
            anyhow::bail!("start and end must be provided together")
        }
    }
}

fn default_true() -> bool {
    true
}

fn success(message: String) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(message)])
}

fn failure(message: String) -> CallToolResult {
    tracing::error!("{}", message);
    CallToolResult::error(vec![ContentBlock::text(message)])
}
