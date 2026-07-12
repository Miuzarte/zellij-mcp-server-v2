use anyhow::Context;
use colored::Colorize;

use super::CommandExecutor;
use crate::manager::ZellijSessionManager;

impl CommandExecutor {
    pub(super) fn show_layout(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
        let manager = manager
            .as_ref()
            .context("No session attached. Use attach <session> first")?;

        let layout = manager.dump_layout()?;

        println!("{}", "Layout:".bold());
        println!("{}", layout);

        Ok(false)
    }

    pub(super) fn attach_tab(
        manager: &mut Option<ZellijSessionManager>,
        tab_name: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        manager.switch_to_tab(tab_name)?;

        Ok(false)
    }

    pub(super) fn close_tab(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.close_tab()?;
        Ok(false)
    }

    pub(super) fn list_tab(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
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

    pub(super) fn new_tab(
        manager: &mut Option<ZellijSessionManager>,
        tab_name: Option<String>,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.new_tab(tab_name)?;
        Ok(false)
    }

    pub(super) fn rename_tab(
        manager: &mut Option<ZellijSessionManager>,
        tab_name: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.rename_tab(tab_name)?;
        Ok(false)
    }
}
