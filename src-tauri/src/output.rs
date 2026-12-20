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
    dialog::{notify, to_message},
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

/// Quick snapshot: writes `Snapit_<time>.png` to the Pictures folder.
pub(crate) fn save_to_pictures(
    app: &AppHandle,
    image: &image::RgbaImage,
) -> Result<PathBuf, String> {
    let directory = app.path().picture_dir().map_err(to_message)?;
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

    if let Ok(pictures) = app.path().picture_dir() {
        dialog = dialog.set_directory(pictures);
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
