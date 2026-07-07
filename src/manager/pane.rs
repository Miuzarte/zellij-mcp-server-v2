use std::str::FromStr;

use zellij_utils::data::PaneId;

use super::{ActionReplyMode, ZellijSessionManager};
use crate::zellij_ipc;

impl ZellijSessionManager {
    pub fn current_pane_id(&self) -> Option<PaneId> {
        self.current_pane_id
    }

    pub fn list_panes(&self) -> anyhow::Result<String> {
        self.send_action(
            vec![zellij_ipc::list_panes_action()],
            ActionReplyMode::LogOnly,
            None,
        )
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

    pub fn detach_pane(&mut self) {
        self.current_pane_id = None;
        tracing::debug!("Detached pane");
    }

    fn parse_pane_id(pane_id: &str) -> anyhow::Result<PaneId> {
        PaneId::from_str(pane_id).map_err(|_| {
            anyhow::anyhow!(
                "Malformed pane id: {}, expecting a bare integer, terminal_<id>, or plugin_<id>",
                pane_id
            )
        })
    }
}
