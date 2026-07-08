use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::ZellijMcpServer;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SessionRequest {
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AttachPaneRequest {
    /// Pane ID to attach to, such as a bare integer, terminal_N, or plugin_N.
    pub pane_id: String,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenamePaneRequest {
    /// New name for the current or attached pane.
    pub new_name: String,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[tool_router(router = pane_tools)]
impl ZellijMcpServer {
    /// List panes in the current tab.
    #[tool]
    async fn list_panes(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.list_panes())
        {
            Ok(panes) => Ok(success(format_panes("Current tab panes", panes))),
            Err(error) => Ok(failure(format!("Failed to list panes: {}", error))),
        }
    }

    /// List panes in the current tab.
    #[tool]
    async fn list_tab_panes(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.list_tab_panes())
        {
            Ok(panes) => Ok(success(format_panes("Current tab panes", panes))),
            Err(error) => Ok(failure(format!("Failed to list tab panes: {}", error))),
        }
    }

    /// List panes across the whole session.
    #[tool]
    async fn list_session_panes(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session(request.session_name, |manager| manager.list_session_panes())
        {
            Ok(panes) => Ok(success(format_panes("Session panes", panes))),
            Err(error) => Ok(failure(format!("Failed to list session panes: {}", error))),
        }
    }

    /// Attach to a pane so later pane-targeted operations use it.
    #[tool]
    async fn attach_pane(
        &self,
        Parameters(request): Parameters<AttachPaneRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let pane_id = request.pane_id.clone();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.attach_pane(pane_id))
        {
            Ok(pane_id) => Ok(success(format!("Attached pane {}", pane_id))),
            Err(error) => Ok(failure(format!("Failed to attach pane: {}", error))),
        }
    }

    /// Detach from the current pane without closing it.
    #[tool]
    async fn detach_pane(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                manager.detach_pane();
                Ok(())
            }) {
            Ok(()) => Ok(success("Detached current pane".to_string())),
            Err(error) => Ok(failure(format!("Failed to detach pane: {}", error))),
        }
    }

    /// Close the current or attached pane.
    #[tool]
    async fn close_pane(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.close_pane())
        {
            Ok(()) => Ok(success("Closed current pane".to_string())),
            Err(error) => Ok(failure(format!("Failed to close pane: {}", error))),
        }
    }

    /// Rename the current or attached pane.
    #[tool]
    async fn rename_pane(
        &self,
        Parameters(request): Parameters<RenamePaneRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let new_name = request.new_name.clone();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                manager.rename_pane(new_name)
            }) {
            Ok(()) => Ok(success(format!(
                "Renamed current pane to '{}'",
                request.new_name
            ))),
            Err(error) => Ok(failure(format!("Failed to rename pane: {}", error))),
        }
    }

    /// Get the currently attached pane ID.
    #[tool]
    async fn get_current_pane(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self.manager.with_session(request.session_name, |manager| {
            Ok(manager.current_pane_id())
        }) {
            Ok(Some(pane_id)) => Ok(success(format!("Current pane: {}", pane_id))),
            Ok(None) => Ok(success("No current pane attached".to_string())),
            Err(error) => Ok(failure(format!("Failed to get current pane: {}", error))),
        }
    }
}

pub fn tool_router() -> ToolRouter<ZellijMcpServer> {
    ZellijMcpServer::pane_tools()
}

fn format_panes(title: &str, panes: String) -> String {
    if panes.trim().is_empty() {
        return "No panes".to_string();
    }

    format!("{}:\n{}", title, panes)
}

fn success(message: String) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(message)])
}

fn failure(message: String) -> CallToolResult {
    tracing::error!("{}", message);
    CallToolResult::error(vec![ContentBlock::text(message)])
}
