# Snapit

A screenshot tool for macOS and Linux. Press a key and the screen freezes. Drag to select an area, mark it up, then copy it or save it as a PNG.

![Snapit selection with a red box, an arrow, a note and a highlight](docs/public/images/draw.png)

## Features

- **Freeze, then select.** The whole screen freezes the moment you press the key, so menus and tooltips stay put while you pick an area. Resize and move the selection by its edges.
- **Annotate.** Pen, line, arrow, rectangle, highlighter and text, in 8 colors or any custom one, with undo.
- **Copy or save.** <kbd>⌘/Ctrl C</kbd> puts the image on the clipboard; <kbd>⌘/Ctrl S</kbd> saves a PNG to Pictures without ever overwriting a file silently.
- **Real pixels.** Images come out at the screen's native resolution, Retina and fractional scaling included.
- **Stays out of the way.** Lives in the menu bar or tray, starts at login, works across several monitors, and the capture key can be changed at any time.

## Download

Grab the file for your machine from [Releases](../../releases/latest):

| Machine                         | File                      |
| ------------------------------- | ------------------------- |
| macOS 13+ (Apple chip or Intel) | `Snapit_…_universal.dmg`  |
| Ubuntu, Debian                  | `Snapit_…_amd64.deb`      |
| Any other Linux                 | `Snapit_…_amd64.AppImage` |

The [install guide](docs/install.md) covers the macOS permission prompt and setting the capture key on Wayland.

## Docs

- [Install](docs/install.md) · [How to use](docs/usage.md) · [Troubleshooting](docs/troubleshooting.md)
- [Technical notes](docs/technical.md): architecture, development setup, tests and releasing

A rendered version of the docs, with the landing page, is published on this repository's GitHub Pages.

## Development

You need Rust (stable) and Node 22+. On Ubuntu, install the system libraries listed in the [technical notes](docs/technical.md#running-in-development) first.

```sh
npm install --min-release-age=7
npm run tauri dev      # run the app
npm test               # TypeScript tests
cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests
npm run docs:dev       # docs with live reload
```

## License

[MIT](LICENSE)
