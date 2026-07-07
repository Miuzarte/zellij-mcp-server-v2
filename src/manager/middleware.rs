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

    /// 模拟 zellij action 操作
    /// 发送一个或多个 `ClientToServerMsg::Action`
    /// 等待 Zellij server 返回“动作完成”或“动作输出”
    /// 最后通知 server 这个临时客户端退出
    pub(crate) fn send_action(
        &self,
        actions: Vec<Action>,
        reply_mode: ActionReplyMode,
        terminal_id: Option<u32>,
    ) -> anyhow::Result<String> {
        // 通过 socket path 建立本地 IPC 连接
        let mut conn = self.connect_ipc()?;

        let result = (|| {
            for action in actions {
                conn.send_client_msg(zellij_ipc::action_request(action, terminal_id, None, true))
                    .context("Failed to send action message")?;
            }

            Self::wait_action_result(&mut conn, reply_mode, "Action")
        })();

        // 退出当前 Client
        if let Err(error) = conn.send_client_msg(zellij_ipc::client_exited_request()) {
            tracing::debug!("Failed to send ClientExited: {}", error);
        }

        result
    }

    /// 返回 Action 的输出
    fn wait_action_result(
        conn: &mut zellij_ipc::ZellijIpcConnection,
        mode: ActionReplyMode,
        label: &str,
    ) -> anyhow::Result<String> {
        let mut output = String::new();
        loop {
            match conn.recv_server_msg()? {
                // “没有返回数据”的动作结束标志
                // 例如 tab、rename、close tab、写入字符
                ServerToClientMsg::UnblockInputThread => {
                    if mode == ActionReplyMode::UnblockOrLog {
                        tracing::debug!("{label} completed on UnblockInputThread");
                        break;
                    } else {
                        tracing::debug!("{label} ignoring UnblockInputThread in LogOnly mode");
                    }
                }

                // Zellij 查询 action 会将结果作为 Log 返回 CLI Client
                ServerToClientMsg::Log { lines } => {
                    let log_output = lines.join("\n");
                    tracing::debug!("{label} received log output: {}", log_output);
                    output.push_str(&log_output);
                    break;
                }

                // Zellij CLI Action 的错误输出
                ServerToClientMsg::LogError { lines } => {
                    let error_output = lines.join("\n");
                    anyhow::bail!("{label} error: {}", error_output);
                }

                // Server 要求这个 Client 退出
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

    /// 以 UI 客户端身份发送 action。
    ///
    /// 与 `send_action` 的区别：先发送 `AttachClient` 将自身注册为正式 UI 客户端，
    /// 从而让 `DumpScreen`、`GoToTabName` 等依赖 `active_tab_indices` 的操作能正常工作。
    ///
    /// 副作用：短暂触发一次 resize（使用 9999x9999 大尺寸，不会缩小真实终端）。
    pub(crate) fn send_action_as_ui_client(
        &self,
        actions: Vec<Action>,
        reply_mode: ActionReplyMode,
        terminal_id: Option<u32>,
        tab_position_to_focus: Option<usize>,
    ) -> anyhow::Result<String> {
        let mut conn = self.connect_ipc()?;

        let result = (|| {
            // Step 1: 注册为 UI 客户端
            // 使用超大尺寸，确保 min_client_terminal_size() 不会影响其他已连接的真实终端
            conn.send_client_msg(zellij_ipc::attach_client_request(
                std::env::current_dir().ok(),
                tab_position_to_focus,
            )?)
            .context("Failed to send AttachClient")?;

            // Step 2: attach barrier - 显式等待 attach 阶段完成，避免依赖 sleep
            Self::wait_attach_barrier(&mut conn)?;

            // Step 3: 发送实际 action
            for action in actions {
                conn.send_client_msg(zellij_ipc::action_request(action, terminal_id, None, false))
                    .context("Failed to send action message")?;
            }

            // Step 4: 按 action 语义等待响应
            Self::wait_action_result(&mut conn, reply_mode, "UI action")
        })();

        // Step 5: 正确退出，服务端移除我们的状态并触发 resize 恢复
        let _ = conn.send_client_msg(zellij_ipc::client_exited_request());

        result
    }

    fn wait_attach_barrier(conn: &mut zellij_ipc::ZellijIpcConnection) -> anyhow::Result<()> {
        loop {
            match conn.recv_server_msg()? {
                ServerToClientMsg::UnblockInputThread => {
                    tracing::debug!("Attach barrier completed on UnblockInputThread");
                    break;
                }
                ServerToClientMsg::Exit { exit_reason } => {
                    if let zellij_utils::ipc::ExitReason::Error(error) = exit_reason {
                        anyhow::bail!("Attach failed with error: {}", error);
                    }
                    tracing::debug!("Attach barrier completed with exit");
                    break;
                }
                _ => {
                    // Attach 期间可能收到 Render/Log 等消息，这里仅作为 barrier 消耗掉
                    tracing::debug!("Attach barrier ignoring non-terminal response");
                }
            }
        }
        Ok(())
    }
}
