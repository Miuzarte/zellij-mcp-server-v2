use clap::Parser;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod interactive;
mod manager;
mod mcp;
mod zellij_ipc;

use interactive::InteractiveCli;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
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
        cli::Command::Mcp { transport: _ } => {}
    }
}
