use std::str::FromStr;

use kdl::KdlDocument;
use zellij_utils::data::ClientId;

use crate::manager::ActionReplyMode;
use crate::zellij_ipc;

use super::ZellijSessionManager;

impl ZellijSessionManager {
    pub fn current_tab_name(&self) -> Option<&str> {
        self.current_tab_name.as_deref()
    }

    pub fn list_tabs(&self) -> anyhow::Result<Vec<String>> {
        let tab_names_str = self.send_action(
            vec![zellij_ipc::query_tab_names_action()],
            ActionReplyMode::LogOnly,
            None,
        )?;
        let tab_names: Vec<String> = tab_names_str
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(tab_names)
    }

    fn extract_client_ids_from_list_clients(output: &str) -> Vec<ClientId> {
        output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|line| line.split_whitespace().next())
            .filter_map(|client_id| client_id.parse::<ClientId>().ok())
            .collect()
    }

    fn list_client_ids(&self) -> anyhow::Result<Vec<ClientId>> {
        let clients_str = self.send_action(
            vec![zellij_ipc::list_clients_action()],
            ActionReplyMode::LogOnly,
            None,
        )?;
        Ok(Self::extract_client_ids_from_list_clients(&clients_str))
    }

    pub fn switch_to_tab(&mut self, tab_name: String) -> anyhow::Result<()> {
        let tabs = self.list_tabs()?;
        if !tabs.iter().any(|name| name == &tab_name) {
            anyhow::bail!(
                "Tab '{}' not found. Available tabs: {}",
                tab_name,
                tabs.join(", ")
            );
        }

        let switch_action = vec![zellij_ipc::go_to_tab_name_action(tab_name.clone(), false)];
        if self.has_active_ui_clients() {
            self.send_action(switch_action, ActionReplyMode::UnblockOrLog, None)?;
            let current = self.refresh_current_tab()?;
            if current.as_deref() != Some(tab_name.as_str()) {
                let current = current.unwrap_or_else(|| "<none>".to_string());
                anyhow::bail!(
                    "Switch command was sent, but focused tab is '{}' instead of '{}'",
                    current,
                    tab_name
                );
            }
        } else {
            // In headless mode there is no persistent active client; keep an internal tab hint
            // so subsequent write/dump operations can focus this tab on attach.
            let tab_position_to_focus = Self::tab_position_from_names(&tabs, &tab_name);
            self.send_action_as_ui_client(
                switch_action,
                ActionReplyMode::UnblockOrLog,
                None,
                tab_position_to_focus,
            )?;
            self.current_tab_name = Some(tab_name.clone());
        }

        tracing::debug!("Switched to tab: {}", tab_name);

        Ok(())
    }

    pub(crate) fn has_active_ui_clients(&self) -> bool {
        match self.list_client_ids() {
            Ok(client_ids) => !client_ids.is_empty(),
            Err(e) => {
                tracing::warn!("Failed to detect connected clients from ListClients: {}", e);
                false
            }
        }
    }

    pub fn refresh_current_tab(&mut self) -> anyhow::Result<Option<String>> {
        let layout = self.send_action(
            vec![zellij_ipc::dump_layout_action()],
            ActionReplyMode::LogOnly,
            None,
        )?;
        let tab_name = Self::extract_focused_tab_kdl(&layout)?;

        // In headless mode, DumpLayout can omit focused tab. Keep the previous
        // cached hint so subsequent UI-client attach can still target the tab.
        if let Some(name) = tab_name {
            self.current_tab_name = Some(name);
        }

        tracing::debug!("Refreshed current tab: {:?}", self.current_tab_name);

        Ok(self.current_tab_name.clone())
    }

    fn tab_position_from_names(tabs: &[String], tab_name: &str) -> Option<usize> {
        tabs.iter()
            .position(|name| name == tab_name)
            .map(|idx| idx + 1) // zellij tab positions are 1-based
    }

    fn extract_focused_tab_kdl(layout: &str) -> anyhow::Result<Option<String>> {
        let document = KdlDocument::from_str(layout)
            .map_err(|e| anyhow::anyhow!("Failed to parse KDL layout: {}", e))?;

        let layout_node = document
            .get("layout")
            .ok_or_else(|| anyhow::anyhow!("No 'layout' node found in KDL document"))?;

        let Some(children) = layout_node.children() else {
            return Ok(None);
        };

        for node in children.nodes() {
            if node.name().value() != "tab" {
                continue;
            }

            if node.get("focus").and_then(|f| f.value().as_bool()) != Some(true) {
                continue;
            }

            if let Some(name) = node.get("name").and_then(|n| n.value().as_string()) {
                return Ok(Some(name.to_string()));
            }
        }

        Ok(None)
    }
}
