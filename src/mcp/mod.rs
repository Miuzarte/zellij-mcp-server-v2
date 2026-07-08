use std::sync::Arc;

use rmcp::{
    ServerHandler, ServiceExt,
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    transport::stdio,
};

use crate::config::ZellijConfig;

#[derive(Clone)]
pub struct ZellijMcpServer {
    config: Arc<ZellijConfig>,
}

impl ZellijMcpServer {
    pub fn new(config: ZellijConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }
}

impl ServerHandler for ZellijMcpServer {
    fn get_info(&self) -> ServerInfo {
        let instructions = format!(
            "Zellij MCP stdio server framework. zellij path: {}. socket dir: {}. Tools are not registered yet.",
            self.config.zellij_bin_path.display(),
            self.config.zellij_socket_dir.display()
        );
        let server_info = Implementation::new("zellij-mcp", env!("CARGO_PKG_VERSION"));

        ServerInfo::new(ServerCapabilities::builder().build())
            .with_protocol_version(ProtocolVersion::V_2024_11_05)
            .with_server_info(server_info)
            .with_instructions(instructions)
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
