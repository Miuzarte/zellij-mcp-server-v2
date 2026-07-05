use clap::Parser;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod interactive;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let cli = cli::Cli::parse();

    tracing::debug!("{:#?}", &cli);

    let config = config::ResolvedConfig::from_cli(&cli);

    tracing::debug!("{:#?}", &config);
}
