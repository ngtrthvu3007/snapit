---
description: "Snapit technical notes: Tauri 2 architecture, capture flow, the fragile parts, running, testing and releasing."
---

# Technical notes

For anyone about to read or change the code. For using the app, see [How to use](./usage.md).

## Overview

Snapit is a Tauri 2 app. Rust handles screen capture, windows, shortcuts, the clipboard and files. The web side (plain TypeScript, no framework) handles selecting and drawing on a `<canvas>`.

The app lives in the tray. Its only other windows are the overlays, the hotkey window, a small settings window (shown when Snapit is opened again while it runs) and, on Wayland, an "Allow screenshots" window. One capture goes like this:

```
hotkey / tray → Capture / `snapit --capture`
  → Rust captures every monitor with xcap and keeps the PNGs in memory
  → one borderless, always-on-top overlay per monitor: `index.html?monitor=<n>`
  → the page loads its frozen image from `shot://localhost/<n>`
  → the user selects and draws
  → the page composes the crop + annotations at native resolution into a PNG
  → it sends the PNG to Rust: `copy_png` (clipboard) or `save_png` (save dialog)
  → Rust closes the overlays and releases the capture
```

`snapit --capture-screen` and tray → **Copy screen** skip the overlay: Rust captures the primary monitor, saves it to the save folder (`save_folder` in the config, else Pictures) and writes it to the clipboard directly. Both copy paths end with a desktop notification. On macOS a second launch with `--capture-screen` is ignored: any local program can reach the single-instance socket, and it must not get silent screenshots through Snapit's Screen Recording permission. The `shot://` protocol only answers CORS for Snapit's own pages.

**Why freeze first, then select**, instead of a transparent layer over the live screen: transparent windows are fragile on Linux, and Wayland only allows capture through the portal. Capturing once and showing a still image behaves the same everywhere.

## Code layout

```
src/                     web pages: capture overlay and hotkey window
  main.ts                overlay startup, copy/save, overlay shortcuts
  editor.ts              selection + annotation state, pointer handling
  renderer.ts            draws the frozen screen, selection, frame, size label
  geometry.ts            Point / Rect / Offset, edge hit-testing, dragging, clamping
  shapes.ts              annotation model and how each tool draws
  text-input.ts          floating text box over the canvas
  toolbar.ts             toolbar and its placement
  export.ts              composes the exported image at native resolution
  settings.ts            "Change hotkey…" window
  accelerator.ts         key press → shortcut string like "Command+Shift+Digit2"
  ipc.ts                 every call into Rust: command names and the `shot://` URL
  keyboard.ts, dom.ts    shared keyboard and DOM helpers
  notice.ts              error messages inside the overlay
  constants.ts           every number, color, size and icon

src-tauri/src/
  lib.rs                 only wires modules together: plugins, commands, events
  capture.rs             screen capture, `Shots`, `CaptureGuard`, macOS permission
  wayland.rs             Wayland capture: one portal picture, cut into monitors
  overlay.rs             open/close/hide/show overlays, the `shot://` scheme
  output.rs              `copy_png`, `save_png`, `OutputLock`, the save folder
  hotkey.rs              global shortcut, changing it at runtime
  settings.rs            hotkey, settings and "Allow screenshots" windows (all `settings.html`)
  tray.rs                tray menu
  autostart.rs           start at login
  config.rs              reads and writes config.json
  dialog.rs              error dialog
  tests/                 Rust unit tests

tests/                   TypeScript unit tests (Vitest)
dev/                     browser previews that run without Tauri
docs/                    these docs (VitePress)
web/                     landing page
```

Pure logic (rect math, toolbar placement, export size, shortcut strings) doesn't touch the DOM, so Vitest covers it.

## Things to know before changing code

- **One capture at a time.** `CaptureGuard` is held from the key press until the overlays close. Every exit path (capture error, overlay failed to open, Alt+F4, page error at startup) must go through `release_capture`, or the capture key stays dead until the app restarts. The capture itself runs under `capture::within` with a 30 s limit: the Wayland portal can block forever on an unanswered permission prompt. Likewise a second launch gives up after 20 s if it never reaches `setup` (`exit_if_stuck_forwarding` in `lib.rs`): the single-instance plugin waits on the D-Bus reply with no limit, so a frozen or Ctrl+Z-stopped instance would otherwise leave one hung process per key press.
- **Copy and Save share `OutputLock`.** Both act on every overlay, so with several monitors only one export runs at a time.
- **Overlay labels** are `overlay-<capture>-<monitor>`. The capture number keeps a late "destroyed" event from the previous capture from releasing the new one. The page learns its monitor from `?monitor=` in its URL.
- **Resolution:** images in memory are real pixels, page coordinates are CSS px. `editor.scale` (`width`/`height` per axis, read live because the window can resize after showing) converts between them. On export the crop origin is rounded so images stay sharp at 1.25× / 1.5×.
- **Errors while an overlay is showing** go through `showNotice` inside the overlay, because the overlay covers system dialogs.
- **Saving:** Rust hides the overlays → opens the dialog → closes them once saved; on cancel or error the overlays come back with the drawing intact. GTK doesn't add the extension, so `foo` is saved as `foo.png`, and only if that file doesn't exist yet.
- **CSP** in `tauri.conf.json` only allows images from `'self'` and `shot:`, and IPC through `ipc:`. A new kind of resource needs a matching CSP entry.
- **macOS:** overlays sit at window level 1000 to cover the menu bar and Dock; the app runs as an Accessory, so there is no Dock icon. Screen Recording permission is tied to the app's signature, so unsigned builds may lose it after every reinstall.
- **Wayland:** no global shortcuts (users bind `snapit --capture` themselves), no window positioning (overlays go fullscreen on the builder to land on the right monitor). `wayland.rs` asks the portal for one picture of the whole desktop and cuts each monitor out by its share, because xcap cuts with X11 coordinates and loses part of the screen at 125% or 150%. If the portal doesn't work, xcap is the fallback. The portal only asks "allow screenshots?" while a Snapit window has focus, so a failed capture on Wayland opens the "Allow screenshots" window (`capture::report`). That's needed outside the snap too: GNOME asks a .deb started from the menu or at login, but not one started from a terminal.
- **Snap** (`snap/snapcraft.yaml`, strict, `core24` + the gnome extension): the shell's screenshot API is blocked, so xcap uses the portal. Build with `snapcraft pack`; it builds from committed files only.
- **Dev builds never register a login item**; only release builds start at login.

## Config

`config.json` lives in the app's config folder (paths in [Troubleshooting](./troubleshooting.md)):

```json
{ "hotkey": "CommandOrControl+Shift+2", "autostart_initialized": true, "save_folder": null }
```

- No file → defaults, treated as the first run (autostart gets turned on).
- Invalid file → error message, defaults for this run, the file is **not** overwritten and autostart is left alone.
- `hotkey` uses the global-shortcut plugin syntax; the "Change hotkey…" window writes it for you.
- `save_folder` is set by "Save folder…" (tray or settings window); `null` means Pictures.

## Running in development

You need Rust (stable) and Node 22 or newer.

```sh
npm install
npm run tauri dev
```

Ubuntu also needs:

```sh
sudo apt install build-essential curl libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libxdo-dev libssl-dev libpipewire-0.3-dev libclang-dev libxcb1-dev \
  libxrandr-dev libdbus-1-dev libgbm-dev
```

Can't capture the screen (no permission, a VM)? You can still work on the UI: run `npm run dev` and open

- `http://localhost:1420/dev/preview.html`: the overlay editor on a fake 2× screen; add `?image=<path>` to use a real image.
- `http://localhost:1420/dev/settings-preview.html`: the hotkey window with a fake backend; add `?wayland` for the Wayland view.

The screenshots in these docs live in `docs/public/images/` and are taken from `dev/preview.html?image=…`.

## Tests and formatting

```sh
npm test                                            # TypeScript (Vitest)
cargo test --manifest-path src-tauri/Cargo.toml     # Rust
npm run format                                      # Prettier + rustfmt
```

Capture, clipboard, several monitors and Wayland need a try on real machines before every release.

## Docs and landing page

```sh
npm run docs:dev        # live docs while editing
npm run site:build      # landing page + docs into _site/
npm run site:preview    # serve _site at http://localhost:4173
```

A push to `main` that touches `web/` or `docs/` makes the Pages workflow build and publish the site.

## Releasing

The version lives only in `package.json`; `tauri.conf.json` reads it from there.

```sh
npm version 1.2.3          # updates package.json and tags v1.2.3
git push --follow-tags     # pushes the commit and the tag
```

GitHub Actions (`.github/workflows/release.yml`) runs the TypeScript and Rust tests, then builds a universal `.dmg`, a `.deb` and an `.AppImage` into a draft release, then a `checksums` job adds `SHA256SUMS` for every asset. Download them, install, and go through capture, draw, copy, save and capture again on macOS and Linux before clicking **Publish release**.

The Mac build is ad-hoc signed (`signingIdentity: "-"`): free, and it avoids the "app is damaged" error, but users still need "Open Anyway" the first time. Removing that step needs an Apple Developer ID.

Building locally:

```sh
npm run tauri build                                     # for this machine
npm run tauri build -- --target universal-apple-darwin  # Mac build for both Intel and Apple chips
```

Output lands in `src-tauri/target/…/release/bundle/`. A universal build needs `rustup target add aarch64-apple-darwin x86_64-apple-darwin`.
