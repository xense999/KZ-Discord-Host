pub mod app_state;
pub mod autostart;
pub mod bot_toml;
pub mod commands;
pub mod config;
pub mod logs;
pub mod process;
pub mod supervisor;
pub mod tray;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent, Wry};

use tauri_plugin_notification::NotificationExt;

use app_state::AppState;
use supervisor::{EventSink, LogEvent, StateEvent, Supervisor};

pub const EVENT_BOT_STATE: &str = "bot-state";
pub const EVENT_BOT_LOG: &str = "bot-log";
/// A bot was added, edited or removed.
pub const EVENT_BOTS_CHANGED: &str = "bots-changed";
/// The user closed a settings window; it asks about unsaved changes, then hides itself.
pub const EVENT_ASK_CLOSE: &str = "ask-close";

struct TauriSink {
    app: AppHandle,
    notify_failing: Arc<AtomicBool>,
}

impl EventSink for TauriSink {
    fn on_state(&self, event: StateEvent) {
        let _ = self.app.emit(EVENT_BOT_STATE, event);
    }
    fn on_log(&self, event: LogEvent) {
        let _ = self.app.emit(EVENT_BOT_LOG, event);
    }
    fn on_failing(&self, name: &str, reason: &str) {
        if !self.notify_failing.load(Ordering::Relaxed) {
            return;
        }
        let _ = self
            .app
            .notification()
            .builder()
            .title(format!("「{name}」一直開不起來"))
            .body(format!("{reason}。會繼續自動重試。"))
            .show();
    }
}

/// Loads the config and manages `AppState`. A plugin because Tauri creates the
/// windows before it calls the app's `setup`: managed there, the state could
/// come after the first command of a page. Register it last, so a second
/// instance has already left.
fn state_plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("app-state")
        .setup(|app, _api| {
            config::migrate_legacy_dir();
            let (mut cfg, notice) = config::load_or_back_up(&config::config_path());
            // An updated bot may have come with new settings. A broken bot.toml
            // must not keep the bot from starting with what it already has.
            for bot in &mut cfg.bots {
                let _ = bot_toml::sync(bot);
            }
            let notify_failing = Arc::new(AtomicBool::new(cfg.notify_failing));
            let sink = Arc::new(TauriSink {
                app: app.clone(),
                notify_failing: notify_failing.clone(),
            });
            app.manage(AppState {
                supervisor: Supervisor::new(sink, config::logs_dir(), &cfg.bots),
                notify_failing,
                startup_notice: notice,
                edit_lock: Default::default(),
            });
            Ok(())
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_main(app)))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([autostart::MINIMIZED_FLAG])
                .app_name(autostart::RUN_KEY_NAME)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(state_plugin())
        .setup(|app| {
            // A dev build must not take over the installed app's logon entry.
            if !cfg!(debug_assertions) {
                autostart::migrate_legacy(app.handle());
            }
            let supervisor = &app.state::<AppState>().supervisor;
            let mut refused = false;
            for bot in supervisor.specs().iter().filter(|b| b.autostart) {
                refused |= supervisor.start(&bot.id).is_err();
            }
            tray::setup(app.handle())?;
            // A bot that lacks a setting stays off; from the tray nobody would notice.
            if refused || !autostart::launched_minimized() {
                tray::show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Windows are never destroyed: closing the main one hides it to the
            // tray (bots keep running until 結束 in the tray menu), the others
            // are reused and may first have to ask about unsaved changes.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == tray::MAIN_WINDOW {
                    let _ = window.hide();
                } else {
                    let _ = window.emit_to(window.label(), EVENT_ASK_CLOSE, ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_bots,
            commands::list_status,
            commands::startup_notice,
            commands::upsert_bot,
            commands::remove_bot,
            commands::import_folder,
            commands::draft_bot,
            commands::change_exe,
            commands::sync_bot,
            commands::check_env,
            commands::start_bot,
            commands::stop_bot,
            commands::restart_bot,
            commands::get_log_tail,
            commands::get_host_autostart,
            commands::set_host_autostart,
            commands::get_notify_failing,
            commands::set_notify_failing,
            commands::open_logs_dir,
            commands::open_settings,
            commands::open_bot_window,
            commands::config_path,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app.try_state::<AppState>() {
                tauri::async_runtime::block_on(state.supervisor.shutdown_all());
            }
        }
    });
}
