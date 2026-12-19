use std::path::Path;

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use crate::{
    config::{self, Config},
    dialog::show_error,
};

pub fn is_enabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Enables autostart on first run only, so a user who turned it off keeps it off.
/// Re-registers when enabled so the login item follows a moved app (e.g. first run from the DMG).
/// Dev builds never touch the login item.
pub fn init(app: &AppHandle, config_directory: &Path, config: Config) {
    if cfg!(debug_assertions) {
        return;
    }

    if config.autostart_initialized {
        if is_enabled(app) {
            let _ = app.autolaunch().enable();
        }
        return;
    }

    if let Err(error) = app.autolaunch().enable() {
        eprintln!("error: enabling autostart: {error}");
    }

    let initialized = Config {
        autostart_initialized: true,
        ..config
    };
    if let Err(error) = config::save(config_directory, &initialized) {
        eprintln!("error: saving config: {error}");
    }
}

/// Flips "Start at login" and returns the new state, read from the system
/// rather than the menu check mark (platforms update it at different times).
pub fn toggle(app: &AppHandle) -> bool {
    let launcher = app.autolaunch();

    let result = if is_enabled(app) {
        launcher.disable()
    } else {
        launcher.enable()
    };
    if let Err(error) = result {
        show_error(
            app,
            &format!("Could not change \"Start at login\": {error}"),
        );
    }
    is_enabled(app)
}
