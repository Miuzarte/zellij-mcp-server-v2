use std::str::FromStr;

use anyhow::Context;
use zellij_utils::data::{PaneId, PaneInfo, PaneListEntry};

use super::{ActionReplyMode, ZellijSessionManager};
use crate::zellij_ipc;

impl ZellijSessionManager {
    pub fn current_pane_id(&self) -> Option<PaneId> {
        self.current_pane_id
    }

    pub fn list_panes(&mut self) -> anyhow::Result<String> {
        self.list_tab_panes()
    }

    pub fn list_session_panes(&self) -> anyhow::Result<String> {
        let panes = self.list_pane_entries()?;
        Ok(Self::format_pane_table(&panes, true))
    }

    pub fn list_tab_panes(&mut self) -> anyhow::Result<String> {
        let current_tab_name = self
            .refresh_current_tab()?
            .context("No tab attached. Use attach-tab <tab> first")?;
        let panes = self.list_pane_entries()?;
        let panes: Vec<PaneListEntry> = panes
            .into_iter()
            .filter(|pane| pane.tab_name == current_tab_name)
            .collect();

        Ok(Self::format_pane_table(&panes, false))
    }

    fn list_pane_entries(&self) -> anyhow::Result<Vec<PaneListEntry>> {
        let panes_json = self.send_action(
            vec![zellij_ipc::list_panes_action()],
            ActionReplyMode::LogOnly,
            None,
        )?;

        serde_json::from_str(&panes_json)
            .map_err(|error| anyhow::anyhow!("Failed to parse pane list JSON: {}", error))
    }

    pub fn attach_pane(&mut self, pane_id: String) -> anyhow::Result<PaneId> {
        let pane_id = Self::parse_pane_id(&pane_id)?;
        let action = vec![zellij_ipc::focus_pane_action(pane_id)];

        if self.has_active_ui_clients() {
            self.send_action(action, ActionReplyMode::UnblockOrLog, None)?;
        } else {
            self.send_action_as_ui_client(
                action,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )?;
        }

        self.current_pane_id = Some(pane_id);
        tracing::debug!("Attached pane: {}", pane_id);

        Ok(pane_id)
    }

    pub fn close_pane(&mut self) -> anyhow::Result<()> {
        let pane_id = self.current_pane_id;
        self.send_pane_action(vec![zellij_ipc::close_pane_action(pane_id)])?;

        if pane_id.is_some() {
            self.current_pane_id = None;
        }

        tracing::debug!("Closed pane: {:?}", pane_id);

        Ok(())
    }

    pub fn detach_pane(&mut self) {
        self.current_pane_id = None;
        tracing::debug!("Detached pane");
    }

    pub fn rename_pane(&mut self, new_name: String) -> anyhow::Result<()> {
        let pane_id = self.current_pane_id;
        self.send_pane_action(vec![zellij_ipc::rename_pane_action(
            new_name.clone(),
            pane_id,
        )])?;

        tracing::debug!("Renamed pane {:?} to: {}", pane_id, new_name);

        Ok(())
    }

    fn send_pane_action(
        &self,
        actions: Vec<zellij_utils::input::actions::Action>,
    ) -> anyhow::Result<String> {
        if self.current_pane_id.is_some() || self.has_active_ui_clients() {
            self.send_action(actions, ActionReplyMode::UnblockOrLog, None)
        } else {
            self.send_action_as_ui_client(
                actions,
                ActionReplyMode::UnblockOrLog,
                None,
                self.preferred_tab_position(),
            )
        }
    }

    fn parse_pane_id(pane_id: &str) -> anyhow::Result<PaneId> {
        PaneId::from_str(pane_id).map_err(|_| {
            anyhow::anyhow!(
                "Malformed pane id: {}, expecting a bare integer, terminal_<id>, or plugin_<id>",
                pane_id
            )
        })
    }

    fn format_pane_table(panes: &[PaneListEntry], include_tab: bool) -> String {
        if panes.is_empty() {
            return String::new();
        }

        let mut lines = vec![Self::pane_table_header(include_tab)];
        for pane in panes {
            lines.push(Self::format_pane_row(pane, include_tab));
        }

        lines.join("\n")
    }

    fn pane_table_header(include_tab: bool) -> String {
        let mut columns = Vec::new();
        if include_tab {
            columns.extend(["TAB_ID", "TAB_POS", "TAB_NAME"]);
        }

        columns.extend([
            "PANE_ID", "TYPE", "TITLE", "COMMAND", "CWD", "FOCUSED", "FLOATING", "EXITED",
        ]);

        columns.join("  ")
    }

    fn format_pane_row(pane: &PaneListEntry, include_tab: bool) -> String {
        let pane_info = &pane.pane_info;
        let mut columns = Vec::new();
        if include_tab {
            columns.push(pane.tab_id.to_string());
            columns.push(pane.tab_position.to_string());
            columns.push(pane.tab_name.clone());
        }

        columns.extend([
            Self::format_pane_id(pane_info),
            Self::format_pane_type(pane_info).to_string(),
            pane_info.title.clone(),
            Self::pane_command(pane).to_string(),
            pane.pane_cwd.as_deref().unwrap_or("-").to_string(),
            pane_info.is_focused.to_string(),
            pane_info.is_floating.to_string(),
            pane_info.exited.to_string(),
        ]);

        columns.join("  ")
    }

    fn format_pane_id(pane_info: &PaneInfo) -> String {
        if pane_info.is_plugin {
            format!("plugin_{}", pane_info.id)
        } else {
            format!("terminal_{}", pane_info.id)
        }
    }

    fn format_pane_type(pane_info: &PaneInfo) -> &'static str {
        if pane_info.is_plugin {
            "plugin"
        } else {
            "terminal"
        }
    }

    fn pane_command(pane: &PaneListEntry) -> &str {
        pane.pane_command
            .as_deref()
            .or(pane.pane_info.terminal_command.as_deref())
            .or(pane.pane_info.plugin_url.as_deref())
            .unwrap_or("-")
    }
}
