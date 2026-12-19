use std::fmt::Display;

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

pub fn to_message(error: impl Display) -> String {
    error.to_string()
}

/// System error dialog, also printed to stderr (the only output with no window open).
/// Don't call while an overlay is showing: it covers every dialog.
pub fn show_error(app: &AppHandle, message: &str) {
    eprintln!("error: {message}");
    app.dialog()
        .message(message)
        .title("Snapit")
        .kind(MessageDialogKind::Error)
        .show(|_| {});
}
