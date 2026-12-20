# Snapit

A free, open-source screenshot tool for macOS and Linux. Press one key, the screen freezes, drag a box, draw on it, then copy or save it.

![Snapit selection with a red box, an arrow, a note and a highlight](docs/public/images/draw.png)

**[⬇ Download Snapit](https://github.com/ngtrthvu3007/snapit/releases)** · [What's new](https://ngtrthvu3007.github.io/snapit/docs/changelog)

**Website and docs:** [ngtrthvu3007.github.io/snapit](https://ngtrthvu3007.github.io/snapit/) · [Hướng dẫn tiếng Việt](https://ngtrthvu3007.github.io/snapit/docs/vi/)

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
- **Linux (Wayland):** Wayland is the newer Linux display system and Ubuntu's default ([what's that?](https://en.wikipedia.org/wiki/Wayland_(protocol))); apps can't own global keys there. Bind a key to `snapit --capture` (and, if you like, another to `snapit --capture-screen`) in your desktop's keyboard settings. GNOME asks once for screenshot permission; allow it.

Each release has a `SHA256SUMS` file to check your download: `sha256sum -c SHA256SUMS --ignore-missing` (macOS: `shasum -a 256 -c …`).

Step by step: [Install guide](docs/install.md).

## Use

| Do this               | Key                                                        |
| --------------------- | ---------------------------------------------------------- |
| Start a capture       | <kbd>⌘ ⇧ 2</kbd> on macOS, <kbd>PrintScreen</kbd> on Linux |
| Select the whole screen | <kbd>⌘ A</kbd> / <kbd>Ctrl A</kbd> |
| Copy the selection    | <kbd>⌘ C</kbd> / <kbd>Ctrl C</kbd>                         |
| Save it as a PNG      | <kbd>⌘ S</kbd> / <kbd>Ctrl S</kbd>                         |
| Undo the last drawing | <kbd>⌘ Z</kbd> / <kbd>Ctrl Z</kbd>                         |
| Cancel                | <kbd>Esc</kbd>                                             |

- Drag to select; pull an edge or corner to resize, drag inside to move.
- The toolbar under the selection has pen, line, arrow, rectangle, highlighter and text, 8 colors and a custom one.
- `snapit --capture-screen` (or **Copy screen** in the tray) copies the whole screen and saves it to Pictures, without selecting; on Linux, bind it to a key in your system settings (on macOS only the tray item works, so other programs can't use Snapit to take screenshots silently).
- After a copy, a notification says the picture is on the clipboard (and where the file went for **Copy screen**).
- The tray icon has **Capture**, **Copy screen**, **Change hotkey…**, **Save folder…**, **Start at login** and **Quit**.

More: [How to use](docs/usage.md) · [Troubleshooting](docs/troubleshooting.md) · [Changelog](docs/changelog.md).

## Your computer, your settings

Snapit never connects to the internet. Besides the screenshots you save, it keeps a small settings file and a Start at login entry. [What Snapit does on your computer](docs/your-computer.md) lists every file and permission, how to change each one and how to remove Snapit completely. See also [Privacy](docs/privacy.md) and [Security](docs/security.md).

## Found a bug?

Please [open an issue](https://github.com/ngtrthvu3007/snapit/issues/new/choose), even a small one: say what you did, what you expected and what happened. Security problems go privately through [SECURITY.md](SECURITY.md).

## Build from source

Needs Rust (stable) and Node 22+. On Ubuntu, install the system libraries in the [technical notes](docs/technical.md#running-in-development) first.

```sh
npm install
npm run tauri dev                                 # run the app
npm test                                          # TypeScript tests
cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests
npm run tauri build                               # installers in src-tauri/target/release/bundle
```

Architecture, tests and the release process: [Technical notes](docs/technical.md). Pull requests are welcome.

## License

[MIT](LICENSE) © 2026 ngtrthvu. Snapit is a personal project by ngtrthvu.
