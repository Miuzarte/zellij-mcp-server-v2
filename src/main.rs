use clap::Parser;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod env;
mod interactive;
mod manager;
mod zellij_ipc;

use interactive::InteractiveCli;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let cli = cli::Cli::parse();

    tracing::debug!("{:#?}", &cli);

    let config = config::ResolvedConfig::from_cli(&cli);

    tracing::debug!("{:#?}", &config);

    match cli.command {
        cli::Command::Cli => {
            let mut interactive_cli =
                InteractiveCli::new(&config).expect("Failed to initialize CLI");
            if let Err(e) = interactive_cli.run() {
                eprintln!("CLI error: {}", e);
                std::process::exit(1);
            }
        }
        cli::Command::Mcp { transport } => {}
    }
}
