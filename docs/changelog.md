# Changelog

Every version is on the [Releases page](https://github.com/ngtrthvu3007/snapit/releases), with the files to download.

## 1.0.1-beta.2 · December 20, 2026

- <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>A</kbd> selects the whole screen while it's frozen.
- **Copy screen** in the menu bar icon, or `snapit --capture-screen` on Linux, copies the main screen and saves it to Pictures without selecting.
- A notification confirms every copy, and says where a quick snapshot was saved.
- Security: release files come with `SHA256SUMS`; on macOS other programs can no longer trigger `--capture-screen`; tighter release build. Details in [Security](./security.md#review-december-2026).
- Dependency updates.

## 1.0.1-beta.1 · December 19, 2026

The first public beta.

- Press one key and every screen freezes: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> on macOS, <kbd>PrintScreen</kbd> on Linux, or a key you pick from the menu bar icon.
- Select an area, then move or resize it.
- Draw with pen, line, arrow, rectangle, highlighter and text, in 8 colours or your own; undo.
- Copy with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd> or save a PNG with <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, at the screen's real resolution.
- Starts at login; on Wayland, bind `snapit --capture` to a key.
- Downloads: universal `.dmg` for macOS 13+, `.deb` and `.AppImage` for Linux.
