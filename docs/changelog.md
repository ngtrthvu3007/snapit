---
description: "What changed in each Snapit version, with links to the downloads."
---

# Changelog

You can download every version from the [Releases page](https://github.com/ngtrthvu3007/snapit/releases). Want to hear about new versions? Add the [releases feed](https://github.com/ngtrthvu3007/snapit/releases.atom) to your RSS reader.

## 1.0.1-beta.3 · December 20, 2026

- On Wayland, if the "allow screenshots?" question goes unanswered, Snapit now stops waiting after 30 seconds and tells you, instead of ignoring the capture key until you restart it.
- If Snapit is already running but frozen, opening it again (or pressing the capture key on Wayland) now gives up after 20 seconds instead of leaving a stuck process behind each time.
- A proper Snapit icon (the ring from the website) in the menu bar, the app list and the Dock, instead of the placeholder.
- On Linux, Snapit now sits with the other tools (Utilities / Accessories) in your app menu.

## 1.0.1-beta.2 · December 20, 2026

- <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>A</kbd> selects the whole screen.
- New **Copy screen** in the Snapit icon (or `snapit --capture-screen` on Linux): copies your whole screen and saves it to Pictures, no selecting.
- A small message tells you when a picture is copied, and where Copy screen saved it.
- Safer: downloads come with `SHA256SUMS` so you can check them, and on a Mac other programs can't make Snapit take screenshots anymore. More in [Security](./security.md#review-december-2026).
- Updated the parts Snapit is built on.

## 1.0.1-beta.1 · December 19, 2026

The first public beta.

- Press one key and your screen freezes: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> on macOS, <kbd>PrintScreen</kbd> on Linux, or a key you pick from the menu bar icon.
- Drag over what you want, then move it or change its size.
- Draw with pen, line, arrow, box, highlighter and text, in 8 colours or your own. Undo anytime.
- Copy with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd> or save a picture with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, as sharp as your screen.
- Opens by itself when you log in. On [Wayland](./install.md#setting-the-capture-key-on-wayland), set a key to run `snapit --capture`.
- Downloads: `.dmg` for Mac (macOS 13+), `.deb` and `.AppImage` for Linux.
