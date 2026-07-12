use anyhow::Context;
use colored::Colorize;

use super::CommandExecutor;
use crate::manager::{DumpRange, ZellijSessionManager};

impl CommandExecutor {
    pub(super) fn write_to_tab(
        manager: &mut Option<ZellijSessionManager>,
        text: String,
        add_newline: bool,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let content = manager.write_text(&text, add_newline)?;
        println!("{}", content);

        Ok(false)
    }

    pub(super) fn write_multiple_to_tab(
        manager: &mut Option<ZellijSessionManager>,
        texts: Vec<String>,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let content = manager.write_multiple(&texts)?;
        println!("{}", content);

        Ok(false)
    }

    pub(super) fn send_key_to_tab(
        manager: &mut Option<ZellijSessionManager>,
        key: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let key_name = manager.send_key_string(&key)?;
        println!("{}", format!("✓ Sent {} to current pane", key_name).green());

        Ok(false)
    }

    pub(super) fn dump_screen(
        manager: &mut Option<ZellijSessionManager>,
        range: DumpRange,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let (content, path) = manager.dump_screen(range)?;

        match path {
            Some(ref file_path) => {
                eprintln!(
                    "{}",
                    format!("✓ Dumped screen to: {}", file_path.display()).green()
                );
            }
            None => {
                println!("{}", content);
            }
        }

        Ok(false)
    }
}
