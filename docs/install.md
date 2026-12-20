# Install

## Download

Open the **Releases** page (the **Download** button in the top bar) and download one file under **Assets**:

| Machine                                    | File                       |
| ------------------------------------------ | -------------------------- |
| Mac with Apple chip or Intel, macOS 13+    | `Snapit_…_universal.dmg`   |
| Ubuntu, Debian                             | `Snapit_…_amd64.deb`       |
| Any other Linux                            | `Snapit_…_amd64.AppImage`  |

Nothing else to install, no need to clone the code.

### Check the download (optional)

Each release also has a `SHA256SUMS` file. Download it into the same folder as your file, open a terminal there and run:

::: code-group

```bash [macOS]
shasum -a 256 -c SHA256SUMS --ignore-missing
```

```bash [Linux]
sha256sum -c SHA256SUMS --ignore-missing
```

:::

`OK` after your file's name means it is exactly what GitHub built. Anything else: delete the file and download it again from the Releases page.

## macOS

1. Open the `.dmg` and drag Snapit into **Applications**.
2. The first time you open it, macOS blocks it because Apple hasn't signed it. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**.
3. Press <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd>. macOS asks for **Screen Recording** permission: turn Snapit on under **Privacy & Security → Screen Recording**, then quit Snapit (menu bar icon → **Quit**) and open it again.

Snapit now lives in the menu bar and starts when you log in.

::: tip Installed a new version over the old one?
macOS sometimes forgets the screen permission when the app is replaced. If captures stop working, go to **Screen Recording**, remove Snapit with the **−** button, add it again and reopen the app.
:::

## Ubuntu / Debian

```sh
sudo apt install ./Snapit_*_amd64.deb
```

Or double-click the `.deb`.

## Other Linux (AppImage)

```sh
chmod +x Snapit_*_amd64.AppImage
./Snapit_*_amd64.AppImage
```

## Setting the capture key on Wayland

Ubuntu runs Wayland by default, and Wayland doesn't let apps own global shortcuts. Instead, you tell your desktop to run a Snapit command when you press a key. Do it once:

### GNOME (Ubuntu, Fedora, Debian)

1. Open **Settings → Keyboard → View and Customize Shortcuts**.
2. If you want <kbd>Print</kbd>: open **Screenshots** and clear GNOME's own binding for it first.
3. Open **Custom Shortcuts**, click **+** and fill in:

   | Field    | Example                                          |
   | -------- | ------------------------------------------------ |
   | Name     | `Snapit`                                         |
   | Command  | `snapit --capture`                               |
   | Shortcut | <kbd>Print</kbd>, or <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd> |

4. Press the key. GNOME asks once whether Snapit may take screenshots: allow it.

### KDE Plasma

**System Settings → Keyboard → Shortcuts → Add New → Command or Script…**, enter `snapit --capture`, then click the shortcut button and press your key.

### Using the AppImage

The command is the full path to the file. For example, if it's in `~/Applications`:

```sh
/home/you/Applications/Snapit_1.0.1_amd64.AppImage --capture
```

Use your own user name and file name. Find the path by dragging the file into a terminal.

### A second key for the whole screen

Add one more shortcut the same way, with the command `snapit --capture-screen` and a key such as <kbd>Shift</kbd> <kbd>Print</kbd>. It copies the whole main screen and saves it to Pictures, no selecting.

### Check it works

With Snapit running, type the command in a terminal:

```sh
snapit --capture
```

If the screen freezes, the command is right and only the shortcut needs fixing. Until the key is set, you can always capture from the Snapit icon in the top bar → **Capture**.

On X11 you can skip this: <kbd>PrintScreen</kbd> works out of the box. Not sure which one you're on? Run `echo $XDG_SESSION_TYPE` in a terminal.
