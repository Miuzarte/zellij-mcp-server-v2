use clap::{ArgGroup, Parser};
use colored::Colorize;

use crate::{
    config::ZellijConfig,
    manager::{DumpRange, ZellijSessionManager},
};

mod pane;
mod readwrite;
mod session;
mod tab;

#[derive(Parser, Debug)]
#[command(multicall = true)]
pub enum ReplCommand {
    /// 附加到某个 Session 上
    #[command(alias = "as")]
    AttachSession {
        /// 要附加的 Session 名称
        name: String,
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

    /// 显示屏幕的最后几行或连续的几行
    #[command(
        alias = "dl",
        group(
            ArgGroup::new("line_selection")
                .required(true)
                .args(["start", "last"])
        ))]
    DumpLines {
        #[command(flatten)]
        args: DumpLinesArgs,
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

    /// 创建新的 detached Session 并附加
    #[command(alias = "ns", name = "new-session")]
    NewSession {
        /// 要创建的 Session 名称
        name: String,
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

    /// 向当前 Pane 发送按键
    Send {
        /// 要发送的按键，例如 ctrl+c、enter、tab 或 f1
        #[arg(value_name = "KEY")]
        key: String,
    },

    /// 向当前 Pane 写入文本
    #[command(alias = "w")]
    Write {
        /// 不在结尾添加回车
        #[arg(short = 'n', long = "no-enter")]
        no_enter: bool,

        /// 要写入的文本，多个文本会依次执行
        #[arg(required = true)]
        texts: Vec<String>,
    },

    /// 显示当前 layout
    #[command(alias = "layout", name = "show-layout")]
    ShowLayout,

    /// 显示当前 CLI 状态
    Status,

    /// 退出交互式 Shell
    #[command(alias = "q", alias = "quit")]
    Exit,
}

#[derive(clap::Args, Debug)]
pub struct DumpLinesArgs {
    /// 起始行号
    #[arg(long, requires = "end", conflicts_with = "last")]
    start: Option<usize>,

    /// 结束行号
    #[arg(long, requires = "start", conflicts_with = "last")]
    end: Option<usize>,

    /// 显示最后几行
    #[arg(short, long, conflicts_with_all = ["start", "end"])]
    last: Option<usize>,
}

impl DumpLinesArgs {
    fn into_range(self) -> DumpRange {
        match (self.start, self.end, self.last) {
            (Some(start), Some(end), None) => DumpRange::Range { start, end },
            (None, None, Some(last)) => DumpRange::Last(last),
            _ => unreachable!("clap validates DumpLines arguments"),
        }
    }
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
            ReplCommand::AttachSession { name } => Self::attach_session(config, manager, name),
            ReplCommand::AttachTab { tab_name } => Self::attach_tab(manager, tab_name),
            ReplCommand::AttachPane { pane_id } => Self::attach_pane(manager, pane_id),
            ReplCommand::CloseTab => Self::close_tab(manager),
            ReplCommand::ClosePane => Self::close_pane(manager),
            ReplCommand::DetachPane => Self::detach_pane(manager),
            ReplCommand::DetachSession => Self::detach_session(manager),
            ReplCommand::DumpScreen { full } => {
                Self::dump_screen(manager, DumpRange::Viewport(full))
            }
            ReplCommand::DumpLines { args } => Self::dump_screen(manager, args.into_range()),
            ReplCommand::ListSession => Self::list_session(config, manager),
            ReplCommand::ListPane => Self::list_pane(manager),
            ReplCommand::ListSessionPane => Self::list_session_pane(manager),
            ReplCommand::ListTab => Self::list_tab(manager),
            ReplCommand::ListTabPane => Self::list_tab_pane(manager),
            ReplCommand::NewTab { name } => Self::new_tab(manager, name),
            ReplCommand::NewSession { name } => Self::new_session(config, manager, name),
            ReplCommand::RenameSession { name } => Self::rename_session(manager, name),
            ReplCommand::RenamePane { name } => Self::rename_pane(manager, name),
            ReplCommand::RenameTab { name } => Self::rename_tab(manager, name),
            ReplCommand::Send { key } => Self::send_key_to_tab(manager, key),
            ReplCommand::Write { no_enter, texts } => {
                if texts.len() > 1 {
                    Self::write_multiple_to_tab(manager, texts)
                } else {
                    let Some(text) = texts.into_iter().next() else {
                        unreachable!("clap validates Write arguments");
                    };
                    Self::write_to_tab(manager, text, !no_enter)
                }
            }
            ReplCommand::ShowLayout => Self::show_layout(manager),
            ReplCommand::Status => Self::show_status(config, manager),
            ReplCommand::Exit => {
                eprintln!("{}", "Goodbye!".green());
                Ok(true)
            }
        }
    }
}
