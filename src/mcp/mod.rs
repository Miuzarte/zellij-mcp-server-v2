use std::sync::Arc;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::tool::ToolRouter,
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    tool_handler,
    transport::stdio,
};
use tokio::sync::Mutex as AsyncMutex;

use crate::config::ZellijConfig;

pub mod manager;
pub mod tools;

use manager::McpSessionManager;

#[derive(Clone)]
pub struct ZellijMcpServer {
    pub manager: McpSessionManager,
    pub operation_lock: Arc<AsyncMutex<()>>,
    tool_router: ToolRouter<Self>,
}

impl ZellijMcpServer {
    pub fn new(config: ZellijConfig) -> Self {
        let tool_router = ToolRouter::new()
            + tools::session::tool_router()
            + tools::tab::tool_router()
            + tools::pane::tool_router()
            + tools::readwrite::tool_router();

        Self {
            manager: McpSessionManager::new(config),
            operation_lock: Arc::new(AsyncMutex::new(())),
            tool_router,
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ZellijMcpServer {
    fn get_info(&self) -> ServerInfo {
        let server_info = Implementation::new("zellij-mcp", env!("CARGO_PKG_VERSION"));

        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2024_11_05)
            .with_server_info(server_info)
            .with_instructions(include_str!("instructions.md").to_string())
    }
}

pub async fn run_mcp_server(bind_address: String, config: ZellijConfig) -> anyhow::Result<()> {
    tracing::info!(
        transport = "stdio",
        bind_address,
        "Starting Zellij MCP server"
    );

    let service = ZellijMcpServer::new(config)
        .serve(stdio())
        .await
        .inspect_err(|error| {
            tracing::error!("MCP stdio serving error: {:?}", error);
        })?;

    service.waiting().await?;

    Ok(())
}
