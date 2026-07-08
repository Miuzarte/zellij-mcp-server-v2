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
pub struct NewTabRequest {
    /// Optional name for the new tab.
    pub name: Option<String>,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SwitchTabRequest {
    /// Tab name to switch to.
    pub tab_name: String,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameTabRequest {
    /// New name for the current tab. Omit this to restore the default tab name.
    pub new_name: Option<String>,
    /// Session name to target. Uses the current session if not provided.
    pub session_name: Option<String>,
}

#[tool_router(router = tab_tools)]
impl ZellijMcpServer {
    /// Create a new tab.
    #[tool]
    async fn new_tab(
        &self,
        Parameters(request): Parameters<NewTabRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let name = request.name.clone();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.new_tab(name))
        {
            Ok(Some(name)) => Ok(success(format!("Created tab '{}'", name))),
            Ok(None) => Ok(success("Created new tab".to_string())),
            Err(error) => Ok(failure(format!("Failed to create tab: {}", error))),
        }
    }

    /// Close the current tab.
    #[tool]
    async fn close_tab(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| manager.close_tab())
        {
            Ok(()) => Ok(success("Closed current tab".to_string())),
            Err(error) => Ok(failure(format!("Failed to close tab: {}", error))),
        }
    }

    /// List all tabs in the target session.
    #[tool]
    async fn list_tabs(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                if let Err(error) = manager.refresh_current_tab() {
                    tracing::debug!(
                        "Failed to refresh current tab before listing tabs: {}",
                        error
                    );
                }

                let tabs = manager.list_tabs()?;
                let current = manager.current_tab_name().map(str::to_string);
                Ok((tabs, current))
            }) {
            Ok((tabs, current)) => Ok(success(format_tabs(tabs, current))),
            Err(error) => Ok(failure(format!("Failed to list tabs: {}", error))),
        }
    }

    /// Switch to a specific tab by name.
    #[tool]
    async fn switch_tab(
        &self,
        Parameters(request): Parameters<SwitchTabRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let tab_name = request.tab_name.clone();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                manager.switch_to_tab(tab_name)
            }) {
            Ok(()) => Ok(success(format!("Switched to tab '{}'", request.tab_name))),
            Err(error) => Ok(failure(format!("Failed to switch tab: {}", error))),
        }
    }

    /// Rename the current tab, or restore the default name when no new name is provided.
    #[tool]
    async fn rename_tab(
        &self,
        Parameters(request): Parameters<RenameTabRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;
        let new_name = request.new_name.clone();

        match self
            .manager
            .with_session_mut(request.session_name, |manager| {
                if let Some(name) = new_name {
                    manager.rename_tab(name.clone())?;
                    Ok(format!("Renamed current tab to '{}'", name))
                } else {
                    manager.undo_rename_tab()?;
                    Ok("Restored current tab name".to_string())
                }
            }) {
            Ok(message) => Ok(success(message)),
            Err(error) => Ok(failure(format!("Failed to rename tab: {}", error))),
        }
    }

    /// Show the current session layout.
    #[tool]
    async fn show_layout(
        &self,
        Parameters(request): Parameters<SessionRequest>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let _operation_guard = self.operation_lock.lock().await;

        match self
            .manager
            .with_session(request.session_name, |manager| manager.dump_layout())
        {
            Ok(layout) => Ok(success(format!("Layout:\n{}", layout))),
            Err(error) => Ok(failure(format!("Failed to show layout: {}", error))),
        }
    }
}

pub fn tool_router() -> ToolRouter<ZellijMcpServer> {
    ZellijMcpServer::tab_tools()
}

fn format_tabs(tabs: Vec<String>, current: Option<String>) -> String {
    if tabs.is_empty() {
        return "No tabs".to_string();
    }

    let mut output = String::from("Tabs:");
    for tab in tabs {
        let marker = if current.as_deref() == Some(tab.as_str()) {
            " (current)"
        } else {
            ""
        };
        output.push_str(&format!("\n- {}{}", tab, marker));
    }

    output
}

fn success(message: String) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(message)])
}

fn failure(message: String) -> CallToolResult {
    tracing::error!("{}", message);
    CallToolResult::error(vec![ContentBlock::text(message)])
}
