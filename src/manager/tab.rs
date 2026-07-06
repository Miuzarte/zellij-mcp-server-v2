use super::ZellijSessionManager;

impl ZellijSessionManager {
    pub fn current_tab_name(&self) -> Option<&str> {
        self.current_tab_name.as_deref()
    }
}
