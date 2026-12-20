# Security

This page says how Snapit keeps your screen and your computer safe, what a review in December 2026 found and fixed, and what is still open. Everything here can be checked in the [source code](https://github.com/ngtrthvu3007/snapit).

## How Snapit is built to be safe

- **No internet.** The app has no network library: no account, no update check, no analytics. Its window may only load its own files.
- **Screens stay in memory.** A capture lives in memory until you copy, save or cancel. Nothing is written to disk unless you save or use **Copy screen**.
- **Few permissions.** Each window may only do what it needs: the capture window can show itself and take focus, the hotkey window can close itself. The app runs no shell commands.
- **No silent overwrites.** Saving never replaces an existing file without asking.
- **Builds you can check.** Every release is built by GitHub Actions from the public code, and comes with a `SHA256SUMS` file.

## Review, December 2026

| What was found                                                                                                                                              | Risk       | Status                                                                                                                    |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------- |
| The release build left its write token on disk while installing packages. A hijacked package could have changed the repository or a release.                 | Medium     | Fixed: the token is no longer kept.                                                                                      |
| On macOS, any program on your account could ask the running Snapit to take a full screenshot, using Snapit's Screen Recording permission without asking you. | Medium-low | Fixed: on macOS, `--capture-screen` from another program is ignored. Use **Copy screen** in the menu bar instead.        |
| Downloads had no checksum, so you couldn't tell if a file was damaged or swapped.                                                                           | Low        | Fixed: each release has `SHA256SUMS`. See [Check the download](./install.md#check-the-download-optional).                |
| The internal image address answered any page, not only Snapit's own.                                                                                        | Low        | Fixed: only Snapit's own pages can read it. No outside page could reach it before either.                                |
| On a Mac shared by several people, another account can stop Snapit from starting by taking its lock file in `/tmp`. It can't read anything.                 | Low        | Open: this is in a Tauri plugin. Restart the Mac if Snapit won't start on a shared machine.                              |
| An advisory for `glib` 0.18, a Linux library under Tauri. Snapit doesn't use the affected part.                                                             | Info       | Open until Tauri moves to a newer GTK.                                                                                    |

The npm audit reports no known vulnerabilities, and Dependabot opens updates every week.

## Things to know

- **The macOS app isn't notarised by Apple yet.** That's why macOS asks you to click Open Anyway. Download only from the [Releases page](https://github.com/ngtrthvu3007/snapit/releases) and check `SHA256SUMS`.
- **Your clipboard is shared.** A copied screenshot stays on the clipboard, and in your clipboard manager's history if you use one, until you copy something else.
- **Copy screen saves a file.** Quick snapshots go to your Pictures folder. Delete them there when you no longer need them.
- **On Wayland, `snapit --capture-screen` works for any program.** Linux desktops already let ordinary apps take screenshots, so this adds no new access.

Every file and permission is listed in [What Snapit does on your computer](./your-computer.md).

## Reporting a problem

- **A security problem:** please report it privately through [GitHub security advisories](https://github.com/ngtrthvu3007/snapit/security/advisories/new), not as a public issue. You'll get a reply within a week.
- **Any other bug:** [open an issue](https://github.com/ngtrthvu3007/snapit/issues/new/choose). Every report helps, even a small one.
