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
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NewTabRequest {
    /// 新 tab 的可选名称。
    pub name: Option<String>,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SwitchTabRequest {
    /// 要切换到的 tab 名称。
    pub tab_name: String,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameTabRequest {
    /// 当前 tab 的新名称。省略时恢复默认 tab 名称。
    pub new_name: Option<String>,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[tool_router(router = tab_tools)]
impl ZellijMcpServer {
    /// 创建新的 tab。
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

    /// 关闭当前 tab。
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

    /// 列出目标 session 中的所有 tab。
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

    /// 按名称切换到指定 tab。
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

    /// 重命名当前 tab；未提供新名称时恢复默认 tab 名称。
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

    /// 显示当前 session 的 layout。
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
