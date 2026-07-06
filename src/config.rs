use std::path::PathBuf;

use crate::cli::Cli;

#[derive(Debug)]
pub struct ResolvedConfig {
    /// Zellij 路径
    pub zellij_bin_path: PathBuf,
    /// Zellij Socket 路径
    pub zellij_socket_dir: PathBuf,
}

impl ResolvedConfig {
    /// 从 cli 创建配置
    pub fn from_cli(cli: &Cli) -> Self {
        let zellij_bin_path = zellij_bin_path();
        let zellij_socket_dir = zellij_socket_dir();
        Self {
            zellij_bin_path,
            zellij_socket_dir,
        }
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
