---
description: "Download and install Snapit on macOS, Ubuntu, Debian or any Linux, allow screen recording, set a capture key on Wayland and check your download."
---

# Install

## Download

Go to the **Releases** page (the **Download** button at the top). Under **Assets**, pick the one file that fits your computer:

| Your computer                       | Download this             |
| ----------------------------------- | ------------------------- |
| Mac (Apple chip or Intel), macOS 13+ | `Snapit_…_universal.dmg`  |
| Ubuntu or Debian                    | `Snapit_…_amd64.deb`      |
| Any other Linux                     | `Snapit_…_amd64.AppImage` |

That's all you need.

### Check the download (optional)

Want to be sure the file is the real one and not broken? Download `SHA256SUMS` from the same page into the same folder. Open a terminal in that folder and run:

::: code-group

```bash [macOS]
shasum -a 256 -c SHA256SUMS --ignore-missing
```

```bash [Linux]
sha256sum -c SHA256SUMS --ignore-missing
```

:::

If you see `OK` next to your file, you're good. If not, delete it and download it again.

Already use the [GitHub CLI](https://cli.github.com/)? It can also check that the file is the one GitHub published for that version:

```sh
gh release verify-asset v1.0.1-beta.2 ./Snapit_1.0.1-beta.2_amd64.deb -R ngtrthvu3007/snapit
```

Change the version and file name to the ones you downloaded.

## macOS

1. Open the `.dmg` and drag Snapit into **Applications**.
2. Open Snapit. The first time, macOS blocks it because Apple hasn't checked it yet. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**.
3. Press <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd>. macOS asks if Snapit can record the screen. Turn Snapit on under **Privacy & Security → Screen Recording**. Then quit Snapit (menu bar icon → **Quit**) and open it again.

Done. Snapit sits in the menu bar and starts by itself when you log in.

::: tip Updated Snapit and now it can't capture?
macOS sometimes forgets the permission after an update. Go to **Screen Recording**, remove Snapit with the **−** button, add it back and open Snapit again.
:::

## Ubuntu / Debian

Double-click the `.deb` file, or run:

```sh
sudo apt install ./Snapit_*_amd64.deb
```

## Other Linux (AppImage)

Make the file runnable, then open it:

```sh
chmod +x Snapit_*_amd64.AppImage
./Snapit_*_amd64.AppImage
```

## Setting the capture key on Wayland

On Wayland (the default on Ubuntu, explained just below), apps aren't allowed to grab a key for themselves. So you set the key in your desktop's settings and tell it to run Snapit. You only do this once.

::: info What's Wayland?
On Linux, the part that draws your windows on screen comes in two kinds: the older **X11** and the newer **Wayland**. Ubuntu, Fedora and Debian use Wayland by default. For safety, Wayland doesn't let an app listen to your keyboard all the time, which is why Snapit can't set its own capture key there. You don't need to change anything, just follow the steps below.

Want to know more? [Wayland on Wikipedia](https://en.wikipedia.org/wiki/Wayland_(protocol)) · [the Wayland project](https://wayland.freedesktop.org/)
:::

Not sure which one you have? Run `echo $XDG_SESSION_TYPE` in a terminal. If it says `wayland`, follow this part. If it says `x11`, skip it: <kbd>PrintScreen</kbd> already works.

### GNOME (Ubuntu, Fedora, Debian)

1. Open **Settings → Keyboard → View and Customize Shortcuts**.
2. Want to use <kbd>Print</kbd>? Open **Screenshots** first and remove GNOME's own shortcut for it.
3. Open **Custom Shortcuts**, click **+** and fill in:

   | Field    | What to type                                                       |
   | -------- | ------------------------------------------------------------------ |
   | Name     | `Snapit`                                                           |
   | Command  | `snapit --capture`                                                 |
   | Shortcut | <kbd>Print</kbd>, or <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd> |

4. Press your key. The first time, GNOME asks if Snapit may take screenshots. Click allow.

### KDE Plasma

Go to **System Settings → Keyboard → Shortcuts → Add New → Command or Script…**. Type `snapit --capture`, click the shortcut button and press your key.

### Using the AppImage

Use the full path to the file as the command. For example, if it's in `~/Applications`:

```sh
/home/you/Applications/Snapit_1.0.1_amd64.AppImage --capture
```

Change `you` and the file name to yours. Tip: drag the file into a terminal to get its full path.

### A second key for the whole screen

Add one more shortcut the same way. Use the command `snapit --capture-screen` and a key like <kbd>Shift</kbd> <kbd>Print</kbd>. It copies your whole main screen and saves it to Pictures, without selecting anything.

### Check it works

With Snapit open, type this in a terminal:

```sh
snapit --capture
```

If the screen freezes, the command is fine and only the shortcut needs fixing. Until then, you can always click the Snapit icon in the top bar → **Capture**.
