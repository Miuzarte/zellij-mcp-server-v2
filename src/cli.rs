use clap::{Args, Parser, Subcommand};

/// Zellij MCP Server written by Rust
#[derive(Parser, Debug)]
#[command(author, version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// 使用交互式 Shell 调试 Zellij
    #[command(name = "cli")]
    Cli,

    /// 运行 MCP 服务器
    #[command(name = "mcp")]
    Mcp {
        #[command(subcommand)]
        transport: McpTransport,
    },
}

#[derive(Subcommand, Debug)]
pub enum McpTransport {
    /// Run MCP over stdio
    #[command(name = "stdio")]
    Stdio,

    /// Run MCP over streamable HTTP
    #[command(name = "http")]
    Http(HttpArgs),
}

#[derive(Args, Debug)]
pub struct HttpArgs {
    /// Bind address
    #[arg(short, long, value_name = "ADDR", default_value = "127.0.0.1:3000")]
    pub bind_address: String,
}
