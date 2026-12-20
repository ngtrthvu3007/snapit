# What Snapit does on your computer

Everything Snapit creates, changes or asks for, where it lives, and how to change or undo it. You decide; nothing here is hidden.

## At a glance

| What                   | Where                                                                                                                                                 | How to change it                                                                             |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Settings file          | macOS: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`<br>Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json` | Menu bar icon, or edit the file ([below](#the-settings-file))                                |
| Start at login         | macOS: `~/Library/LaunchAgents/Snapit.plist`<br>Linux: `~/.config/autostart/Snapit.desktop`                                                         | Menu bar icon → **Start at login**                                                           |
| Capture key            | Saved in the settings file. On Wayland, in your desktop's keyboard settings                                                                           | Menu bar icon → **Change hotkey…**, or your keyboard settings on Wayland                     |
| Copied screenshots     | Your clipboard, until you copy something else                                                                                                         | Nothing to clean up                                                                          |
| Saved screenshots      | Where you choose in the save dialog; quick snapshots go to **Pictures** as `Snapit_<date>_<time>.png`                                                 | Move or delete them like any file                                                            |
| Notifications          | Your system's notification list, after each copy                                                                                                      | Your system's notification settings or Do Not Disturb                                        |
| Screen permission      | macOS: **Privacy & Security → Screen Recording**. GNOME on Wayland: asked once, remembered by the desktop                                            | Turn it off there; Snapit then can't capture until you allow it again                       |

That's the whole list. Snapit has no background service besides the menu bar icon, never connects to the internet, and keeps captures in memory only until you copy, save or cancel. See [Privacy](./privacy.md).

## The settings file

Snapit creates it on first run:

```json
{
  "hotkey": "PrintScreen",
  "autostart_initialized": true
}
```

- `hotkey`: the capture key. Examples: `"PrintScreen"`, `"F9"`, `"Control+Shift+KeyS"`, `"CommandOrControl+Shift+2"` (the macOS default). The easiest way to change it is **Change hotkey…**, which checks that the key is free.
- `autostart_initialized`: Snapit turns Start at login on once, the first time it runs, and records that here so it never turns it back on after you switched it off. Leave it as is.

To edit it by hand, quit Snapit first (menu bar icon → **Quit**), save the file, then open Snapit again. If the file has a mistake, Snapit says so, runs with the defaults and leaves your file alone. Delete the file to start over.

## Turning things off

- **Start at login:** menu bar icon → **Start at login**. Snapit remembers the choice.
- **Notifications:** turn them off for Snapit in your system's notification settings, or use Do Not Disturb. Copying and saving work the same without them.
- **Capture permission:** remove it under Screen Recording (macOS). On GNOME, the answer is stored by the desktop's screenshot portal.
- **Quick snapshots in Pictures:** use the capture key and <kbd>Ctrl</kbd> <kbd>C</kbd> instead of **Copy screen**; only Copy screen writes a file on its own.

## Removing Snapit completely

1. Quit Snapit: menu bar icon → **Quit**.
2. Remove the app:
   - macOS: drag **Snapit** from Applications to the Bin.
   - Ubuntu, Debian: `sudo apt remove snapit`
   - AppImage: delete the file.
3. Delete what it left behind:

   ::: code-group

   ```sh [macOS]
   rm -rf ~/Library/Application\ Support/io.github.ngtrthvu3007.Snapit
   rm -f ~/Library/LaunchAgents/Snapit.plist
   ```

   ```sh [Linux]
   rm -rf ~/.config/io.github.ngtrthvu3007.Snapit
   rm -f ~/.config/autostart/Snapit.desktop
   ```

   :::

4. On Wayland, remove the shortcuts you added in your keyboard settings. On macOS, remove Snapit from **Screen Recording**.

Your saved screenshots stay where they are.
