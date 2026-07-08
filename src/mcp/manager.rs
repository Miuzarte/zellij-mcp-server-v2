use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};

use crate::{config::ZellijConfig, manager::ZellijSessionManager};

#[derive(Clone)]
pub struct McpSessionManager {
    config: Arc<ZellijConfig>,
    sessions: Arc<Mutex<HashMap<String, ZellijSessionManager>>>,
    current_session: Arc<Mutex<Option<String>>>,
}

impl McpSessionManager {
    pub fn new(config: ZellijConfig) -> Self {
        Self {
            config: Arc::new(config),
            sessions: Arc::new(Mutex::new(HashMap::new())),
            current_session: Arc::new(Mutex::new(None)),
        }
    }

    pub fn attach(&self, session_name: String) -> anyhow::Result<()> {
        let socket_path = self.config.session_socket_path(&session_name)?;
        let manager = ZellijSessionManager::new(session_name.clone(), socket_path)?;

        self.sessions()?.insert(session_name.clone(), manager);
        self.set_current_session(Some(session_name))?;

        Ok(())
    }

    pub fn new_session(&self, session_name: String) -> anyhow::Result<bool> {
        let created = self.config.create_background_session(&session_name)?;

        if self.sessions()?.contains_key(&session_name) {
            self.set_current_session(Some(session_name))?;
            return Ok(created);
        }

        self.attach(session_name)?;
        Ok(created)
    }

    pub fn detach(&self, session_name: Option<String>) -> anyhow::Result<String> {
        let session_name = self.resolve_session_name(session_name)?;
        self.sessions()?
            .remove(&session_name)
            .ok_or_else(|| anyhow::anyhow!("Session '{}' is not attached", session_name))?;

        let mut current_session = self.current_session()?;
        if current_session.as_deref() == Some(session_name.as_str()) {
            *current_session = None;
        }

        Ok(session_name)
    }

    pub fn list_available(&self) -> anyhow::Result<Vec<String>> {
        self.config.list_sessions()
    }

    pub fn list_attached(&self) -> anyhow::Result<Vec<String>> {
        Ok(self.sessions()?.keys().cloned().collect())
    }

    pub fn current_session_name(&self) -> anyhow::Result<Option<String>> {
        Ok(self.current_session()?.clone())
    }

    pub fn set_current_session(&self, session_name: Option<String>) -> anyhow::Result<()> {
        if let Some(session_name) = session_name.as_deref()
            && !self.sessions()?.contains_key(session_name)
        {
            anyhow::bail!("Session '{}' is not attached", session_name);
        }

        *self.current_session()? = session_name;

        Ok(())
    }

    pub fn rename_session(
        &self,
        session_name: Option<String>,
        new_name: String,
    ) -> anyhow::Result<()> {
        let old_name = self.resolve_session_name(session_name)?;
        let mut sessions = self.sessions()?;

        if old_name != new_name && sessions.contains_key(&new_name) {
            anyhow::bail!("Session '{}' is already attached", new_name);
        }

        let mut manager = sessions
            .remove(&old_name)
            .ok_or_else(|| anyhow::anyhow!("Session '{}' is not attached", old_name))?;

        if let Err(error) = manager.rename_session(new_name.clone()) {
            sessions.insert(old_name, manager);
            return Err(error);
        }

        sessions.insert(new_name.clone(), manager);
        drop(sessions);

        let mut current_session = self.current_session()?;
        if current_session.as_deref() == Some(old_name.as_str()) {
            *current_session = Some(new_name);
        }

        Ok(())
    }

    pub fn set_session_log_dir(
        &self,
        session_name: Option<String>,
        path: PathBuf,
    ) -> anyhow::Result<()> {
        self.with_session_mut(session_name, |manager| manager.set_log_dir(path))
    }

    pub fn with_session<T>(
        &self,
        session_name: Option<String>,
        function: impl FnOnce(&ZellijSessionManager) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let session_name = self.resolve_session_name(session_name)?;
        let sessions = self.sessions()?;
        let manager = sessions
            .get(&session_name)
            .ok_or_else(|| anyhow::anyhow!("Session '{}' is not attached", session_name))?;

        function(manager)
    }

    pub fn with_session_mut<T>(
        &self,
        session_name: Option<String>,
        function: impl FnOnce(&mut ZellijSessionManager) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let session_name = self.resolve_session_name(session_name)?;
        let mut sessions = self.sessions()?;
        let manager = sessions
            .get_mut(&session_name)
            .ok_or_else(|| anyhow::anyhow!("Session '{}' is not attached", session_name))?;

        function(manager)
    }

    fn resolve_session_name(&self, session_name: Option<String>) -> anyhow::Result<String> {
        if let Some(session_name) = session_name {
            return Ok(session_name);
        }

        self.current_session()?.clone().ok_or_else(|| {
            anyhow::anyhow!("No session name provided and no current session is set")
        })
    }

    fn sessions(&self) -> anyhow::Result<MutexGuard<'_, HashMap<String, ZellijSessionManager>>> {
        self.sessions
            .lock()
            .map_err(|_| anyhow::anyhow!("MCP session registry lock is poisoned"))
    }

    fn current_session(&self) -> anyhow::Result<MutexGuard<'_, Option<String>>> {
        self.current_session
            .lock()
            .map_err(|_| anyhow::anyhow!("MCP current session lock is poisoned"))
    }
}
