use std::path::PathBuf;

mod middleware;
mod pane;
mod readwrite;
mod session;
mod tab;

pub use readwrite::DumpRange;
use zellij_utils::data::PaneId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionReplyMode {
    /// `Log` / `LogError` / `Exit` 才结束，忽略 `UnblockInputThread`
    LogOnly,
    /// `UnblockInputThread` 或 `Log` 都可以结束
    UnblockOrLog,
}

/// ZellijSessionManager 用于管理单个 Session
#[derive(Debug, Clone)]
pub struct ZellijSessionManager {
    /// Session 名称
    session_name: String,
    /// 当前 Session 的 Socket 路径
    socket_path: PathBuf,
    /// 当前 Tab 名称
    current_tab_name: Option<String>,
    /// 当前 Pane ID
    current_pane_id: Option<PaneId>,
    /// 在本 Session 中 screen 导出位置
    dump_screen_dir: Option<PathBuf>,
    /// 上次导出的消息内容
    last_dump_message: Option<Vec<String>>,
}

impl ZellijSessionManager {
    /// Create a new session manager
    pub fn new(session_name: String, socket_path: PathBuf) -> anyhow::Result<Self> {
        tracing::debug!(
            "Created session manager for '{}' at {:?}",
            session_name,
            socket_path
        );

        let mgr = Self {
            session_name: session_name.clone(),
            socket_path,
            current_tab_name: None,
            current_pane_id: None,
            dump_screen_dir: None,
            last_dump_message: None,
        };

        tracing::debug!("Current panel: {:?}", mgr.current_tab_name());

        Ok(mgr)
    }

    pub fn current_session(&self) -> &str {
        &self.session_name
    }

    pub fn set_log_dir(&mut self, path: PathBuf) -> anyhow::Result<()> {
        std::fs::create_dir_all(&path)?;
        tracing::debug!("Set log dir to: {}", path.display());
        self.dump_screen_dir = Some(path);
        Ok(())
    }
}
