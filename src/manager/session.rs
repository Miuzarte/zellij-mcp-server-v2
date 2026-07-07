use std::path::Path;

use anyhow::Context;

use super::{ActionReplyMode, ZellijSessionManager};

use crate::zellij_ipc;

impl ZellijSessionManager {
    pub fn rename_session(&mut self, new_name: String) -> anyhow::Result<()> {
        zellij_utils::sessions::validate_session_name(&new_name)
            .map_err(|error| anyhow::anyhow!(error))?;

        if self.session_name == new_name {
            return Ok(());
        }

        let socket_dir = self
            .socket_path
            .parent()
            .map(Path::to_path_buf)
            .context("Session socket has no parent directory")?;

        self.send_action(
            vec![zellij_ipc::rename_session_action(new_name.clone())],
            ActionReplyMode::UnblockOrLog,
            None,
        )?;

        self.session_name = new_name.clone();
        self.socket_path = socket_dir.join(new_name);

        tracing::debug!("Renamed session to: {}", self.session_name);

        Ok(())
    }
}
