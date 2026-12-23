//! Process-wide state handed to Tauri (`app.manage`).

use tauri::async_runtime::Mutex;

use crate::config::{self, BotSpec, Config};
use crate::supervisor::Supervisor;

pub struct AppState {
    pub supervisor: Supervisor,
    /// Set when the config file could not be read at startup; the UI shows it
    /// as a banner. The broken file is left untouched until the user edits.
    pub startup_notice: Option<String>,
    /// Serialises edits: they all go through the same `.tmp` file, and each
    /// builds on the list the previous one left.
    pub edit_lock: Mutex<()>,
}

impl AppState {
    /// Save first, apply second: when the file cannot be written nothing
    /// changes, so trying again does not add the bot twice.
    pub async fn upsert(&self, spec: BotSpec) -> Result<(), String> {
        let _guard = self.edit_lock.lock().await;
        let mut bots = self.supervisor.specs();
        match bots.iter_mut().find(|b| b.id == spec.id) {
            Some(bot) => *bot = spec.clone(),
            None => bots.push(spec.clone()),
        }
        save(bots)?;
        self.supervisor.upsert(spec);
        Ok(())
    }

    pub async fn remove(&self, id: &str) -> Result<(), String> {
        let _guard = self.edit_lock.lock().await;
        let mut bots = self.supervisor.specs();
        bots.retain(|b| b.id != id);
        save(bots)?;
        self.supervisor.remove(id).await
    }
}

fn save(bots: Vec<BotSpec>) -> Result<(), String> {
    let cfg = Config { bots, ..Config::default() };
    config::save(&config::config_path(), &cfg).map_err(|e| e.to_string())
}
