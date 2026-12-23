//! Process-wide state handed to Tauri (`app.manage`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::async_runtime::Mutex;

use crate::bot_toml;
use crate::config::{self, BotSpec, Config};
use crate::history::History;
use crate::supervisor::Supervisor;

pub struct AppState {
    pub supervisor: Supervisor,
    pub history: Arc<History>,
    /// Shared with the event sink, which reads it before notifying.
    pub notify_failing: Arc<AtomicBool>,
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
        self.put(spec)
    }

    pub async fn remove(&self, id: &str) -> Result<(), String> {
        let _guard = self.edit_lock.lock().await;
        let mut bots = self.supervisor.specs();
        bots.retain(|b| b.id != id);
        self.save(bots, self.notify_failing.load(Ordering::Relaxed))?;
        self.supervisor.remove(id).await?;
        self.history.forget(id);
        Ok(())
    }

    /// Pick up what changed in the bot's bot.toml (an updated bot may need
    /// more settings). True when the saved definition changed.
    pub async fn sync(&self, id: &str) -> Result<bool, String> {
        let _guard = self.edit_lock.lock().await;
        let Some(old) = self.supervisor.specs().into_iter().find(|b| b.id == id) else { return Ok(false) };
        let mut spec = old.clone();
        bot_toml::sync(&mut spec).map_err(|e| e.to_string())?;
        if spec == old {
            return Ok(false);
        }
        self.put(spec)?;
        Ok(true)
    }

    pub async fn set_notify_failing(&self, on: bool) -> Result<(), String> {
        let _guard = self.edit_lock.lock().await;
        self.save(self.supervisor.specs(), on)?;
        self.notify_failing.store(on, Ordering::Relaxed);
        Ok(())
    }

    /// The caller holds `edit_lock`.
    fn put(&self, spec: BotSpec) -> Result<(), String> {
        let mut bots = self.supervisor.specs();
        match bots.iter_mut().find(|b| b.id == spec.id) {
            Some(bot) => *bot = spec.clone(),
            None => bots.push(spec.clone()),
        }
        self.save(bots, self.notify_failing.load(Ordering::Relaxed))?;
        self.supervisor.upsert(spec);
        Ok(())
    }

    fn save(&self, bots: Vec<BotSpec>, notify_failing: bool) -> Result<(), String> {
        let cfg = Config { bots, notify_failing, ..Config::default() };
        config::save(&config::config_path(), &cfg).map_err(|e| e.to_string())
    }
}
