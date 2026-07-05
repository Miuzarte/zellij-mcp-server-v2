use std::{env, path::PathBuf};

use rustyline::DefaultEditor;

use crate::config::ResolvedConfig;

pub struct InteractiveCli;

impl InteractiveCli {
    pub fn new(config: &ResolvedConfig) -> anyhow::Result<Self> {
        let mut editor = DefaultEditor::new()?;

        let state_home = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| dirs::home_dir().map(|home| home.join(".local").join("state")))
            .ok_or_else(|| anyhow::anyhow!("could not determine state directory"))?;

        let history_file = state_home.join("zellij-mcp").join("history");

        let _ = editor.load_history(&history_file);

        Ok(Self)
    }
}
