//! System tray icon, its menu, and window show/hide lifecycle.

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::BotSpec;

pub const MAIN_WINDOW: &str = "main";
/// Declared in tauri.conf.json, created hidden at startup and reused on every open.
pub const SETTINGS_WINDOW: &str = "settings";
/// Settings of one bot, new or already in the list.
pub const BOT_WINDOW: &str = "bot";
/// Tells the bot window which bot to show; the payload is a `BotTarget`.
pub const EVENT_OPEN_BOT: &str = "open-bot";
/// Tells the settings window to read its values again.
pub const EVENT_OPEN_SETTINGS: &str = "prefs-open";
/// `draft` is set for a bot that is not in the list yet.
#[derive(Clone, Serialize, Deserialize)]
pub struct BotTarget {
    id: String,
    draft: Option<BotSpec>,
}

const MENU_SHOW: &str = "show";
const MENU_QUIT: &str = "quit";

pub fn show_main(app: &AppHandle) {
    show(app, MAIN_WINDOW);
}

pub fn show_settings(app: &AppHandle) {
    let _ = app.emit_to(SETTINGS_WINDOW, EVENT_OPEN_SETTINGS, ());
    show(app, SETTINGS_WINDOW);
}

pub fn show_bot(app: &AppHandle, target: BotTarget) {
    let _ = app.emit_to(BOT_WINDOW, EVENT_OPEN_BOT, target);
    show(app, BOT_WINDOW);
}

fn show(app: &AppHandle, label: &str) {
    let Some(w) = app.get_webview_window(label) else { return };
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
}

/// Exit the app; bots are stopped by the `RunEvent::Exit` handler in lib.rs
/// (and the Job Object is the backstop for any other exit path).
pub fn quit(app: &AppHandle) {
    app.exit(0);
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, MENU_SHOW, "顯示", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "結束", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit_item])?;
    let icon = app
        .default_window_icon()
        .cloned()
        .expect("bundle icon configured in tauri.conf.json");

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("久世 Discord Host")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            MENU_SHOW => show_main(app),
            MENU_QUIT => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
            | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => show_main(tray.app_handle()),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
