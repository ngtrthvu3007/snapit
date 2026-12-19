# Snapit

A free, open-source screenshot tool for macOS and Linux. Press one key, the screen freezes, drag a box, draw on it, then copy or save it.

![Snapit selection with a red box, an arrow, a note and a highlight](docs/public/images/draw.png)

**Website and docs:** [ngtrthvu3007.github.io/snapit](https://ngtrthvu3007.github.io/snapit/)

## Install

Download the file for your system from [Releases](https://github.com/ngtrthvu3007/snapit/releases):

| System                                | File                      |
| ------------------------------------- | ------------------------- |
| macOS 13 or newer (Apple chip, Intel) | `Snapit_…_universal.dmg`  |
| Ubuntu, Debian                        | `Snapit_…_amd64.deb`      |
| Other Linux                           | `Snapit_…_amd64.AppImage` |

First run:

- **macOS:** the app is not signed yet. Open it once from **System Settings → Privacy & Security → Open Anyway**, then allow **Screen Recording** when asked.
- **Linux (X11):** works right away.
- **Linux (Wayland):** apps can't own global keys there. Bind a key to `snapit --capture` in your desktop's keyboard settings.

Step by step: [Install guide](docs/install.md).

## Use

| Do this               | Key                                                        |
| --------------------- | ---------------------------------------------------------- |
| Start a capture       | <kbd>⌘ ⇧ 2</kbd> on macOS, <kbd>PrintScreen</kbd> on Linux |
| Copy the selection    | <kbd>⌘ C</kbd> / <kbd>Ctrl C</kbd>                         |
| Save it as a PNG      | <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd>                         |
| Undo the last drawing | <kbd>⌘ Z</kbd> / <kbd>Ctrl Z</kbd>                         |
| Cancel                | <kbd>Esc</kbd>                                             |

- Drag to select; pull an edge or corner to resize, drag inside to move.
- The toolbar under the selection has pen, line, arrow, rectangle, highlighter and text, 8 colors and a custom one.
- The tray icon has **Capture**, **Change hotkey…**, **Start at login** and **Quit**.

More: [How to use](docs/usage.md) · [Troubleshooting](docs/troubleshooting.md).

## Build from source

Needs Rust (stable) and Node 22+. On Ubuntu, install the system libraries in the [technical notes](docs/technical.md#running-in-development) first.

```sh
npm install
npm run tauri dev                                 # run the app
npm test                                          # TypeScript tests
cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests
npm run tauri build                               # installers in src-tauri/target/release/bundle
```

Architecture, tests and the release process: [Technical notes](docs/technical.md).

## License

[MIT](LICENSE) © ngtrthvu
