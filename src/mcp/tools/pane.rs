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
pub struct AttachPaneRequest {
    /// 要附加的 pane ID，例如纯数字、terminal_N 或 plugin_N。
    pub pane_id: String,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenamePaneRequest {
    /// 当前或已附加 pane 的新名称。
    pub new_name: String,
    /// 目标 session 名称。未提供时使用当前 session。
    pub session_name: Option<String>,
}

#[tool_router(router = pane_tools)]
impl ZellijMcpServer {
    /// 列出当前 tab 中的 pane。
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

    /// 列出当前 tab 中的 pane。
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

    /// 列出整个 session 中的 pane。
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

    /// 附加到指定 pane，后续 pane 相关操作会优先使用它。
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

    /// 从当前 pane 分离，但不关闭该 pane。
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

    /// 关闭当前或已附加的 pane。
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

    /// 重命名当前或已附加的 pane。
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

    /// 获取当前已附加的 pane ID。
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
