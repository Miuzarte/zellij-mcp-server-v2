use anyhow::Context;
use colored::Colorize;

use super::CommandExecutor;
use crate::manager::{DumpRange, ZellijSessionManager};

impl CommandExecutor {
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
