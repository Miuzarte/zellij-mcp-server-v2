use anyhow::{Context, Ok};
use clap::Parser;
use colored::Colorize;

use crate::{config::ZellijConfig, manager::ZellijSessionManager};

#[derive(Parser, Debug)]
#[command(multicall = true)]
pub enum ReplCommand {
    /// 附加到某个 Session 上
    #[command(alias = "as")]
    AttachSession {
        /// 要附加的 Session 名称
        session_name: String,
    },

    /// 附加到某个 Tab 上
    #[command(alias = "at")]
    AttachTab {
        /// 要附加的 Tab 名称
        tab_name: String,
    },

    /// 附加到某个 Pane 上
    #[command(alias = "ap")]
    AttachPane {
        /// 要附加的 Pane ID，例如 terminal_1、plugin_2 或 3
        pane_id: String,
    },

    /// 关闭当前 Tab
    #[command(alias = "ct")]
    CloseTab,

    /// 关闭当前 Pane
    #[command(alias = "cp")]
    ClosePane,

    /// 从当前 Pane 分离
    #[command(alias = "dp")]
    DetachPane,

    /// 从当前 Session 分离
    #[command(alias = "dss")]
    DetachSession,

    /// 显示当前屏幕内容
    #[command(alias = "ds")]
    DumpScreen {
        /// 是否显示包含历史的全部内容，默认为 false
        #[arg(short, long, default_value_t = false)]
        full: bool,
    },

    /// 显示当前活跃的所有 Session
    #[command(alias = "ls")]
    ListSession,

    /// 显示当前 Tab 下所有 Pane
    #[command(alias = "lp")]
    ListPane,

    /// 显示当前 Session 下所有 Pane
    #[command(alias = "lsp")]
    ListSessionPane,

    /// 显示当前 Session 下所有 Tab
    #[command(alias = "lt")]
    ListTab,

    /// 显示当前 Tab 下所有 Pane
    #[command(alias = "ltp")]
    ListTabPane,

    /// 创建新的 Tab
    #[command(alias = "nt")]
    NewTab {
        /// 创建的 Tab 名称，可选
        name: Option<String>,
    },

    /// 重命名当前 Session
    #[command(alias = "rs")]
    RenameSession {
        /// Session 的新名称
        name: String,
    },

    /// 重命名当前 Pane
    #[command(alias = "rp")]
    RenamePane {
        /// Pane 的新名称
        name: String,
    },

    /// 重命名当前 Tab
    #[command(alias = "rt")]
    RenameTab {
        /// Tab 的新名称
        name: String,
    },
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
            ReplCommand::AttachSession { session_name } => {
                let socket_path = config.session_socket_path(&session_name)?;
                *manager = Some(ZellijSessionManager::new(session_name, socket_path)?);

                Ok(false)
            }
            ReplCommand::AttachTab { tab_name } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;

                manager.switch_to_tab(tab_name)?;

                Ok(false)
            }
            ReplCommand::AttachPane { pane_id } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;

                manager.attach_pane(pane_id)?;

                Ok(false)
            }
            ReplCommand::CloseTab => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.close_tab()?;
                Ok(false)
            }
            ReplCommand::ClosePane => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.close_pane()?;
                Ok(false)
            }
            ReplCommand::DetachPane => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.detach_pane();
                Ok(false)
            }
            ReplCommand::DetachSession => {
                *manager = None;
                Ok(false)
            }
            ReplCommand::DumpScreen { full } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                let (content, path) = manager.dump_screen(full)?;
                match path {
                    Some(ref file_path) => {
                        eprintln!(
                            "{}",
                            format!("✓ Dumped screen viewpoint to: {}", file_path.display())
                                .green()
                        );
                    }
                    None => {
                        println!("{}", content);
                    }
                }
                Ok(false)
            }
            ReplCommand::ListSession => {
                let sessions = config.list_sessions()?;

                if sessions.is_empty() {
                    println!("  {}", "No active sessions found.".dimmed());
                } else {
                    let current_session_name =
                        manager.as_ref().map(|manager| manager.current_session());
                    for session in sessions {
                        if Some(session.as_str()) == current_session_name {
                            println!("  {} {}", "→".green(), session.green().bold());
                        } else {
                            println!("  - {}", session);
                        }
                    }
                }

                Ok(false)
            }
            ReplCommand::ListPane => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;

                let panes = manager.list_panes()?;
                if panes.trim().is_empty() {
                    println!("  {}", "No panes found.".dimmed());
                } else {
                    let current_pane_id = manager.current_pane_id();
                    for line in panes.lines() {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }

                        if current_pane_id
                            .map(|pane_id| trimmed.starts_with(&pane_id.to_string()))
                            .unwrap_or(false)
                        {
                            println!("  {} {}", "→".green(), line.green().bold());
                        } else {
                            println!("  {}", line);
                        }
                    }
                }
                Ok(false)
            }
            ReplCommand::ListSessionPane => {
                let manager = manager
                    .as_ref()
                    .context("No session attached. Use attach <session> first")?;

                let panes = manager.list_session_panes()?;
                if panes.trim().is_empty() {
                    println!("  {}", "No panes found.".dimmed());
                } else {
                    let current_pane_id = manager.current_pane_id();
                    for line in panes.lines() {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }

                        if current_pane_id
                            .map(|pane_id| trimmed.contains(&pane_id.to_string()))
                            .unwrap_or(false)
                        {
                            println!("  {} {}", "→".green(), line.green().bold());
                        } else {
                            println!("  {}", line);
                        }
                    }
                }
                Ok(false)
            }
            ReplCommand::ListTab => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;

                let tabs = manager.list_tabs()?;

                if tabs.is_empty() {
                    println!("  {}", "No active sessions found.".dimmed());
                } else {
                    let current_tab_name = manager.current_tab_name();
                    for tab in tabs {
                        if Some(tab.as_str()) == current_tab_name {
                            println!("  {} {}", "→".green(), tab.green().bold());
                        } else {
                            println!("  - {}", tab);
                        }
                    }
                }
                Ok(false)
            }
            ReplCommand::ListTabPane => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;

                let panes = manager.list_tab_panes()?;
                if panes.trim().is_empty() {
                    println!("  {}", "No panes found.".dimmed());
                } else {
                    let current_pane_id = manager.current_pane_id();
                    for line in panes.lines() {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }

                        if current_pane_id
                            .map(|pane_id| trimmed.starts_with(&pane_id.to_string()))
                            .unwrap_or(false)
                        {
                            println!("  {} {}", "→".green(), line.green().bold());
                        } else {
                            println!("  {}", line);
                        }
                    }
                }
                Ok(false)
            }
            ReplCommand::NewTab { name } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.new_tab(name)?;
                Ok(false)
            }
            ReplCommand::RenameSession { name } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.rename_session(name)?;
                Ok(false)
            }
            ReplCommand::RenamePane { name } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.rename_pane(name)?;
                Ok(false)
            }
            ReplCommand::RenameTab { name } => {
                let manager = manager
                    .as_mut()
                    .context("No session attached. Use attach <session> first")?;
                manager.rename_tab(name)?;
                Ok(false)
            }
        }
    }
}
