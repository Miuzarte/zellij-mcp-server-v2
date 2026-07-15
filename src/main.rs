use clap::Parser;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod manager;
mod mcp;
mod repl;
mod zellij_ipc;

use mcp::{run_mcp_http_server, run_mcp_stdio_server};
use repl::InteractiveCli;

fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();

    let log_level = match cli.verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };

    let log_filter = match std::env::var("RUST_LOG") {
        Ok(rust_log) => EnvFilter::try_new(rust_log)?,
        Err(std::env::VarError::NotPresent) => EnvFilter::try_new(log_level)?,
        Err(error) => return Err(error.into()),
    };

    tracing_subscriber::fmt()
        .with_env_filter(log_filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let config = config::ZellijConfig::from_cli(&cli);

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

    Ok(())
}
