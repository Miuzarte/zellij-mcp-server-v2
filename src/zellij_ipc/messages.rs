use std::path::PathBuf;

use anyhow::{Context, Result};
use zellij_utils::{
    data::ClientId,
    input::{actions::Action, cli_assets::CliAssets},
    ipc::{ClientToServerMsg, ServerToClientMsg},
    pane_size::Size,
};

const UI_ATTACH_COLS: usize = 384;
const UI_ATTACH_ROWS: usize = 384;

pub fn conn_status_request() -> ClientToServerMsg {
    ClientToServerMsg::ConnStatus
}

pub fn client_exited_request() -> ClientToServerMsg {
    ClientToServerMsg::ClientExited
}

#[allow(dead_code)]
pub fn first_client_connected_request(cwd: Option<PathBuf>) -> ClientToServerMsg {
    ClientToServerMsg::FirstClientConnected {
        cli_assets: CliAssets {
            terminal_window_size: Size { cols: 50, rows: 50 },
            cwd,
            ..Default::default()
        },
        is_web_client: false,
    }
}

pub fn action_request(
    action: Action,
    terminal_id: Option<u32>,
    client_id: Option<ClientId>,
    is_cli_client: bool,
) -> ClientToServerMsg {
    ClientToServerMsg::Action {
        action,
        terminal_id,
        client_id,
        is_cli_client,
    }
}

pub fn attach_client_request(
    cwd: Option<PathBuf>,
    tab_position_to_focus: Option<usize>,
) -> Result<ClientToServerMsg> {
    if let Some(pos) = tab_position_to_focus {
        u32::try_from(pos)
            .with_context(|| format!("Tab position {} does not fit into u32", pos))?;
    }

    Ok(ClientToServerMsg::AttachClient {
        cli_assets: CliAssets {
            terminal_window_size: Size {
                cols: UI_ATTACH_COLS,
                rows: UI_ATTACH_ROWS,
            },
            cwd,
            ..Default::default()
        },
        tab_position_to_focus,
        pane_to_focus: None,
        is_web_client: false,
    })
}

pub fn is_connected_message(msg: &ServerToClientMsg) -> bool {
    matches!(msg, ServerToClientMsg::Connected)
}

pub(crate) fn path_to_string(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}
