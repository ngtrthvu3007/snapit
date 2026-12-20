use std::{
    fs::OpenOptions,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use chrono::{Local, NaiveDateTime};
use tauri::{
    AppHandle, Manager,
    image::Image,
    ipc::{InvokeBody, Request},
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

use crate::{
    config,
    dialog::{notify, show_error, to_message},
    overlay::{destroy_overlays, hide_overlays, show_overlays},
};

const PNG_EXTENSION: &str = "png";
const FILENAME_FORMAT: &str = "Snapit_%Y-%m-%d_%H-%M-%S.png";
const BAD_BODY_MESSAGE: &str = "expected PNG bytes";
pub(crate) const COPIED_TITLE: &str = "Screenshot copied";
const PASTE_HINT: &str = "Paste it anywhere.";

/// Copy and Save both act on every overlay, so they share one lock.
#[derive(Default)]
pub struct OutputLock(Mutex<()>);

impl OutputLock {
    pub fn try_lock(&self) -> Option<MutexGuard<'_, ()>> {
        self.0.try_lock().ok()
    }
}

pub fn default_filename(time: NaiveDateTime) -> String {
    time.format(FILENAME_FORMAT).to_string()
}

/// The page sends a raw body, or a JSON byte array when Tauri falls back to postMessage.
pub(crate) fn png_body(body: &InvokeBody) -> Result<Vec<u8>, String> {
    match body {
        InvokeBody::Raw(bytes) => Ok(bytes.clone()),
        InvokeBody::Json(value) => {
            serde_json::from_value(value.clone()).map_err(|_| BAD_BODY_MESSAGE.into())
        }
    }
}

/// GTK's save dialog doesn't add the extension; "foo" must still become "foo.png".
pub(crate) fn with_png_extension(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(PNG_EXTENSION))
    {
        return path;
    }

    let mut name = path.into_os_string();
    name.push(".");
    name.push(PNG_EXTENSION);
    name.into()
}

/// Copies the PNG to the clipboard, then closes the overlays. On error they stay open and
/// the page shows it (an overlay would cover a system dialog). async → off the main thread.
#[tauri::command]
pub async fn copy_png(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let output = app.state::<OutputLock>();
    let Some(_lock) = output.try_lock() else {
        return Ok(());
    };
    let png = png_body(request.body())?;

    let image = image::load_from_memory(&png)
        .map_err(to_message)?
        .into_rgba8();
    let (width, height) = image.dimensions();

    app.clipboard()
        .write_image(&Image::new_owned(image.into_raw(), width, height))
        .map_err(|error| format!("Copy failed: {error}"))?;

    destroy_overlays(&app);
    notify(&app, COPIED_TITLE, PASTE_HINT);
    Ok(())
}

/// The folder picked with "Save folder…", else Pictures.
fn save_directory(app: &AppHandle) -> Result<PathBuf, String> {
    let picked = app
        .path()
        .app_config_dir()
        .ok()
        .and_then(|directory| config::load(&directory).ok())
        .and_then(|config| config.save_folder);
    match picked {
        Some(folder) => Ok(folder),
        None => app.path().picture_dir().map_err(to_message),
    }
}

/// The tray's "Save folder…": asks for a folder and remembers it in the config.
pub fn pick_save_folder(app: &AppHandle) {
    let app = app.clone();
    folder_dialog(&app).pick_folder(move |picked| {
        let Some(picked) = picked else { return };
        match picked.into_path().map_err(to_message).and_then(|folder| {
            remember_save_folder(&app, &folder)?;
            Ok(folder)
        }) {
            Ok(folder) => {
                notify(&app, "Save folder changed", &folder.display().to_string())
            }
            Err(message) => show_error(&app, &message),
        }
    });
}

/// The settings window's "Change…": same as the tray item, returns the new folder (None on cancel).
#[tauri::command]
pub async fn choose_save_folder(app: AppHandle) -> Result<Option<String>, String> {
    let Some(picked) = folder_dialog(&app).blocking_pick_folder() else {
        return Ok(None);
    };
    let folder = picked.into_path().map_err(to_message)?;
    remember_save_folder(&app, &folder)?;
    Ok(Some(folder.display().to_string()))
}

pub fn save_folder_label(app: &AppHandle) -> String {
    save_directory(app)
        .map(|folder| folder.display().to_string())
        .unwrap_or_default()
}

fn folder_dialog(app: &AppHandle) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file().set_title("Save screenshots to");
    match save_directory(app) {
        Ok(current) => dialog.set_directory(current),
        Err(_) => dialog,
    }
}

fn remember_save_folder(app: &AppHandle, folder: &Path) -> Result<(), String> {
    let directory = app.path().app_config_dir().map_err(to_message)?;
    let updated = config::updated(config::load(&directory), |config| {
        config.save_folder = Some(folder.to_path_buf());
    });
    config::save(&directory, &updated)
        .map_err(|error| format!("Could not change the save folder: {error}"))
}

/// Quick snapshot: writes `Snapit_<time>.png` to the save folder.
pub(crate) fn save_to_folder(
    app: &AppHandle,
    image: &image::RgbaImage,
) -> Result<PathBuf, String> {
    let directory = save_directory(app)?;
    std::fs::create_dir_all(&directory).map_err(|error| save_error(&directory, error))?;

    let path = directory.join(default_filename(Local::now().naive_local()));
    image
        .save(&path)
        .map_err(|error| format!("Could not save {}: {error}", path.display()))?;
    Ok(path)
}

/// Hides the overlays so they don't cover the dialog, asks where to save, writes the file.
/// Saved → overlays close; cancelled or failed → they reappear with drawings intact.
/// Returns false on cancel.
#[tauri::command]
pub async fn save_png(app: AppHandle, request: Request<'_>) -> Result<bool, String> {
    let output = app.state::<OutputLock>();
    let Some(_lock) = output.try_lock() else {
        return Ok(false);
    };
    let png = png_body(request.body())?;

    hide_overlays(&app);
    let result = ask_and_write(&app, &png);

    match result {
        Ok(true) => destroy_overlays(&app),
        _ => show_overlays(&app),
    }

    result
}

fn ask_and_write(app: &AppHandle, png: &[u8]) -> Result<bool, String> {
    let file_name = default_filename(Local::now().naive_local());
    let mut dialog = app
        .dialog()
        .file()
        .set_file_name(file_name)
        .add_filter("PNG", &[PNG_EXTENSION]);

    if let Ok(directory) = save_directory(app) {
        dialog = dialog.set_directory(directory);
    }

    let Some(picked) = dialog.blocking_save_file() else {
        return Ok(false);
    };

    write_png(picked.into_path().map_err(to_message)?, png)?;
    Ok(true)
}

pub(crate) fn write_png(picked: PathBuf, png: &[u8]) -> Result<(), String> {
    let path = with_png_extension(picked.clone());
    if path == picked {
        // the dialog already confirmed this exact path
        return std::fs::write(&path, png).map_err(|error| save_error(&path, error));
    }

    // the dialog only checked the name without .png, so this path must be new
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                format!(
                    "{} already exists. Choose a different name or select the full PNG filename to replace it.",
                    path.display()
                )
            } else {
                save_error(&path, error)
            }
        })?;
    file.write_all(png)
        .map_err(|error| save_error(&path, error))
}

fn save_error(path: &Path, error: io::Error) -> String {
    format!("Could not save {}: {error}", path.display())
}
