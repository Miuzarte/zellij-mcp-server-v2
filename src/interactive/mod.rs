use std::{env, path::PathBuf};

use clap::Parser;
use colored::Colorize;
use rustyline::{DefaultEditor, error::ReadlineError};

use crate::{
    config::ZellijConfig,
    interactive::command::{CommandExecutor, ReplCommand},
    manager::ZellijSessionManager,
};

mod command;

/// 是否开启日志记录
/// 默认为 true，强制指定为 false 关闭日志
const HISTORY_ENV_VAR: &str = "ZELLIJ_MCP_HISTORY";

pub struct InteractiveCli {
    editor: DefaultEditor,
    /// 配置信息
    config: ZellijConfig,
    /// 当前活跃的 Zellij Session
    manager: Option<ZellijSessionManager>,
    /// 是否开启日志记录
    history_enabled: bool,
    /// 开启日志记录后的文件名称
    history_file: Option<PathBuf>,
}

impl InteractiveCli {
    pub fn new(config: ZellijConfig) -> anyhow::Result<Self> {
        let mut editor = DefaultEditor::new()?;

        let history_enabled = match env::var(HISTORY_ENV_VAR) {
            Ok(value) if value.eq_ignore_ascii_case("false") => false,
            Ok(value) if value.eq_ignore_ascii_case("true") => true,
            Ok(value) => {
                tracing::warn!(
                    "Ignoring invalid {} value '{}'; expected true or false",
                    HISTORY_ENV_VAR,
                    value
                );
                true
            }
            Err(env::VarError::NotPresent) => true,
            Err(env::VarError::NotUnicode(_)) => {
                tracing::warn!(
                    "Ignoring non-Unicode {} value; expected true or false",
                    HISTORY_ENV_VAR
                );
                true
            }
        };

        let history_file = if history_enabled {
            let state_home = env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .or_else(|| dirs::home_dir().map(|home| home.join(".local").join("state")))
                .ok_or_else(|| anyhow::anyhow!("could not determine state directory"))?;

            let history_file = state_home.join("zellij-mcp").join("history");
            Some(history_file)
        } else {
            None
        };

        if let Some(history_file) = history_file.as_ref() {
            if let Err(error) = editor.load_history(history_file) {
                tracing::debug!(
                    "Failed to load interactive CLI history from '{}': {}",
                    history_file.display(),
                    error
                );

                return Ok(Self {
                    editor,
                    config,
                    manager: None,
                    history_enabled: false,
                    history_file: None,
                });
            }
        }

        Ok(Self {
            editor,
            config,
            manager: None,
            history_enabled,
            history_file,
        })
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        self.show_banner();

        loop {
            let prompt = self.build_prompt();
            match self.editor.readline(&prompt) {
                Ok(line) => {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }

                    // 添加命令到日志中
                    if let Err(error) = self.editor.add_history_entry(line) {
                        tracing::debug!("Failed to add line to history: {}", error);
                    }

                    let args = match shlex::split(line) {
                        Some(args) => args,
                        None => {
                            eprintln!("{} Invalid quoting", "Error:".red().bold());
                            continue;
                        }
                    };

                    match ReplCommand::try_parse_from(args) {
                        Ok(command) => {
                            match CommandExecutor::execute(command, &self.config, &mut self.manager)
                            {
                                Ok(should_exit) => {
                                    if should_exit {
                                        break;
                                    }
                                }
                                Err(e) => eprintln!("{} {}", "Error:".red().bold(), e),
                            }
                        }
                        Err(err) => {
                            let _ = err.print();
                        }
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    // Ctrl+C
                    println!("{}", "(Ctrl+D to exit)".dimmed());
                }
                Err(ReadlineError::Eof) => {
                    // Ctrl+D
                    println!("{}", "Goodbye!".green());
                    break;
                }
                Err(err) => {
                    eprintln!("{} {:?}", "Error:".red().bold(), err);
                    break;
                }
            }
        }

        if self.history_enabled {
            if let Some(history_file) = self.history_file.as_ref() {
                if let Some(parent) = history_file.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                if let Err(error) = self.editor.save_history(history_file) {
                    tracing::debug!(
                        "Failed to save interactive CLI history to '{}': {}",
                        history_file.display(),
                        error
                    );
                }
            }
        }

        Ok(())
    }

    fn show_banner(&self) {
        eprintln!("{}", "=".repeat(60).dimmed());
        eprintln!(
            "{}",
            format!("Zellij MCP Interactive CLI v{}", env!("CARGO_PKG_VERSION"))
                .bold()
                .cyan()
        );
        eprintln!("{}", "=".repeat(60).dimmed());
        eprintln!(
            "Type {} for available commands, {} to quit",
            "'help'".cyan(),
            "'exit'".cyan()
        );
        eprintln!();
    }

    fn build_prompt(&self) -> String {
        // if let Some(session) = self.context.current_session_name() {
        //     format!("{} >>> ", format!("[{}]", session).green().bold())
        // } else {
        ">>> ".to_string()
        // }
    }
}
