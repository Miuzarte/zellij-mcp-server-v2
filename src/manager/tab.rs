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
}
