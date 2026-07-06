use std::{
    collections::BTreeSet,
    os::unix::fs::FileTypeExt,
    path::{Path, PathBuf},
};

use crate::cli::Cli;
use crate::zellij_ipc;

#[derive(Debug)]
pub struct ZellijConfig {
    /// Zellij 路径
    pub zellij_bin_path: PathBuf,
    /// Zellij Socket 路径
    pub zellij_socket_dir: PathBuf,
}

impl ZellijConfig {
    /// 从 cli 创建配置
    pub fn from_cli(cli: &Cli) -> Self {
        let zellij_bin_path = zellij_bin_path();
        let zellij_socket_dir = zellij_socket_dir();
        Self {
            zellij_bin_path,
            zellij_socket_dir,
        }
    }

    pub fn zellij_bin_path(&self) -> &PathBuf {
        return &self.zellij_bin_path;
    }

    pub fn zellij_socket_dir(&self) -> &PathBuf {
        return &self.zellij_socket_dir;
    }

    // 获取当前所有活跃的 Zellij Session 名称
    pub fn list_sessions(&self) -> anyhow::Result<Vec<String>> {
        let mut sessions = BTreeSet::new();

        for candidate in self.candidate_socket_paths() {
            if let Some(name) = candidate.file_name().and_then(|n| n.to_str()) {
                if self.session_is_alive(name, &candidate) {
                    sessions.insert(name.to_string());
                }
            }
        }

        Ok(sessions.into_iter().collect())
    }

    fn candidate_socket_paths(&self) -> Vec<PathBuf> {
        let mut candidates = Vec::new();
        let mut seen = BTreeSet::new();

        for root in self.candidate_search_roots() {
            if !root.exists() {
                continue;
            }

            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let path = entry.path();

                    if Self::is_socket_path(&path) && seen.insert(path.clone()) {
                        candidates.push(path.clone());
                    }

                    if path.is_dir() {
                        if let Ok(children) = std::fs::read_dir(&path) {
                            for child in children.flatten() {
                                let child_path = child.path();
                                if Self::is_socket_path(&child_path)
                                    && seen.insert(child_path.clone())
                                {
                                    candidates.push(child_path);
                                }
                            }
                        }
                    }
                }
            }
        }

        candidates
    }

    fn candidate_search_roots(&self) -> Vec<PathBuf> {
        let mut roots = vec![self.zellij_socket_dir.to_path_buf()];

        if self.zellij_socket_dir.file_name().and_then(|n| n.to_str()) != Some("zellij") {
            if let Some(parent) = self.zellij_socket_dir.parent() {
                roots.push(parent.to_path_buf());
            }
        }

        roots
    }

    fn is_socket_path(path: &Path) -> bool {
        std::fs::metadata(path)
            .map(|metadata| metadata.file_type().is_socket())
            .unwrap_or(false)
    }

    fn session_is_alive(&self, session_name: &str, socket_path: &Path) -> bool {
        if !socket_path.exists() {
            return false;
        }

        let socket_path = socket_path.to_path_buf();
        let session_name = session_name.to_string();
        let session_name_for_probe = session_name.clone();
        let (tx, rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            let alive = match zellij_ipc::probe_session(&socket_path) {
                Ok(alive) => alive,
                Err(error) => {
                    tracing::debug!(
                        "Failed to connect to session '{}': {}",
                        session_name_for_probe,
                        error
                    );
                    false
                }
            };

            if let Err(error) = tx.send(alive) {
                tracing::debug!("Failed to send session probe result: {}", error);
            }
        });

        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(alive) => alive,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                tracing::warn!(
                    "Timed out waiting for ConnStatus response from session '{}'",
                    session_name
                );
                false
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => false,
        }
    }

    /// 根据 Session 名称定位实际 socket 路径
    pub fn session_socket_path(&self, session_name: &str) -> anyhow::Result<PathBuf> {
        for candidate in self.candidate_socket_paths() {
            let Some(candidate_name) = candidate.file_name().and_then(|name| name.to_str()) else {
                continue;
            };

            if candidate_name == session_name && self.session_is_alive(candidate_name, &candidate) {
                return Ok(candidate);
            }
        }

        anyhow::bail!("No active Zellij session named '{}'", session_name)
    }
}

/// 获取 Zellij 二进制的路径
/// 可以被 ZELLIJ_BIN_PATH 设置
/// 否则从系统的 PATH 环境变量中寻找
pub fn zellij_bin_path() -> PathBuf {
    std::env::var_os("ZELLIJ_BIN_PATH")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("zellij"))
}

/// 获取 Zellij Socket 文件夹路径
/// 可以被 ZELLIJ_SOCKET_DIR 设置
/// 否则为 zellij_utils::consts::ZELLIJ_SOCK_DIR
/// 在 Linux 上一般为 /run/user/1000/zellij/contract_version_1/
pub fn zellij_socket_dir() -> PathBuf {
    std::env::var_os("ZELLIJ_SOCKET_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zellij_utils::consts::ZELLIJ_SOCK_DIR.clone())
}
