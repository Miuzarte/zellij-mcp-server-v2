use std::str::FromStr;

use kdl::KdlDocument;
use zellij_utils::data::ClientId;

use super::ZellijSessionManager;
use crate::{manager::ActionReplyMode, zellij_ipc};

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

    pub fn dump_layout(&self) -> anyhow::Result<String> {
        self.send_action(
            vec![zellij_ipc::dump_layout_action()],
            ActionReplyMode::LogOnly,
            None,
        )
    }

    /// 将 Zellij ListClients action 的输出返回为 `Vec<ClientId>`
    /// 输入格式：
    /// CLIENT_ID ZELLIJ_PANE_ID RUNNING_COMMAND
    /// 1         terminal_2     N/A
    /// 3         plugin_7       file:/path/to/plugin
    fn extract_client_ids_from_list_clients(output: &str) -> Vec<ClientId> {
        output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            // ListClients 的每行以 client id 开头，后面可能跟随面向人的描述文本。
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
            // 无持久 UI client 时缓存 tab 名称，后续临时 AttachClient 可定位到该 tab。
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

        // headless 模式下 DumpLayout 可能没有 focused tab，此时保留上一次缓存的 tab 提示。
        if let Some(name) = tab_name {
            self.current_tab_name = Some(name);
        }

        tracing::debug!("Refreshed current tab: {:?}", self.current_tab_name);

        Ok(self.current_tab_name.clone())
    }

    fn tab_position_from_names(tabs: &[String], tab_name: &str) -> Option<usize> {
        tabs.iter()
            .position(|name| name == tab_name)
            .map(|idx| idx + 1) // Zellij tab position 从 1 开始。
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

        // DumpLayout 中只有带 focus=true 的 tab 才代表当前焦点。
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

    pub fn close_tab(&mut self) -> anyhow::Result<()> {
        let action = vec![zellij_ipc::close_tab_action()];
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

        tracing::debug!("Closed current tab");

        let _ = self.refresh_current_tab();

        Ok(())
    }

    pub fn preferred_tab_position(&self) -> Option<usize> {
        let current = self.current_tab_name.as_deref()?;
        let tabs = self.list_tabs().ok()?;
        Self::tab_position_from_names(&tabs, current)
    }

    pub fn new_tab(&mut self, name: Option<String>) -> anyhow::Result<Option<String>> {
        let action = vec![zellij_ipc::new_tab_action(name.clone(), None)?];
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

        tracing::debug!("Created new tab: {:?}", name);

        self.refresh_current_tab()?;

        Ok(name)
    }

    /// Rename the current tab
    pub fn rename_tab(&mut self, new_name: String) -> anyhow::Result<()> {
        let action = zellij_ipc::rename_current_tab_actions(new_name.clone());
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

        self.current_tab_name = Some(new_name.clone());

        tracing::debug!("Renamed current tab to: {}", new_name);

        Ok(())
    }

    pub fn undo_rename_tab(&mut self) -> anyhow::Result<()> {
        let action = vec![zellij_ipc::undo_rename_tab_action()];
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

        self.refresh_current_tab()?;

        tracing::debug!("Restored current tab name");

        Ok(())
    }
}
