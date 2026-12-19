# Install

## Download

Open the **Releases** page (the **Download** button in the top bar) and download one file under **Assets**:

| Machine                                    | File                       |
| ------------------------------------------ | -------------------------- |
| Mac with Apple chip or Intel, macOS 13+    | `Snapit_…_universal.dmg`   |
| Ubuntu, Debian                             | `Snapit_…_amd64.deb`       |
| Any other Linux                            | `Snapit_…_amd64.AppImage`  |

Nothing else to install, no need to clone the code.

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

Ubuntu runs Wayland by default, and Wayland doesn't let apps own global shortcuts. Set the key once in your system settings:

1. **Settings → Keyboard → View and Customize Shortcuts → Screenshots**: remove <kbd>Print</kbd> from GNOME's own screenshot tool (or pick another key in the next step).
2. **Custom Shortcuts → +**: name `Snapit`, key <kbd>Print</kbd>, command:

   ```sh
   snapit --capture
   ```

   With the AppImage, use the full path to the file followed by `--capture`.

3. GNOME may ask for permission on the first capture. Allow it.

From then on the key captures directly, no terminal needed. Until the key is set, you can still capture from the Snapit icon in the top bar → **Capture**.

On X11 you can skip this: <kbd>PrintScreen</kbd> works out of the box. Not sure which one you're on? Run `echo $XDG_SESSION_TYPE` in a terminal.
