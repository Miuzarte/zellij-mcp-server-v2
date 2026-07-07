use std::path::PathBuf;

use anyhow::Result;
use zellij_utils::{data::PaneId, input::actions::Action};

use super::messages::path_to_string;

#[allow(dead_code)]
pub fn write_action(bytes: Vec<u8>) -> Action {
    Action::Write {
        key_with_modifier: None,
        bytes,
        is_kitty_keyboard_protocol: false,
    }
}

#[allow(dead_code)]
pub fn write_chars_action(chars: String) -> Action {
    Action::WriteChars { chars }
}

pub fn dump_screen_action(
    path: Option<PathBuf>,
    include_scrollback: bool,
    pane_id: Option<PaneId>,
    ansi: bool,
) -> Action {
    Action::DumpScreen {
        file_path: path.map(path_to_string),
        include_scrollback,
        pane_id,
        ansi,
    }
}

pub fn dump_layout_action() -> Action {
    Action::DumpLayout
}

/// 关闭 Tab
pub fn close_tab_action() -> Action {
    Action::CloseTab
}

pub fn go_to_tab_name_action(name: String, create: bool) -> Action {
    Action::GoToTabName { name, create }
}

pub fn rename_current_tab_actions(name: String) -> Vec<Action> {
    vec![
        Action::TabNameInput { input: vec![0] },
        Action::TabNameInput {
            input: name.into_bytes(),
        },
    ]
}

#[allow(dead_code)]
pub fn undo_rename_tab_action() -> Action {
    Action::UndoRenameTab
}

pub fn query_tab_names_action() -> Action {
    Action::QueryTabNames
}

pub fn rename_session_action(name: String) -> Action {
    Action::RenameSession { name }
}

pub fn list_clients_action() -> Action {
    Action::ListClients
}

pub fn list_panes_action() -> Action {
    Action::ListPanes {
        show_tab: true,
        show_command: true,
        show_state: true,
        show_geometry: false,
        show_all: false,
        output_json: true,
    }
}

pub fn focus_pane_action(pane_id: PaneId) -> Action {
    Action::FocusPaneByPaneId { pane_id }
}

pub fn close_pane_action(pane_id: Option<PaneId>) -> Action {
    match pane_id {
        Some(pane_id) => Action::CloseFocusByPaneId { pane_id },
        None => Action::CloseFocus,
    }
}

pub fn rename_pane_action(name: String, pane_id: Option<PaneId>) -> Action {
    Action::RenamePaneByPaneId {
        pane_id,
        name: name.into_bytes(),
    }
}

pub fn new_tab_action(name: Option<String>, cwd: Option<PathBuf>) -> Result<Action> {
    let cwd = cwd
        .map(|path| std::env::current_dir().unwrap_or_default().join(path))
        .or_else(|| std::env::current_dir().ok());

    Ok(Action::NewTab {
        tiled_layout: None,
        floating_layouts: vec![],
        swap_tiled_layouts: None,
        swap_floating_layouts: None,
        tab_name: name,
        should_change_focus_to_new_tab: true,
        cwd,
        initial_panes: None,
        first_pane_unblock_condition: None,
    })
}
