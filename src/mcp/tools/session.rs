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
    /// Session name to attach to.
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NewSessionRequest {
    /// Session name to create.
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DetachSessionRequest {
    /// Session name to detach from. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SelectSessionRequest {
    /// Attached session name to set as current.
    pub session_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameSessionRequest {
    /// New name for the session.
    pub new_name: String,
    /// Session name to rename. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[tool_router(router = session_tools)]
impl ZellijMcpServer {
    /// Create a detached Zellij session by name, then attach to it.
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

    /// Attach to an existing Zellij session by name.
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

    /// Detach from an attached Zellij session.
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

    /// List all available Zellij sessions and mark attached/current sessions.
    #[tool]
    async fn list_sessions(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.session_list() {
            Ok(output) => Ok(success(output)),
            Err(error) => Ok(failure(format!("Failed to list sessions: {}", error))),
        }
    }

    /// Select the current active attached session.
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

    /// Get the current active session name.
    #[tool]
    async fn get_current_session(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.current_session_name() {
            Ok(Some(session_name)) => Ok(success(format!("Current session: {}", session_name))),
            Ok(None) => Ok(success("No current session".to_string())),
            Err(error) => Ok(failure(format!("Failed to get current session: {}", error))),
        }
    }

    /// Rename a Zellij session.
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
