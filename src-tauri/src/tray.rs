use tauri::{
    AppHandle,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::TrayIconBuilder,
};

use crate::{
    autostart, capture,
    dialog::{show_error, to_message},
    settings,
};

const TRAY_ICON_PNG: &[u8] = include_bytes!("../icons/128x128@2x.png");

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let item =
        |id: &str, label: &str| MenuItem::with_id(app, id, label, true, None::<&str>);

    let capture = item("capture", "Capture")?;
    let copy_screen = item("screen", "Copy screen")?;
    let change_hotkey = item("hotkey", "Change hotkey…")?;
    let quit = item("quit", "Quit")?;
    let start_at_login = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start at login",
        true,
        autostart::is_enabled(app),
        None::<&str>,
    )?;

    let menu = Menu::with_items(
        app,
        &[
            &capture,
            &copy_screen,
            &change_hotkey,
            &start_at_login,
            &quit,
        ],
    )?;
    TrayIconBuilder::with_id("tray")
        .icon(tray_icon()?)
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "capture" => capture::trigger(app),
            "screen" => capture::copy_screen(app),
            "hotkey" => open_settings(app),
            "autostart" => {
                let _ = start_at_login.set_checked(autostart::toggle(app));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    Ok(())
}

/// The default icon is the bundle's first PNG (32px), blurry on HiDPI. The 256px file
/// is a palette PNG that `include_image!` rejects, so decode it to RGBA.
fn tray_icon() -> tauri::Result<Image<'static>> {
    let rgba = image::load_from_memory(TRAY_ICON_PNG)
        .map_err(|error| tauri::Error::Anyhow(error.into()))?
        .into_rgba8();
    let (width, height) = rgba.dimensions();
    Ok(Image::new_owned(rgba.into_raw(), width, height))
}

fn open_settings(app: &AppHandle) {
    if let Err(error) = settings::open(app) {
        show_error(app, &to_message(error));
    }
}
