use std::sync::Arc;

use axum::{Json, Router, routing::get};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::tool::ToolRouter,
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    tool_handler,
    transport::{
        stdio,
        streamable_http_server::{
            StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
        },
    },
};
use serde_json::json;
use tokio::sync::Mutex as AsyncMutex;
use tokio_util::sync::CancellationToken;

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
            .with_instructions(include_str!("mcp/instructions.md").to_string())
    }
}

pub async fn run_mcp_stdio_server(config: ZellijConfig) -> anyhow::Result<()> {
    tracing::info!(transport = "stdio", "Starting Zellij MCP server");

    let service = ZellijMcpServer::new(config)
        .serve(stdio())
        .await
        .inspect_err(|error| {
            tracing::error!("MCP stdio serving error: {:?}", error);
        })?;

    service.waiting().await?;

    Ok(())
}

pub async fn run_mcp_http_server(bind_address: String, config: ZellijConfig) -> anyhow::Result<()> {
    tracing::info!(
        transport = "streamable-http",
        bind_address,
        "Starting Zellij MCP server"
    );

    let cancellation_token = CancellationToken::new();
    let service = StreamableHttpService::new(
        move || Ok(ZellijMcpServer::new(config.clone())),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default()
            .with_cancellation_token(cancellation_token.child_token()),
    );
    let health_check = get(|| async {
        Json(json!({
            "status": "ok",
            "service": "zellij-mcp",
            "version": env!("CARGO_PKG_VERSION"),
        }))
    });
    let router = Router::new()
        .route("/health", health_check)
        .nest_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;
    let local_address = listener.local_addr()?;
    let mcp_endpoint = format!("http://{local_address}/mcp");
    let health_endpoint = format!("http://{local_address}/health");

    eprintln!("MCP HTTP endpoint: {}", mcp_endpoint);
    eprintln!("Health check endpoint: {}", health_endpoint);
    tracing::info!(endpoint = %mcp_endpoint, "MCP HTTP endpoint is available");
    tracing::info!(endpoint = %health_endpoint, "MCP HTTP health check is available");

    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            match tokio::signal::ctrl_c().await {
                Ok(()) => tracing::info!("Received shutdown signal"),
                Err(error) => tracing::warn!("Failed to listen for shutdown signal: {}", error),
            }
            cancellation_token.cancel();
        })
        .await?;

    tracing::info!("Zellij MCP HTTP server stopped");

    Ok(())
}
