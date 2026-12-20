use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::{autostart, hotkey, output};

const LABEL: &str = "settings";
const WIDTH: f64 = 400.0;
/// Tall enough for the Wayland instructions (longer than the recorder).
const HEIGHT: f64 = 280.0;

/// Opens (or focuses) the hotkey window. The hotkey is paused while it's open.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return window.set_focus();
    }

    hotkey::pause(app);

    let window =
        WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("settings.html".into()))
            .title("Snapit – Capture hotkey")
            .inner_size(WIDTH, HEIGHT)
            .resizable(false)
            .minimizable(false)
            .maximizable(false)
            .always_on_top(true)
            .center()
            .build()
            .inspect_err(|_| hotkey::resume(app))?;

    window.set_focus()
}

const PERMISSION_LABEL: &str = "permission";
const PREFERENCES_LABEL: &str = "preferences";

/// Opens (or focuses) the settings window. Clicking the app icon while Snapit runs lands here.
pub fn open_preferences(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(PREFERENCES_LABEL) {
        return window.set_focus();
    }

    WebviewWindowBuilder::new(
        app,
        PREFERENCES_LABEL,
        WebviewUrl::App("settings.html".into()),
    )
    .title("Snapit – Settings")
    .inner_size(WIDTH, 250.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .center()
    .build()?
    .set_focus()
}

#[derive(Serialize)]
pub struct Preferences {
    save_folder: String,
    hotkey: hotkey::HotkeyInfo,
    start_at_login: bool,
}

#[tauri::command]
pub fn preferences(app: AppHandle) -> Preferences {
    Preferences {
        save_folder: output::save_folder_label(&app),
        hotkey: hotkey::hotkey_info(app.clone()),
        start_at_login: autostart::is_enabled(&app),
    }
}

/// The settings window's hotkey "Change…".
#[tauri::command]
pub fn open_hotkey(app: AppHandle) -> Result<(), String> {
    open(&app).map_err(|error| error.to_string())
}

/// Opens (or focuses) the "Allow screenshots" window, see `capture::report`.
pub fn open_permission(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(PERMISSION_LABEL) {
        return window.set_focus();
    }

    WebviewWindowBuilder::new(
        app,
        PERMISSION_LABEL,
        WebviewUrl::App("settings.html".into()),
    )
    .title("Snapit – Allow screenshots")
    .inner_size(WIDTH, 220.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .always_on_top(true)
    .center()
    .build()?
    .set_focus()
}

pub fn on_window_destroyed(app: &AppHandle, label: &str) {
    if label == LABEL {
        hotkey::resume(app);
    }
}
