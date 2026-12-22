//! Snapit: tray app → hotkey → frozen-screen overlay → copy/save.
//! This file only wires the modules together.

mod autostart;
mod capture;
mod config;
mod dialog;
mod hotkey;
mod output;
mod overlay;
mod settings;
mod tray;
#[cfg(target_os = "linux")]
mod wayland;

#[cfg(test)]
mod tests;

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use capture::{CaptureGuard, Shots};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

/// `snapit --capture` starts a capture (in the running instance, if any).
const CAPTURE_FLAG: &str = "--capture";
/// `snapit --capture-screen` copies the whole screen without an overlay.
const CAPTURE_SCREEN_FLAG: &str = "--capture-screen";

/// Set once `setup` runs: only the running instance gets that far.
static STARTED: AtomicBool = AtomicBool::new(false);
/// A second launch normally hands over its arguments in milliseconds; this only
/// has to stay clear of a slow cold start of the first instance.
const FORWARD_TIMEOUT: Duration = Duration::from_secs(20);

/// A second launch forwards its arguments to the running instance over D-Bus and
/// waits for the reply with no time limit (inside the single-instance plugin). If the
/// running instance is frozen, or stopped with Ctrl+Z, every key press would leave
/// one more process hanging. Anything that hasn't reached `setup` in time gives up.
fn exit_if_stuck_forwarding() {
    std::thread::spawn(|| {
        std::thread::sleep(FORWARD_TIMEOUT);
        if !STARTED.load(Ordering::Acquire) {
            eprintln!(
                "error: Snapit is already running but not responding. Quit it, or end the \"snapit\" process, then open Snapit again."
            );
            std::process::exit(1);
        }
    });
}

fn has_flag(arguments: &[String], flag: &str) -> bool {
    arguments.iter().any(|argument| argument == flag)
}

fn run_flags(app: &AppHandle, arguments: &[String]) {
    if has_flag(arguments, CAPTURE_FLAG) {
        capture::trigger(app);
    } else if has_flag(arguments, CAPTURE_SCREEN_FLAG) {
        capture::copy_screen(app);
    }
}

/// A broken config is reported and replaced by defaults, without touching the file or autostart.
fn load_config(app: &AppHandle) -> tauri::Result<config::Config> {
    let directory = app.path().app_config_dir()?;

    let config = match config::load(&directory) {
        Ok(config) => {
            autostart::init(app, &directory, config.clone());
            config
        }
        Err(message) => {
            dialog::show_error(
                app,
                &format!("Ignoring broken settings, using defaults.\n{message}"),
            );
            config::Config::default()
        }
    };

    hotkey::init(app, &config.hotkey, &directory)?;

    Ok(config)
}

pub fn run() {
    exit_if_stuck_forwarding();

    let app = tauri::Builder::default()
        // must come first: a second launch forwards its args here and exits
        .plugin(tauri_plugin_single_instance::init(on_second_instance))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(Shots::default())
        .manage(CaptureGuard::default())
        .manage(output::OutputLock::default())
        .register_uri_scheme_protocol(overlay::SHOT_SCHEME, |context, request| {
            overlay::serve_shot(context.app_handle(), &request)
        })
        .on_window_event(on_window_event)
        .invoke_handler(tauri::generate_handler![
            overlay::close_overlays,
            capture::allow_screenshots,
            output::choose_save_folder,
            settings::preferences,
            settings::open_hotkey,
            tray::toggle_start_at_login,
            output::copy_png,
            output::save_png,
            hotkey::hotkey_info,
            hotkey::set_hotkey
        ])
        .setup(|app| setup(app.handle()).map_err(Into::into))
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app, event| {
        // keep running in the tray when the last overlay closes
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
}

fn setup(app: &AppHandle) -> tauri::Result<()> {
    STARTED.store(true, Ordering::Release);

    // tray icon only, no Dock icon
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory)?;

    load_config(app)?;
    tray::build(app)?;

    run_flags(app, &std::env::args().collect::<Vec<_>>());

    Ok(())
}

fn on_second_instance(
    app: &AppHandle,
    arguments: Vec<String>,
    _working_directory: String,
) {
    // Any local program can write to the macOS single-instance socket; don't let it
    // take silent screenshots with Snapit's Screen Recording permission. Mac users have the tray item.
    #[cfg(target_os = "macos")]
    if has_flag(&arguments, CAPTURE_SCREEN_FLAG) {
        return;
    }
    if has_flag(&arguments, CAPTURE_FLAG) || has_flag(&arguments, CAPTURE_SCREEN_FLAG) {
        run_flags(app, &arguments);
    } else if let Err(error) = settings::open_preferences(app) {
        // opening Snapit again (app icon, app menu) while it runs shows its settings
        dialog::show_error(app, &error.to_string());
    }
}

fn on_window_event(window: &tauri::Window, event: &WindowEvent) {
    if let WindowEvent::Destroyed = event {
        overlay::on_window_destroyed(window.app_handle(), window.label());
        settings::on_window_destroyed(window.app_handle(), window.label());
    }
}
