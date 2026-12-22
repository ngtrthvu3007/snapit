//! Wayland capture. The portal returns one picture of the whole desktop. xcap cuts monitors
//! out of it with X11 coordinates, which at 125% or 150% are smaller than the picture, so part
//! of the screen goes missing. Here each monitor is cut by its share of the desktop instead.
//! GNOME draws that picture at the highest scale of all monitors, so a monitor at a lower
//! scale comes out bigger than it is and is shrunk back to its own pixels.

use ashpd::desktop::{ResponseError, screenshot::Screenshot};
use image::{RgbaImage, imageops};
use tauri::{AppHandle, Url};

use crate::dialog::to_message;

pub struct Screen {
    pub image: RgbaImage,
    /// Middle of the monitor in window coordinates. Wayland ignores window positions, so this
    /// only tells the overlay which monitor to go fullscreen on.
    pub center: (i32, i32),
    /// The monitor's size in window coordinates. Must be exact: the overlay can't be resized,
    /// so it keeps this size even in fullscreen.
    pub size: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Area {
    fn new(left: i32, top: i32, width: u32, height: u32) -> Self {
        Self {
            left: left.into(),
            top: top.into(),
            right: f64::from(left) + f64::from(width),
            bottom: f64::from(top) + f64::from(height),
        }
    }

    fn around(areas: &[Self]) -> Option<Self> {
        areas.iter().copied().reduce(|one, two| Self {
            left: one.left.min(two.left),
            top: one.top.min(two.top),
            right: one.right.max(two.right),
            bottom: one.bottom.max(two.bottom),
        })
    }

    /// The same part of the desktop when `from` is stretched onto `to`.
    // ponytail: xcap truncates coordinates, so with monitors of different sizes at a fractional
    // scale an edge can be off by a pixel; read RandR directly if anyone notices
    fn rescale(self, from: Self, to: Self) -> Self {
        let horizontal = (to.right - to.left) / (from.right - from.left);
        let vertical = (to.bottom - to.top) / (from.bottom - from.top);
        Self {
            left: to.left + (self.left - from.left) * horizontal,
            top: to.top + (self.top - from.top) * vertical,
            right: to.left + (self.right - from.left) * horizontal,
            bottom: to.top + (self.bottom - from.top) * vertical,
        }
    }

    fn center(self) -> (i32, i32) {
        (
            ((self.left + self.right) / 2.0) as i32,
            ((self.top + self.bottom) / 2.0) as i32,
        )
    }

    fn contains(self, (x, y): (i32, i32)) -> bool {
        (self.left..self.right).contains(&x.into())
            && (self.top..self.bottom).contains(&y.into())
    }

    fn size(self) -> (u32, u32) {
        (
            (self.right - self.left).round() as u32,
            (self.bottom - self.top).round() as u32,
        )
    }

    fn crop(self, picture: &RgbaImage) -> RgbaImage {
        let [left, top, right, bottom] = [self.left, self.top, self.right, self.bottom]
            .map(|edge| edge.round() as u32);
        imageops::crop_imm(picture, left, top, right - left, bottom - top).to_image()
    }
}

/// One screen per monitor, in the same order. None when this isn't Wayland or the portal
/// doesn't work, so the caller falls back to xcap (X11, wlroots without a portal).
pub fn capture(
    app: &AppHandle,
    monitors: &[xcap::Monitor],
) -> Result<Option<Vec<Screen>>, String> {
    if std::env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland") {
        return Ok(None);
    }

    let areas = monitors
        .iter()
        .map(|monitor| {
            Ok(Area::new(
                monitor.x()?,
                monitor.y()?,
                monitor.width()?,
                monitor.height()?,
            ))
        })
        .collect::<Result<Vec<_>, xcap::XCapError>>()
        .map_err(to_message)?;
    let window_areas = window_areas(app)?;
    let (Some(desktop), Some(windows)) =
        (Area::around(&areas), Area::around(&window_areas))
    else {
        return Ok(None);
    };
    let Some(picture) = portal_picture()? else {
        return Ok(None);
    };

    let pixels = Area::new(0, 0, picture.width(), picture.height());
    let physical = physical_sizes();
    let screens = areas
        .iter()
        .zip(monitors)
        .map(|(area, monitor)| {
            let window = area.rescale(desktop, windows);
            let center = window.center();
            let mut image = area.rescale(desktop, pixels).crop(&picture);
            let own = monitor
                .name()
                .ok()
                .and_then(|name| physical.get(&name).copied());
            if let Some((width, height)) =
                own.and_then(|size| fit(image.dimensions(), size))
            {
                image = imageops::resize(
                    &image,
                    width,
                    height,
                    imageops::FilterType::CatmullRom,
                );
            }
            Screen {
                image,
                center,
                size: window_areas
                    .iter()
                    .find(|monitor| monitor.contains(center))
                    .unwrap_or(&window)
                    .size(),
            }
        })
        .collect();
    Ok(Some(screens))
}

/// Each monitor's real pixels by its name, which X11 and Wayland share. Empty if the
/// compositor won't say, and then the pictures just keep the highest scale.
fn physical_sizes() -> std::collections::HashMap<String, (u32, u32)> {
    let Ok(connection) = libwayshot_xcap::WayshotConnection::new() else {
        return Default::default();
    };
    connection
        .get_all_outputs()
        .iter()
        .map(|output| {
            let size = output.physical_size;
            (output.name.clone(), (size.width, size.height))
        })
        .collect()
}

/// The monitor's own size when the cut is bigger, turned to match a rotated cut (Wayland
/// reports the panel's size unrotated). None when there's nothing to shrink.
fn fit(
    (width, height): (u32, u32),
    (own_width, own_height): (u32, u32),
) -> Option<(u32, u32)> {
    let own = if (width > height) == (own_width > own_height) {
        (own_width, own_height)
    } else {
        (own_height, own_width)
    };
    (own.0 < width).then_some(own)
}

/// The monitors in window coordinates; xcap's are divided by the scale once too often on GNOME.
fn window_areas(app: &AppHandle) -> Result<Vec<Area>, String> {
    let areas = app
        .available_monitors()
        .map_err(to_message)?
        .iter()
        .map(|monitor| {
            let scale = monitor.scale_factor();
            let position = monitor.position().to_logical::<i32>(scale);
            let size = monitor.size().to_logical::<u32>(scale);
            Area::new(position.x, position.y, size.width, size.height)
        })
        .collect();
    Ok(areas)
}

fn portal_picture() -> Result<Option<RgbaImage>, String> {
    let response = tauri::async_runtime::block_on(async {
        Screenshot::request()
            .interactive(false)
            .send()
            .await?
            .response()
    });
    let uri = match response {
        Ok(screenshot) => screenshot.uri().as_str().to_owned(),
        // don't let the fallback ask the same question again
        Err(error @ ashpd::Error::Response(ResponseError::Cancelled)) => {
            return Err(to_message(error));
        }
        Err(error) => {
            eprintln!("error: screenshot portal: {error}");
            return Ok(None);
        }
    };

    let path = Url::parse(&uri)
        .ok()
        .and_then(|url| url.to_file_path().ok())
        .ok_or_else(|| format!("Unexpected screenshot location: {uri}"))?;
    let picture = image::open(&path);
    // the desktop saved it to Pictures; Snapit only needed a look
    let _ = std::fs::remove_file(&path);
    Ok(Some(picture.map_err(to_message)?.into_rgba8()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_scale_keeps_the_whole_screen() {
        // 1920×1080 at 125%: X11 says 1536×864, the picture has every pixel
        let screen = Area::new(0, 0, 1536, 864);
        let pixels = Area::new(0, 0, 1920, 1080);
        assert_eq!(screen.rescale(screen, pixels), pixels);
    }

    #[test]
    fn lower_scale_monitor_shrinks_to_its_own_pixels() {
        // 1920×1080 at 100% next to a 150% monitor: the picture gives it 2880×1620
        assert_eq!(fit((2880, 1620), (1920, 1080)), Some((1920, 1080)));
        // the monitor with the highest scale already matches
        assert_eq!(fit((1920, 1080), (1920, 1080)), None);
        // a portrait monitor: Wayland still says 1920×1080
        assert_eq!(fit((1620, 2880), (1920, 1080)), Some((1080, 1920)));
    }

    #[test]
    fn second_monitor_gets_its_own_part() {
        let areas = [Area::new(-1536, 0, 1536, 864), Area::new(0, 0, 1536, 864)];
        let desktop = Area::around(&areas).unwrap();
        let picture = RgbaImage::from_fn(3840, 1080, |x, _| {
            image::Rgba([if x < 1920 { 1 } else { 2 }, 0, 0, 255])
        });
        let pixels = Area::new(0, 0, 3840, 1080);

        for (area, color) in areas.iter().zip([1, 2]) {
            let image = area.rescale(desktop, pixels).crop(&picture);
            assert_eq!(image.dimensions(), (1920, 1080));
            assert!(image.pixels().all(|pixel| pixel[0] == color));
        }
    }
}
