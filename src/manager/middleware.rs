use anyhow::Context;
use zellij_utils::{input::actions::Action, ipc::ServerToClientMsg};

use crate::zellij_ipc;

use super::{ActionReplyMode, ZellijSessionManager};

impl ZellijSessionManager {
    fn connect_ipc(&self) -> anyhow::Result<zellij_ipc::ZellijIpcConnection> {
        if !self.socket_path.exists() {
            anyhow::bail!(
                "Session '{}' socket does not exist: {:?}",
                self.session_name,
                self.socket_path
            );
        }

        let conn =
            zellij_ipc::ZellijIpcConnection::connect(&self.socket_path).with_context(|| {
                format!(
                    "Failed to connect to session '{}' at {:?}",
                    self.session_name, self.socket_path
                )
            })?;

        tracing::debug!(
            "Connected to session '{}' at {:?}",
            self.session_name,
            self.socket_path
        );

        Ok(conn)
    }

    pub(crate) fn send_action(
        &self,
        actions: Vec<Action>,
        reply_mode: ActionReplyMode,
        terminal_id: Option<u32>,
    ) -> anyhow::Result<String> {
        let mut conn = self.connect_ipc()?;

        let result = (|| {
            for action in actions {
                conn.send_client_msg(zellij_ipc::action_request(action, terminal_id, None, true))
                    .context("Failed to send action message")?;
            }

            Self::wait_action_result(&mut conn, reply_mode, "Action")
        })();

        let _ = conn.send_client_msg(zellij_ipc::client_exited_request());

        result
    }

    fn wait_action_result(
        conn: &mut zellij_ipc::ZellijIpcConnection,
        mode: ActionReplyMode,
        label: &str,
    ) -> anyhow::Result<String> {
        let mut output = String::new();
        loop {
            match conn.recv_server_msg()? {
                ServerToClientMsg::UnblockInputThread => {
                    if mode == ActionReplyMode::UnblockOrLog {
                        tracing::debug!("{label} completed on UnblockInputThread");
                        break;
                    } else {
                        tracing::debug!("{label} ignoring UnblockInputThread in LogOnly mode");
                    }
                }

                ServerToClientMsg::Log { lines } => {
                    let log_output = lines.join("\n");
                    tracing::debug!("{label} received log output: {}", log_output);
                    output.push_str(&log_output);
                    break;
                }

                ServerToClientMsg::LogError { lines } => {
                    let error_output = lines.join("\n");
                    anyhow::bail!("{label} error: {}", error_output);
                }

                ServerToClientMsg::Exit { exit_reason } => {
                    if let zellij_utils::ipc::ExitReason::Error(error) = exit_reason {
                        anyhow::bail!("{label} exited with error: {}", error);
                    }
                    tracing::debug!("{label} completed with exit");
                    break;
                }

                _ => {
                    tracing::debug!("{label} ignoring non-terminal response");
                }
            }
        }
        Ok(output)
    }
}
