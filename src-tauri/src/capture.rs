use std::{
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    time::Duration,
};

use image::{
    ExtendedColorType, ImageEncoder, RgbaImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use tauri::{AppHandle, Manager, WebviewWindow, image::Image};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[cfg(target_os = "linux")]
use crate::wayland;
use crate::{
    dialog::{notify, show_error, to_message},
    output::{COPIED_TITLE, OutputLock, save_to_folder},
    overlay, settings,
};

#[cfg(target_os = "macos")]
const PERMISSION_MESSAGE: &str = "Snapit needs Screen Recording permission. Enable it in System Settings → \
     Privacy & Security → Screen Recording, then restart Snapit.";
const NO_MONITORS_MESSAGE: &str = "No screen found to capture.";
/// Long enough to answer the desktop's "allow screenshots?" question the first time.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const TIMEOUT_MESSAGE: &str = "The screenshot took too long. If your desktop asked whether \
     Snapit may take screenshots, the question may be hidden behind other windows: allow it, then try again.";

/// One monitor's frozen image. Position and size are logical points; `png` is in native pixels.
pub struct Shot {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub png: Vec<u8>,
}

/// Current capture, one shot per monitor; empty when no overlay is open.
#[derive(Default)]
pub struct Shots(Mutex<Vec<Shot>>);

impl Shots {
    pub fn lock(&self) -> MutexGuard<'_, Vec<Shot>> {
        self.0.lock().expect("shots mutex poisoned")
    }
    pub fn png(&self, index: usize) -> Option<Vec<u8>> {
        self.lock().get(index).map(|shot| shot.png.clone())
    }
}

/// Held from the key press until the overlays close, so a second press can't overlap.
#[derive(Default)]
pub struct CaptureGuard(AtomicBool);

impl CaptureGuard {
    pub fn try_begin(&self) -> bool {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
    pub fn end(&self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Captures every monitor off the main thread, then opens the overlays on it.
pub fn trigger(app: &AppHandle) {
    let output = app.state::<OutputLock>();
    let Some(_lock) = output.try_lock() else {
        return;
    };
    if !app.state::<CaptureGuard>().try_begin() {
        return;
    }

    let app = app.clone();
    std::thread::spawn(move || capture_and_open(app));
}

/// Copies the primary monitor straight to the clipboard and saves it to the save folder, no overlay.
pub fn copy_screen(app: &AppHandle) {
    let output = app.state::<OutputLock>();
    let Some(_lock) = output.try_lock() else {
        return;
    };
    if !app.state::<CaptureGuard>().try_begin() {
        return;
    }

    let app = app.clone();
    std::thread::spawn(move || {
        let capture_app = app.clone();
        let result = within(CAPTURE_TIMEOUT, move || capture_primary(&capture_app))
            .and_then(|image| {
                // a failed save still leaves the copy, so it's reported in the notification
                let saved = save_to_folder(&app, &image);
                let (width, height) = image.dimensions();
                app.clipboard()
                    .write_image(&Image::new_owned(image.into_raw(), width, height))
                    .map_err(|error| format!("Copy failed: {error}"))?;
                Ok(saved)
            });
        app.state::<CaptureGuard>().end();

        match result {
            Ok(Ok(path)) => {
                notify(&app, COPIED_TITLE, &format!("Saved to {}", path.display()))
            }
            Ok(Err(message)) => notify(&app, COPIED_TITLE, &message),
            Err(message) => report(&app, &message),
        }
    });
}

// ponytail: primary monitor only; capture the one under the cursor if multi-monitor users ask
#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn capture_primary(app: &AppHandle) -> Result<RgbaImage, String> {
    ensure_permission()?;

    let monitors = xcap::Monitor::all().map_err(to_message)?;
    let primary = monitors
        .iter()
        .position(|monitor| monitor.is_primary().unwrap_or(false))
        .unwrap_or(0);
    let monitor = monitors.get(primary).ok_or(NO_MONITORS_MESSAGE)?;

    #[cfg(target_os = "linux")]
    if let Some(mut screens) = wayland::capture(app, &monitors)? {
        return Ok(screens.swap_remove(primary).image);
    }

    monitor.capture_image().map_err(to_message)
}

fn capture_and_open(app: AppHandle) {
    let capture_app = app.clone();
    let shots = match within(CAPTURE_TIMEOUT, move || capture_all(&capture_app)) {
        Ok(shots) => shots,
        Err(message) => return fail(&app, &message),
    };

    *app.state::<Shots>().lock() = shots;

    let main_thread_app = app.clone();
    let scheduled = app.run_on_main_thread(move || {
        if let Err(error) = overlay::open_overlays(&main_thread_app) {
            overlay::destroy_overlays(&main_thread_app);
            show_error(&main_thread_app, &to_message(error));
        }
    });

    if let Err(error) = scheduled {
        fail(&app, &to_message(error));
    }
}

fn fail(app: &AppHandle, message: &str) {
    overlay::release_capture(app);
    report(app, message);
}

/// In a strict snap on Wayland, screenshots go through the desktop portal. Its one-time
/// "allow screenshots?" question only shows while a Snapit window has focus, and the tray
/// has none, so a failed capture opens the "Allow screenshots" window instead of an error.
fn report(app: &AppHandle, message: &str) {
    let in_snap = std::env::var_os("SNAP").is_some();
    let wayland = std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland");
    if !(in_snap && wayland) {
        return show_error(app, message);
    }

    let main_thread_app = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(error) = settings::open_permission(&main_thread_app) {
            show_error(&main_thread_app, &to_message(error));
        }
    });
}

/// The "Allow" button: a throwaway capture while this window has focus lets the portal ask.
/// Once allowed, the window goes away and the real capture starts.
#[tauri::command]
pub async fn allow_screenshots(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<(), String> {
    let capture_app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        within(CAPTURE_TIMEOUT, move || capture_primary(&capture_app))
    })
    .await
    .map_err(to_message)??;

    let _ = window.destroy();
    trigger(&app);
    Ok(())
}

/// Runs a capture on its own thread and gives up after `timeout`.
/// The Wayland portal can wait forever for an unanswered permission prompt; without
/// this the capture guard stays taken and every later key press is silently ignored.
/// A capture that finishes after the timeout is dropped, so no overlay opens out of nowhere.
pub(crate) fn within<T: Send + 'static>(
    timeout: Duration,
    capture: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(capture());
    });
    match receiver.recv_timeout(timeout) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(TIMEOUT_MESSAGE.into()),
        Err(RecvTimeoutError::Disconnected) => Err("The screenshot failed.".into()),
    }
}

/// No monitors means no overlay ever opens and the capture never releases, so it's an error.
pub(crate) fn require_monitors(shots: Vec<Shot>) -> Result<Vec<Shot>, String> {
    if shots.is_empty() {
        Err(NO_MONITORS_MESSAGE.into())
    } else {
        Ok(shots)
    }
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn capture_all(app: &AppHandle) -> Result<Vec<Shot>, String> {
    ensure_permission()?;

    let monitors = xcap::Monitor::all().map_err(to_message)?;

    #[cfg(target_os = "linux")]
    if let Some(screens) = wayland::capture(app, &monitors)? {
        let shots = screens
            .iter()
            .map(|screen| {
                Ok(Shot {
                    left: screen.center.0,
                    top: screen.center.1,
                    width: screen.size.0,
                    height: screen.size.1,
                    png: encode_png_fast(&screen.image)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        return require_monitors(shots);
    }

    let shots = monitors
        .iter()
        .map(capture_monitor)
        .collect::<Result<Vec<_>, String>>()?;

    require_monitors(shots)
}

fn capture_monitor(monitor: &xcap::Monitor) -> Result<Shot, String> {
    let image = monitor.capture_image().map_err(to_message)?;

    Ok(Shot {
        left: monitor.x().map_err(to_message)?,
        top: monitor.y().map_err(to_message)?,
        width: monitor.width().map_err(to_message)?,
        height: monitor.height().map_err(to_message)?,
        png: encode_png_fast(&image)?,
    })
}

/// Speed over size: the PNG only goes to the app's own webview.
fn encode_png_fast(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut png = Vec::new();
    let encoder = PngEncoder::new_with_quality(
        &mut png,
        CompressionType::Fast,
        FilterType::NoFilter,
    );

    encoder
        .write_image(
            image,
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(to_message)?;

    Ok(png)
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

fn ensure_permission() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    // SAFETY: both CoreGraphics functions take no arguments and are thread-safe
    unsafe {
        if !CGPreflightScreenCaptureAccess() {
            CGRequestScreenCaptureAccess();
            return Err(PERMISSION_MESSAGE.into());
        }
    }
    Ok(())
}
