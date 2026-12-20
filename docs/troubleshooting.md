# Troubleshooting

## Pressing the capture key does nothing

Check that the Snapit icon is in the menu bar or top bar; if it isn't, open the app again. On Wayland, check the key under **Custom Shortcuts** (see [Install](./install.md#setting-the-capture-key-on-wayland)).

## On Wayland, the first capture never shows up

GNOME asks whether Snapit may take screenshots the first time. Until you answer, Snapit waits and ignores the key. Look for the prompt (it can open behind other windows or on another workspace) and allow it. If you can't find it, quit Snapit from the top bar icon and open it again.

## No notification after copying

Snapit shows a notification after every copy and quick snapshot. If you don't see one, your desktop is probably in **Do Not Disturb** mode, which keeps notifications in the list without showing them:

- **GNOME:** click the clock in the top bar. Your notifications are listed there; switch **Do Not Disturb** off at the bottom to see them pop up again.
- **KDE Plasma:** click the bell in the system tray and turn off **Do not disturb**.
- **macOS:** turn off **Focus** in Control Center, and check that Snapit is allowed under **System Settings → Notifications**.

The copy and the saved file work either way: paste to check, or look in Pictures.

## It says Screen Recording permission is missing

Go to **System Settings → Privacy & Security → Screen Recording**, turn Snapit on, then quit it (menu bar → **Quit**) and open it again.

## Captures stopped working after an update

macOS often forgets the permission when the app is replaced. Under **Screen Recording**, remove Snapit with the **−** button, add it again and reopen the app.

## macOS says "Snapit is damaged"

This shouldn't happen with a download from the Releases page. If it does, run this in Terminal and open the app again:

```sh
xattr -cr /Applications/Snapit.app
```

## Saving says the file "already exists"

You typed a name without an extension (for example `foo`) and `foo.png` already exists. Snapit never overwrites a file without asking. Pick another name, or select `foo.png` itself in the dialog and confirm the replacement.

## On Wayland, keys do nothing after saving or capturing again

Some Wayland sessions don't hand keyboard focus to the Save dialog or to the next capture. Click the dialog or the frozen screen once, then keep typing.

## It says the capture key is taken when the app starts

Another app owns that key. Pick a different one from the menu bar → **Change hotkey…**

## It says "Ignoring broken settings"

The settings file has a syntax error. Snapit runs with the defaults and leaves the file alone. Fix the file, or delete it and Snapit creates a new one:

- macOS: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`
- Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json`

## Is there a Windows version, or upload-and-share links?

Not yet. Snapit stays small: capture, annotate, copy, save. If you need more, open an issue on GitHub.

## Still stuck?

[Open an issue on GitHub](https://github.com/ngtrthvu3007/snapit/issues/new/choose), even if you're not sure it's a bug. The form asks for your Snapit version and system; add what you did and what happened. For a security problem, see [Security](./security.md#reporting-a-problem) instead.
