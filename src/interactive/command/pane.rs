use anyhow::Context;
use colored::Colorize;

use super::CommandExecutor;
use crate::manager::ZellijSessionManager;

impl CommandExecutor {
    pub(super) fn attach_pane(
        manager: &mut Option<ZellijSessionManager>,
        pane_id: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        manager.attach_pane(pane_id)?;

        Ok(false)
    }

    pub(super) fn close_pane(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.close_pane()?;
        Ok(false)
    }

    pub(super) fn detach_pane(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.detach_pane();
        Ok(false)
    }

    pub(super) fn list_pane(manager: &mut Option<ZellijSessionManager>) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let panes = manager.list_panes()?;
        Self::print_panes(
            panes,
            manager.current_pane_id().map(|pane_id| pane_id.to_string()),
            PaneMatchMode::StartsWith,
        );
        Ok(false)
    }

    pub(super) fn list_session_pane(
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_ref()
            .context("No session attached. Use attach <session> first")?;

        let panes = manager.list_session_panes()?;
        Self::print_panes(
            panes,
            manager.current_pane_id().map(|pane_id| pane_id.to_string()),
            PaneMatchMode::Contains,
        );
        Ok(false)
    }

    pub(super) fn list_tab_pane(
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;

        let panes = manager.list_tab_panes()?;
        Self::print_panes(
            panes,
            manager.current_pane_id().map(|pane_id| pane_id.to_string()),
            PaneMatchMode::StartsWith,
        );
        Ok(false)
    }

    pub(super) fn rename_pane(
        manager: &mut Option<ZellijSessionManager>,
        pane_name: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.rename_pane(pane_name)?;
        Ok(false)
    }

    fn print_panes(panes: String, current_pane_id: Option<String>, match_mode: PaneMatchMode) {
        if panes.trim().is_empty() {
            println!("  {}", "No panes found.".dimmed());
            return;
        }

        for line in panes.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            if current_pane_id
                .as_deref()
                .map(|pane_id| match_mode.matches(trimmed, pane_id))
                .unwrap_or(false)
            {
                println!("  {} {}", "→".green(), line.green().bold());
            } else {
                println!("  {}", line);
            }
        }
    }
}

enum PaneMatchMode {
    StartsWith,
    Contains,
}

impl PaneMatchMode {
    fn matches(&self, line: &str, pane_id: &str) -> bool {
        match self {
            Self::StartsWith => line.starts_with(pane_id),
            Self::Contains => line.contains(pane_id),
        }
    }
}
