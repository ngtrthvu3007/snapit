use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    http::{Request, Response, StatusCode, header},
};

use crate::{
    capture::{CaptureGuard, Shot, Shots},
    output::OutputLock,
};

/// Overlay label: `overlay-<capture>-<monitor>`. The capture number keeps a late
/// "destroyed" event from a previous capture from hitting this one.
const LABEL_PREFIX: &str = "overlay-";
/// `shot://localhost/<monitor>` serves that monitor's frozen PNG.
pub const SHOT_SCHEME: &str = "shot";

static CAPTURE_NUMBER: AtomicU64 = AtomicU64::new(0);

fn is_overlay(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

fn overlay_windows(app: &AppHandle) -> impl Iterator<Item = WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| is_overlay(label))
        .map(|(_, window)| window)
}

/// One hidden borderless overlay per monitor; the page shows it once the image loads.
/// Must run on the main thread.
pub fn open_overlays(app: &AppHandle) -> tauri::Result<()> {
    let capture = CAPTURE_NUMBER.fetch_add(1, Ordering::Relaxed);
    let shots = app.state::<Shots>();

    for (index, shot) in shots.lock().iter().enumerate() {
        let label = format!("{LABEL_PREFIX}{capture}-{index}");
        let _window = overlay_builder(app, label, index, shot).build()?;

        #[cfg(target_os = "macos")]
        mac::raise_above_menu_bar(&_window);
    }

    Ok(())
}

fn overlay_builder<'app>(
    app: &'app AppHandle,
    label: String,
    monitor: usize,
    shot: &Shot,
) -> WebviewWindowBuilder<'app, tauri::Wry, AppHandle> {
    // the page loads `shot://localhost/<monitor>` from this query
    let page = WebviewUrl::App(format!("index.html?monitor={monitor}").into());
    let builder = WebviewWindowBuilder::new(app, label, page)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .visible_on_all_workspaces(true)
        // multi-monitor: the first drag on an unfocused overlay isn't swallowed
        .accept_first_mouse(true)
        .position(f64::from(shot.left), f64::from(shot.top))
        .inner_size(f64::from(shot.width), f64::from(shot.height))
        .visible(false);

    // Wayland ignores position; fullscreen on the builder targets the monitor at `position`
    #[cfg(target_os = "linux")]
    let builder = builder.fullscreen(true);

    builder
}

/// Closes every overlay and releases the capture so the hotkey works again.
#[tauri::command]
pub fn close_overlays(app: AppHandle) {
    let output = app.state::<OutputLock>();
    if let Some(_lock) = output.try_lock() {
        destroy_overlays(&app);
    }
}

pub fn destroy_overlays(app: &AppHandle) {
    overlay_windows(app).for_each(|window| drop(window.destroy()));
    release_capture(app);
}

/// Drops the frozen images and allows the next capture.
pub fn release_capture(app: &AppHandle) {
    app.state::<Shots>().lock().clear();
    app.state::<CaptureGuard>().end();
}

/// Overlay closed another way (Alt+F4, compositor): release the capture when the last one goes.
pub fn on_window_destroyed(app: &AppHandle, label: &str) {
    if is_overlay(label) && overlay_windows(app).all(|window| window.label() == label) {
        release_capture(app);
    }
}

/// Hides the overlays but keeps the capture (e.g. while the save dialog is open).
pub fn hide_overlays(app: &AppHandle) {
    overlay_windows(app).for_each(|window| drop(window.hide()));
}

/// Shows hidden overlays again and focuses one so shortcuts work.
pub fn show_overlays(app: &AppHandle) {
    let mut focused = false;

    for window in overlay_windows(app) {
        let _ = window.show();
        focused = focused || window.set_focus().is_ok();
    }
}

pub fn serve_shot(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let index: Option<usize> = request.uri().path().trim_start_matches('/').parse().ok();
    let png = index.and_then(|index| app.state::<Shots>().png(index));

    // CORS so the overlay can draw the image on a canvas and still export it (not tainted);
    // only Snapit's own pages get it
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|origin| origin.to_str().ok())
        .filter(|origin| is_own_origin(origin))
        .unwrap_or("null");
    let response = Response::builder()
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin)
        .header(header::VARY, "Origin");

    match png {
        Some(png) => response.header(header::CONTENT_TYPE, "image/png").body(png),
        None => response.status(StatusCode::NOT_FOUND).body(Vec::new()),
    }
    .expect("static response parts are valid")
}

/// The bundled frontend (tauri://localhost, http://tauri.localhost on Windows),
/// plus the Vite dev server in debug builds.
fn is_own_origin(origin: &str) -> bool {
    matches!(origin, "tauri://localhost" | "http://tauri.localhost")
        || (cfg!(debug_assertions) && origin == "http://localhost:1420")
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    /// NSScreenSaverWindowLevel: above the menu bar and Dock.
    const ABOVE_MENU_BAR_LEVEL: isize = 1000;

    pub fn raise_above_menu_bar(window: &tauri::WebviewWindow) {
        if let Ok(pointer) = window.ns_window() {
            // SAFETY: tauri returns a valid NSWindow pointer; we're on the main thread
            let ns_window: &NSWindow = unsafe { &*(pointer as *const NSWindow) };
            ns_window.setLevel(ABOVE_MENU_BAR_LEVEL);
            ns_window.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shot_cors_only_for_own_pages() {
        assert!(super::is_own_origin("tauri://localhost"));
        assert!(super::is_own_origin("http://tauri.localhost"));
        assert!(!super::is_own_origin("null"));
        assert!(!super::is_own_origin("https://example.com"));
    }
}
