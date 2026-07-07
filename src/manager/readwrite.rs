use std::{fs, path::PathBuf};

use anyhow::Context;
use chrono::Local;

use crate::{manager::ActionReplyMode, zellij_ipc};

use super::ZellijSessionManager;

/// 打印输出的范围
#[derive(Debug, Copy, Clone)]
pub enum DumpRange {
    /// 某个 pane 当前可见的内容区域
    Viewport {
        /// full 为 true 时打印全部内容
        full: bool,
    },
    /// 倒数 n 行内容
    Last(usize),
    /// 从 begin 到 end 行内容
    Range { begin: usize, end: usize },
}

/// 实现输入输出函数
impl ZellijSessionManager {
    fn dump_screen_lines(
        &self,
        include_scrollback: bool,
    ) -> anyhow::Result<(Vec<String>, Option<PathBuf>)> {
        let err_context = || "Failed to dump screen";

        let (dump_file_path, do_remove) = match self.dump_screen_dir {
            Some(ref path) => {
                let current_time = Local::now().format("%Y-%m-%d-%H-%M-%S").to_string();
                (
                    PathBuf::from(path).join(format!("zellij-dump-{}.txt", current_time)),
                    false,
                )
            }
            None => (
                std::env::temp_dir().join(format!("zellij-dump-{}.txt", std::process::id())),
                true,
            ),
        };

        let dump_action = vec![zellij_ipc::dump_screen_action(
            Some(dump_file_path.clone()),
            include_scrollback,
            None,
            false,
        )];
        if self.has_active_ui_clients() {
            self.send_action(dump_action, ActionReplyMode::UnblockOrLog, None)
                .with_context(err_context)?;
        } else {
            self.send_action_as_ui_client(
                dump_action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )
            .with_context(err_context)?;
        }

        let content = fs::read_to_string(&dump_file_path)
            .with_context(|| format!("Failed to read temp file: {:?}", dump_file_path))?;

        let all_lines: Vec<&str> = content.lines().collect();
        let first_valid = all_lines.iter().position(|line| !line.trim().is_empty());
        let last_valid = all_lines.iter().rposition(|line| !line.trim().is_empty());

        let cleaned_lines = match (first_valid, last_valid) {
            (Some(start), Some(end)) => &all_lines[start..=end],
            _ => &[] as &[&str],
        };

        let cleaned_vec: Vec<String> = cleaned_lines.iter().map(|&line| line.to_string()).collect();

        if do_remove {
            let _ = fs::remove_file(&dump_file_path);
            Ok((cleaned_vec, None))
        } else {
            Ok((cleaned_vec, Some(dump_file_path)))
        }
    }

    pub fn dump_screen(
        &self,
        include_scrollback: bool,
    ) -> anyhow::Result<(String, Option<PathBuf>)> {
        let err_context = || "Failed to dump screen";

        let (dump_file_path, do_remove) = match self.dump_screen_dir {
            Some(ref path) => {
                let current_time = Local::now().format("%Y-%m-%d-%H-%M-%S").to_string();
                (
                    PathBuf::from(path).join(format!("zellij-dump-{}.txt", current_time)),
                    false,
                )
            }
            None => (
                std::env::temp_dir().join(format!("zellij-dump-{}.txt", std::process::id())),
                true,
            ),
        };

        let dump_action = vec![zellij_ipc::dump_screen_action(
            Some(dump_file_path.clone()),
            include_scrollback,
            None,
            false,
        )];
        if self.has_active_ui_clients() {
            self.send_action(dump_action, ActionReplyMode::UnblockOrLog, None)
                .with_context(err_context)?;
        } else {
            self.send_action_as_ui_client(
                dump_action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )
            .with_context(err_context)?;
        }

        let content = fs::read_to_string(&dump_file_path)
            .with_context(|| format!("Failed to read temp file: {:?}", dump_file_path))?;

        let all_lines: Vec<&str> = content.lines().collect();
        let first_valid = all_lines.iter().position(|line| !line.trim().is_empty());
        let last_valid = all_lines.iter().rposition(|line| !line.trim().is_empty());

        let cleaned_lines = match (first_valid, last_valid) {
            (Some(start), Some(end)) => &all_lines[start..=end],
            _ => &[] as &[&str],
        };

        let cleaned_vec: Vec<String> = cleaned_lines.iter().map(|&line| line.to_string()).collect();

        if do_remove {
            let _ = fs::remove_file(&dump_file_path);
            Ok((cleaned_vec.join("\n"), None))
        } else {
            Ok((cleaned_vec.join("\n"), Some(dump_file_path)))
        }
    }
}
