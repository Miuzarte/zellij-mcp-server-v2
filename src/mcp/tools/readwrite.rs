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
    /// Text to write. Supports escape sequences such as \n, \t, \r, \e, and \xNN.
    pub text: String,
    /// Whether to add a newline after the text. Defaults to true.
    #[serde(default = "default_true")]
    pub add_newline: bool,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WriteMultipleRequest {
    /// Commands to write. Each command is followed by a newline.
    pub commands: Vec<String>,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendKeyRequest {
    /// Key to send. Supported formats include ctrl+c, ctrl+d, ctrl+z, ctrl+l, caret control keys,
    /// alt plus one character, enter, tab, backspace, escape, delete, insert, home, end, pageup,
    /// pagedown, arrows, f1 through f12, and a single character.
    pub key: String,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DumpScreenRequest {
    /// Return the last N lines. Mutually exclusive with start and end.
    pub lines: Option<usize>,
    /// Start line, 1-indexed. Must be used with end and is mutually exclusive with lines.
    pub start: Option<usize>,
    /// End line, 1-indexed. Must be used with start and is mutually exclusive with lines.
    pub end: Option<usize>,
    /// Include scrollback when dumping the full viewport. Defaults to false.
    #[serde(default)]
    pub include_scrollback: bool,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetLogDirRequest {
    /// Directory where dump_screen writes persistent screen dumps.
    pub path: PathBuf,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[tool_router(router = readwrite_tools)]
impl ZellijMcpServer {
    /// Write text to the current tab with an optional newline and return recent screen output.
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

    /// Write multiple commands to the current tab, each followed by a newline.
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

    /// Send a special key such as enter, ctrl+c, or f1.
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

    /// Dump current screen content, optionally selecting the last lines or a 1-indexed line range.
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

    /// Set the directory used for persistent screen dump files.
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
