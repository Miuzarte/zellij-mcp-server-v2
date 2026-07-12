use anyhow::Context;
use colored::Colorize;

use super::CommandExecutor;
use crate::{config::ZellijConfig, manager::ZellijSessionManager};

impl CommandExecutor {
    pub(super) fn new_session(
        config: &ZellijConfig,
        manager: &mut Option<ZellijSessionManager>,
        session_name: String,
    ) -> anyhow::Result<bool> {
        let created = config.create_background_session(&session_name)?;
        let socket_path = config.session_socket_path(&session_name)?;
        *manager = Some(ZellijSessionManager::new(
            session_name.clone(),
            socket_path,
        )?);

        let action = if created {
            "Created and attached to session:"
        } else {
            "Attached to existing session:"
        };
        eprintln!("{} {}", action.green(), session_name.bold());

        Ok(false)
    }

    pub(super) fn attach_session(
        config: &ZellijConfig,
        manager: &mut Option<ZellijSessionManager>,
        session_name: String,
    ) -> anyhow::Result<bool> {
        let socket_path = config.session_socket_path(&session_name)?;
        *manager = Some(ZellijSessionManager::new(session_name, socket_path)?);

        Ok(false)
    }

    pub(super) fn detach_session(
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        *manager = None;
        Ok(false)
    }

    pub(super) fn list_session(
        config: &ZellijConfig,
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        let sessions = config.list_sessions()?;

        if sessions.is_empty() {
            println!("  {}", "No active sessions found.".dimmed());
        } else {
            let current_session_name = manager.as_ref().map(|manager| manager.current_session());
            for session in sessions {
                if Some(session.as_str()) == current_session_name {
                    println!("  {} {}", "→".green(), session.green().bold());
                } else {
                    println!("  - {}", session);
                }
            }
        }

        Ok(false)
    }

    pub(super) fn show_status(
        config: &ZellijConfig,
        manager: &mut Option<ZellijSessionManager>,
    ) -> anyhow::Result<bool> {
        println!("{}", "Status:".bold());
        println!("zellij path: {}", config.zellij_bin_path.display());
        println!("socket dir: {}", config.zellij_socket_dir.display());

        let session_name = match manager.as_ref().map(|manager| manager.current_session()) {
            Some(session_name) => session_name.green(),
            None => "None".red(),
        };

        println!("current session: {}", session_name);

        Ok(false)
    }

    pub(super) fn rename_session(
        manager: &mut Option<ZellijSessionManager>,
        session_name: String,
    ) -> anyhow::Result<bool> {
        let manager = manager
            .as_mut()
            .context("No session attached. Use attach <session> first")?;
        manager.rename_session(session_name)?;
        Ok(false)
    }
}
