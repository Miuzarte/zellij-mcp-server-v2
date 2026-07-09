use clap::Parser;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod interactive;
mod manager;
mod mcp;
mod zellij_ipc;

use interactive::InteractiveCli;
use mcp::{run_mcp_http_server, run_mcp_stdio_server};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    let cli = cli::Cli::parse();

    tracing::debug!("{:#?}", &cli);

    let config = config::ZellijConfig::from_cli(&cli);

    tracing::debug!("{:#?}", &config);

    match cli.command {
        cli::Command::Cli => {
            let mut interactive_cli = match InteractiveCli::new(config) {
                Ok(interactive_cli) => interactive_cli,
                Err(error) => {
                    eprintln!("Failed to initialize CLI: {}", error);
                    std::process::exit(1);
                }
            };
            if let Err(e) = interactive_cli.run() {
                eprintln!("CLI error: {}", e);
                std::process::exit(1);
            }
        }
        cli::Command::Mcp {
            transport: cli::McpTransport::Stdio,
        } => {
            let runtime = match tokio::runtime::Runtime::new() {
                Ok(runtime) => runtime,
                Err(error) => {
                    eprintln!("Failed to initialize Tokio runtime: {}", error);
                    std::process::exit(1);
                }
            };

            if let Err(error) = runtime.block_on(run_mcp_stdio_server(config)) {
                eprintln!("MCP server error: {}", error);
                std::process::exit(1);
            }
        }
        cli::Command::Mcp {
            transport: cli::McpTransport::Http(args),
        } => {
            let runtime = match tokio::runtime::Runtime::new() {
                Ok(runtime) => runtime,
                Err(error) => {
                    eprintln!("Failed to initialize Tokio runtime: {}", error);
                    std::process::exit(1);
                }
            };

            if let Err(error) = runtime.block_on(run_mcp_http_server(args.bind_address, config)) {
                eprintln!("MCP server error: {}", error);
                std::process::exit(1);
            }
        }
    }
}
