//! Tauri IPC surface. Thin: delegates to supervisor / config / bot_toml /
//! autostart and maps errors to strings.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Emitter, State};

use crate::app_state::AppState;
use crate::config::{self, BotSpec, EnvVar};
use crate::logs::LogLine;
use crate::supervisor::StateEvent;
use crate::tray::BotTarget;
use crate::{autostart, bot_toml, EVENT_BOTS_CHANGED};

#[tauri::command]
pub fn list_bots(state: State<'_, AppState>) -> Vec<BotSpec> {
    state.supervisor.specs()
}

#[tauri::command]
pub fn list_status(state: State<'_, AppState>) -> Vec<StateEvent> {
    state.supervisor.statuses()
}

#[tauri::command]
pub fn startup_notice(state: State<'_, AppState>) -> Option<String> {
    state.startup_notice.clone()
}

#[tauri::command]
pub async fn upsert_bot(app: AppHandle, state: State<'_, AppState>, mut spec: BotSpec) -> Result<BotSpec, String> {
    spec.normalize()?;
    state.upsert(spec.clone()).await?;
    bots_changed(&app);
    Ok(spec)
}

#[tauri::command]
pub async fn remove_bot(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.remove(&id).await?;
    bots_changed(&app);
    Ok(())
}

/// Every window keeps its own copy of the list; this tells them to read it again.
fn bots_changed(app: &AppHandle) {
    let _ = app.emit(EVENT_BOTS_CHANGED, ());
}

/// The exe that the bot.toml in this folder names.
#[tauri::command]
pub fn import_folder(dir: PathBuf) -> Result<PathBuf, String> {
    bot_toml::exe_in(&dir).map_err(|e| e.to_string())
}

/// A new bot for this exe, not saved yet.
#[tauri::command]
pub fn draft_bot(exe: PathBuf) -> Result<BotSpec, String> {
    bot_toml::draft(&exe).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn change_exe(mut spec: BotSpec, exe: PathBuf) -> Result<BotSpec, String> {
    bot_toml::change_exe(&mut spec, &exe).map_err(|e| e.to_string())?;
    Ok(spec)
}

/// Take over what an updated bot.toml says. Called before the settings are shown and before a start.
#[tauri::command]
pub async fn sync_bot(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    if state.sync(&id).await? {
        bots_changed(&app);
    }
    Ok(())
}

/// One entry per variable: why it cannot be used, or null.
#[tauri::command]
pub fn check_env(env: Vec<EnvVar>) -> Vec<Option<String>> {
    env.iter().map(EnvVar::problem).collect()
}

#[tauri::command]
pub fn start_bot(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.supervisor.start(&id)
}

#[tauri::command]
pub async fn stop_bot(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.supervisor.stop(&id).await
}

#[tauri::command]
pub async fn restart_bot(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.supervisor.restart(&id).await
}

#[tauri::command]
pub fn get_log_tail(state: State<'_, AppState>, id: String) -> Result<Vec<LogLine>, String> {
    state.supervisor.log_tail(&id)
}

#[tauri::command]
pub fn get_host_autostart(app: AppHandle) -> Result<bool, String> {
    autostart::is_enabled(&app)
}

#[tauri::command]
pub fn set_host_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    autostart::set_enabled(&app, enabled)
}

#[tauri::command]
pub fn get_notify_failing(state: State<'_, AppState>) -> bool {
    state.notify_failing.load(std::sync::atomic::Ordering::Relaxed)
}

#[tauri::command]
pub async fn set_notify_failing(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    state.set_notify_failing(enabled).await
}

#[tauri::command]
pub fn open_logs_dir(app: AppHandle) -> Result<(), String> {
    open_path(&app, &config::ensure_logs_dir().map_err(|e| e.to_string())?)
}

/// Log files are named by bot id, so the UI opens them for the user.
#[tauri::command]
pub fn open_log_file(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let path = state.supervisor.log_path(&id)?;
    if !path.is_file() {
        return Err("這隻 bot 還沒有紀錄檔".into());
    }
    open_path(&app, &path)
}

fn open_path(app: &AppHandle, path: &Path) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_path(path.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    crate::tray::show_settings(&app);
}

#[tauri::command]
pub fn open_bot_window(app: AppHandle, target: BotTarget) {
    crate::tray::show_bot(&app, target);
}

#[tauri::command]
pub fn config_path() -> String {
    config::config_path().to_string_lossy().to_string()
}

