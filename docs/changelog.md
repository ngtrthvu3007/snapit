---
description: "What changed in each Snapit version, with links to the downloads."
---

# Changelog

You can download every version from the [Releases page](https://github.com/ngtrthvu3007/snapit/releases). Want to hear about new versions? Add the [releases feed](https://github.com/ngtrthvu3007/snapit/releases.atom) to your RSS reader.

## 1.0.1-beta.5 · December 22, 2026

- On Wayland at 125% or 150%, Snapit now captures the whole screen. Before, part of it could go missing.
- With two screens at different sizes (say 100% and 150%), each picture keeps its screen's real size instead of coming out too big.
- With more than one screen on Wayland, the screen flashes once instead of once per screen.
- On GNOME, Snapit installed from the `.deb` now asks "allow screenshots?" when it needs to, instead of showing "Cannot find required wayland protocol".
- Right-click no longer opens a menu that could throw your drawing away, and a drag can't get stuck following the mouse.
- Typing with an input method (Japanese, Chinese, Vietnamese…): Enter and Esc pick or cancel a suggestion instead of closing the text box.
- Changing the colour while typing also changes the text you're typing.
- A selection stays on one screen; this is now said in [How to use](./usage.md#capture).

## 1.0.1-beta.4 · December 20, 2026

- Pick where pictures go: click the Snapit icon → **Save folder…**. Save and Copy screen both use it.
- Opening Snapit again while it runs shows a small settings window: save folder, capture key and Start at login.

## 1.0.1-beta.3 · December 20, 2026

The first public beta.

- Press one key and your screen freezes: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> on macOS, <kbd>PrintScreen</kbd> on Linux, or a key you pick from the menu bar icon.
- Drag over what you want, then move it or change its size. <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>A</kbd> selects the whole screen.
- Draw with pen, line, arrow, box, highlighter and text, in 8 colours or your own. Undo anytime.
- Copy with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd> or save a picture with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, as sharp as your screen. A small message tells you when it's copied.
- **Copy screen** in the Snapit icon (or `snapit --capture-screen` on Linux): copies your whole screen and saves it to Pictures, no selecting. The message tells you where the file went.
- Opens by itself when you log in. On [Wayland](./install.md#setting-the-capture-key-on-wayland), set a key to run `snapit --capture`.
- If the Wayland "allow screenshots?" question goes unanswered, Snapit stops waiting after 30 seconds and tells you. If Snapit is frozen, opening it again gives up after 20 seconds instead of getting stuck too.
- Downloads: `.dmg` for Mac (macOS 13+), `.deb` and `.AppImage` for Linux, plus `SHA256SUMS` so you can [check them](./install.md#check-the-download-optional). On Linux, Snapit sits with the other tools (Utilities / Accessories) in your app menu.
- Safety checked before release: on a Mac, other programs can't make Snapit take screenshots. More in [Security](./security.md#review-december-2026).
