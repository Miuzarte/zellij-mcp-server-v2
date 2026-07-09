use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::ZellijMcpServer;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AttachSessionRequest {
    /// 要附加的 Zellij session 名称。
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NewSessionRequest {
    /// 要创建的 Zellij session 名称。
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DetachSessionRequest {
    /// 要分离的 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SelectSessionRequest {
    /// 要设为当前 session 的已附加 session 名称。
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameSessionRequest {
    /// Session 的新名称。
    pub new_name: String,
    /// 要重命名的 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[tool_router(router = session_tools)]
impl ZellijMcpServer {
    /// 按名称创建 detached Zellij session，然后自动附加到该 session。
    #[tool]
    async fn new_session(
        &self,
        Parameters(request): Parameters<NewSessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.new_session(request.session_name.clone()) {
            Ok(created) => {
                let message = if created {
                    format!("Created and attached to session '{}'", request.session_name)
                } else {
                    format!("Attached to existing session '{}'", request.session_name)
                };
                Ok(success(message))
            }
            Err(error) => Ok(failure(format!("Failed to create session: {}", error))),
        }
    }

    /// 按名称附加到已有的 Zellij session。
    #[tool]
    async fn attach_session(
        &self,
        Parameters(request): Parameters<AttachSessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.attach(request.session_name.clone()) {
            Ok(()) => Ok(success(format!(
                "Attached to session '{}' and set it as current",
                request.session_name
            ))),
            Err(error) => Ok(failure(format!("Failed to attach session: {}", error))),
        }
    }

    /// 从已附加的 Zellij session 分离。
    #[tool]
    async fn detach_session(
        &self,
        Parameters(request): Parameters<DetachSessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.detach(request.session_name) {
            Ok(session_name) => Ok(success(format!("Detached from session '{}'", session_name))),
            Err(error) => Ok(failure(format!("Failed to detach session: {}", error))),
        }
    }

    /// 列出所有可用的 Zellij session，并标记已附加和当前 session。
    #[tool]
    async fn list_sessions(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.session_list() {
            Ok(output) => Ok(success(output)),
            Err(error) => Ok(failure(format!("Failed to list sessions: {}", error))),
        }
    }

    /// 选择当前活跃的已附加 session。
    #[tool]
    async fn select_session(
        &self,
        Parameters(request): Parameters<SelectSessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .set_current_session(Some(request.session_name.clone()))
        {
            Ok(()) => Ok(success(format!(
                "Current session: {}",
                request.session_name
            ))),
            Err(error) => Ok(failure(format!("Failed to select session: {}", error))),
        }
    }

    /// 获取当前活跃 session 的名称。
    #[tool]
    async fn get_current_session(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.current_session_name() {
            Ok(Some(session_name)) => Ok(success(format!("Current session: {}", session_name))),
            Ok(None) => Ok(success("No current session".to_string())),
            Err(error) => Ok(failure(format!("Failed to get current session: {}", error))),
        }
    }

    /// 重命名 Zellij session。
    #[tool]
    async fn rename_session(
        &self,
        Parameters(request): Parameters<RenameSessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .rename_session(request.session_name, request.new_name.clone())
        {
            Ok(()) => Ok(success(format!(
                "Renamed session to '{}'",
                request.new_name
            ))),
            Err(error) => Ok(failure(format!("Failed to rename session: {}", error))),
        }
    }

    fn session_list(&self) -> anyhow::Result<String> {
        let sessions = self.manager.list_available()?;

        if sessions.is_empty() {
            return Ok("No active sessions".to_string());
        }

        let attached = self.manager.list_attached()?;
        let current = self.manager.current_session_name()?;
        let mut output = String::from("Available sessions:");

        for session in sessions {
            let marker = if current.as_deref() == Some(session.as_str()) {
                " (current)"
            } else if attached.iter().any(|attached| attached == &session) {
                " (attached)"
            } else {
                ""
            };
            output.push_str(&format!("\n- {}{}", session, marker));
        }

        Ok(output)
    }
}

pub fn tool_router() -> ToolRouter<ZellijMcpServer> {
    ZellijMcpServer::session_tools()
}

fn success(message: String) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(message)])
}

fn failure(message: String) -> CallToolResult {
    tracing::error!("{}", message);
    CallToolResult::error(vec![ContentBlock::text(message)])
}
