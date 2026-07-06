use std::path::PathBuf;

use anyhow::{Context, Ok};
use clap::{Parser, Subcommand};
use colored::Colorize;

use crate::{
    config::ZellijConfig, interactive::command::ReplCommand::ListTab, manager::ZellijSessionManager,
};

#[derive(Parser, Debug)]
#[command(multicall = true)]
pub enum ReplCommand {
    /// 显示当前活跃的所有 Session
    #[command(alias = "ls")]
    ListSession,

    /// 显示当前 Session 下所有 Tab
    #[command(alias = "lt")]
    ListTab,
}

pub struct CommandExecutor;
impl CommandExecutor {
    /// 执行命令，返回值代表是否需要退出
    pub fn execute(
        command: ReplCommand,
        config: &ZellijConfig,
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        match command {
            ReplCommand::ListSession => {
                let sessions = config.list_sessions()?;

                if sessions.is_empty() {
                    eprintln!("  {}", "No active sessions found.".dimmed());
                } else {
                    let current_session_name =
                        manager.as_ref().map(|manager| manager.current_session());
                    for session in sessions {
                        if Some(session.as_str()) == current_session_name {
                            eprintln!("  {} {}", "→".green(), session.green().bold());
                        } else {
                            eprintln!("  - {}", session);
                        }
                    }
                }

                Ok(false)
            }
            ReplCommand::ListTab => Ok(false),
        }
    }
}
