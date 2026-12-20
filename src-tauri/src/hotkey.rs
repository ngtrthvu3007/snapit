use std::{
    path::{Path, PathBuf},
    str::FromStr,
    sync::Mutex,
};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::{capture, config, dialog::show_error};

const NO_GLOBAL_KEYS_MESSAGE: &str =
    "This desktop doesn't let apps set global shortcuts.";
const TAKEN_MESSAGE: &str =
    "This shortcut is taken by another app or the system. Try another one.";
const NOT_SAVED_MESSAGE: &str = "The new hotkey works now but couldn't be saved";
const CHANGE_HINT: &str = "Pick another one from the tray menu → Change hotkey…";

struct HotkeyState {
    current: Mutex<String>,
    config_directory: PathBuf,
    /// false on Wayland: apps can't own global shortcuts, so the user binds
    /// `snapit --capture` in the desktop settings
    global: bool,
}

fn state(app: &AppHandle) -> tauri::State<'_, HotkeyState> {
    app.state::<HotkeyState>()
}

fn current(app: &AppHandle) -> String {
    state(app)
        .current
        .lock()
        .expect("hotkey mutex poisoned")
        .clone()
}

pub fn parse(accelerator: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(accelerator)
        .map_err(|error| format!("\"{accelerator}\" is not a valid shortcut: {error}"))
}

/// Registers the configured hotkey. A failure is reported but doesn't stop the app.
pub fn init(app: &AppHandle, hotkey: &str, config_directory: &Path) -> tauri::Result<()> {
    // Wayland doesn't let apps own global shortcuts
    let global = std::env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland");

    app.manage(HotkeyState {
        current: Mutex::new(hotkey.into()),
        config_directory: config_directory.into(),
        global,
    });

    if !global {
        return Ok(());
    }

    let plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                capture::trigger(app);
            }
        })
        .build();
    app.plugin(plugin)?;

    if let Err(message) = register(app, &current(app)) {
        show_error(app, &format!("{message}\n{CHANGE_HINT}"));
    }

    Ok(())
}

fn register(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    app.global_shortcut()
        .register(parse(accelerator)?)
        .map_err(|error| format!("Could not register hotkey \"{accelerator}\": {error}"))
}

/// While the settings window records a new key, the old one must not trigger a capture.
pub fn pause(app: &AppHandle) {
    if state(app).global {
        let _ = app.global_shortcut().unregister_all();
    }
}

/// Re-registers the current hotkey when the settings window closes, saved or not.
pub fn resume(app: &AppHandle) {
    if !state(app).global {
        return;
    }

    let accelerator = current(app);
    if app.global_shortcut().is_registered(accelerator.as_str()) {
        return;
    }

    if let Err(message) = register(app, &accelerator) {
        show_error(app, &message);
    }
}

#[derive(Serialize)]
pub struct HotkeyInfo {
    pub hotkey: String,
    /// false on Wayland: the page explains how to bind the key in desktop settings
    pub global: bool,
}

#[tauri::command]
pub fn hotkey_info(app: AppHandle) -> HotkeyInfo {
    HotkeyInfo {
        hotkey: current(&app),
        global: state(&app).global,
    }
}

/// Registers the new key right away (the old one is paused while settings is open), then saves it.
#[tauri::command]
pub fn set_hotkey(app: AppHandle, hotkey: String) -> Result<(), String> {
    let hotkey_state = state(&app);
    if !hotkey_state.global {
        return Err(NO_GLOBAL_KEYS_MESSAGE.into());
    }

    app.global_shortcut()
        .register(parse(&hotkey)?)
        .map_err(|error| format!("{TAKEN_MESSAGE} ({error})"))?;

    *hotkey_state.current.lock().expect("hotkey mutex poisoned") = hotkey.clone();

    let directory = &hotkey_state.config_directory;
    let updated = config::with_hotkey(config::load(directory), &hotkey);

    config::save(directory, &updated)
        .map_err(|error| format!("{NOT_SAVED_MESSAGE}: {error}"))
}
