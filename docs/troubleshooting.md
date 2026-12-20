---
description: "Fixes for Snapit: capture key does nothing, black screenshots, Wayland shortcuts, missing notifications, macOS permissions and more."
---

# Troubleshooting

Some fixes below are only for **Wayland**, the newer screen system most Linux desktops use now. [Not sure what that is?](./install.md#setting-the-capture-key-on-wayland)

## Pressing the capture key does nothing

Is the Snapit icon in your menu bar or top bar? If not, open Snapit again. On Wayland, check your key under **Custom Shortcuts** (see [Install](./install.md#setting-the-capture-key-on-wayland)).

## Snapit stopped responding

The icon is there, but the capture key and the menu do nothing. Close Snapit for good and open it again. In a terminal:

```sh
pkill -9 snapit
snapit &
```

On a Mac, open **Activity Monitor**, find **Snapit**, click **✕** and choose **Force Quit**, then open it again.

Tip for developers: stop `npm run tauri dev` with <kbd>Ctrl</kbd> <kbd>C</kbd>, not <kbd>Ctrl</kbd> <kbd>Z</kbd>. <kbd>Ctrl</kbd> <kbd>Z</kbd> only pauses it, and a paused Snapit makes every other Snapit wait for it.

## On Wayland, the first capture never shows up

The first time, GNOME asks if Snapit may take screenshots, and Snapit waits for your answer. The question can hide behind other windows or on another desktop, so look around and click allow. After 30 seconds without an answer, Snapit gives up and tells you; just press the key again. Still nothing? Quit Snapit from the top bar icon and open it again.

## On Wayland, the screen flashes before Snapit opens

That's normal. On Wayland, apps aren't allowed to take screenshots by themselves, so Snapit asks your desktop to take one, and GNOME flashes the screen each time it does. Snapit can't turn the flash off. With more than one screen, you may see it once per screen. On X11 and macOS there is no flash.

## No notification after copying

Snapit shows a small message after every copy. If you don't see it, **Do Not Disturb** is probably on. The messages still arrive, they just don't pop up:

- **GNOME:** click the clock at the top. Your messages are there. Turn off **Do Not Disturb** at the bottom.
- **KDE Plasma:** click the bell in the corner and turn off **Do not disturb**.
- **macOS:** turn off **Focus** in Control Center. Also check Snapit is allowed in **System Settings → Notifications**.

Copying and saving still work. Paste somewhere to check, or look in Pictures.

## It says Screen Recording permission is missing

Go to **System Settings → Privacy & Security → Screen Recording** and turn Snapit on. Then quit Snapit (menu bar → **Quit**) and open it again.

## Captures stopped working after an update

macOS often forgets the permission when you update an app. In **Screen Recording**, remove Snapit with the **−** button, add it back and open Snapit again.

## macOS says "Snapit is damaged"

This shouldn't happen if you downloaded from the Releases page. If it does, paste this in Terminal and open Snapit again:

```sh
xattr -cr /Applications/Snapit.app
```

## Saving says the file "already exists"

You typed a name like `foo`, and `foo.png` is already there. Snapit never replaces a file without asking. Pick another name, or click `foo.png` in the window and confirm.

## On Wayland, keys do nothing after saving or capturing again

On some Wayland setups, the save window or the next capture doesn't get your keyboard. Click it once, then keep typing.

## It says the capture key is taken when the app starts

Another app already uses that key. Pick a different one: Snapit icon → **Change hotkey…**

## It says "Ignoring broken settings"

Something in Snapit's settings file is wrong. Snapit runs with its normal settings and doesn't touch your file. Fix the file, or just delete it and Snapit makes a new one:

- macOS: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`
- Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json`

## Is there a Windows version, or upload-and-share links?

Not yet. Snapit keeps it simple: capture, draw, copy, save. Want more? Tell us in an issue on GitHub.

## Still stuck?

[Open an issue on GitHub](https://github.com/ngtrthvu3007/snapit/issues/new/choose), even if you're not sure it's a bug. The form asks for your Snapit version and system. Then just say what you did and what happened. For a security problem, see [Security](./security.md#reporting-a-problem) instead.
