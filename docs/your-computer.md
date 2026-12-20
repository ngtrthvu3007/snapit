---
description: "Every file, setting and permission Snapit uses on macOS and Linux, how to change each one, and how to remove Snapit completely."
---

# What Snapit does on your computer

Here is everything Snapit adds, changes or asks for, where to find it, and how to change or undo it. It's your computer, so you decide.

## At a glance

| What              | Where                                                                                                                                             | How to change it                                                       |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Settings file     | macOS: `~/Library/Application Support/io.github.ngtrthvu3007.Snapit/config.json`<br>Linux: `~/.config/io.github.ngtrthvu3007.Snapit/config.json` | Snapit icon, or edit the file ([see below](#the-settings-file))        |
| Start at login    | macOS: `~/Library/LaunchAgents/Snapit.plist`<br>Linux: `~/.config/autostart/Snapit.desktop`                                                     | Snapit icon → **Start at login**                                       |
| Capture key       | In the settings file. On [Wayland](./install.md#setting-the-capture-key-on-wayland), in your desktop's keyboard settings                                                                             | Snapit icon → **Change hotkey…**, or your keyboard settings on Wayland |
| Copied pictures   | Your clipboard, until you copy something else                                                                                                     | Nothing to clean up                                                    |
| Saved pictures    | Wherever you save them. **Copy screen** saves to your save folder (**Pictures** unless you changed it) as `Snapit_<date>_<time>.png`| Move or delete them like any file                                      |
| Notifications     | Your system's notification list, after each copy                                                                                                  | Your notification settings, or Do Not Disturb                          |
| Screen permission | macOS: **Privacy & Security → Screen Recording**. GNOME on Wayland: asked once, then remembered                                                  | Turn it off there. Snapit can't capture until you allow it again       |

That's all of it. Only Snapit's icon runs in the background. It never goes online, and keeps your capture in memory only until you copy, save or cancel. See [Privacy](./privacy.md).

## The settings file

Snapit makes it the first time it runs. It looks like this:

```json
{
  "hotkey": "PrintScreen",
  "autostart_initialized": true,
  "save_folder": null
}
```

- `hotkey`: your capture key. For example `"PrintScreen"`, `"F9"`, `"Control+Shift+KeyS"`, or `"CommandOrControl+Shift+2"` (the Mac default). The easy way to change it is **Change hotkey…**, which also checks the key is free.
- `autostart_initialized`: Snapit turns on Start at login only once, the first time. This line remembers that, so it never turns it back on after you switched it off. Leave it alone.
- `save_folder`: where Save and Copy screen put pictures, like `"/home/you/Screenshots"`. `null` means Pictures. The easy way to change it is **Save folder…**.

Want to edit it by hand? Quit Snapit first (icon → **Quit**), save the file, then open Snapit again. If you make a mistake, Snapit tells you, uses its normal settings and leaves your file as it is. Delete the file to start fresh.

## Turning things off

- **Start at login:** Snapit icon → **Start at login**. Snapit remembers your choice.
- **Notifications:** turn them off for Snapit in your notification settings, or use Do Not Disturb. Copying and saving still work.
- **Screen permission:** remove it under Screen Recording on a Mac. On GNOME, your desktop keeps the answer.
- **Pictures saved by Copy screen:** use the capture key and <kbd>Ctrl</kbd> <kbd>C</kbd> instead. Only **Copy screen** saves a file by itself.

## Removing Snapit completely

1. Quit Snapit: icon → **Quit**.
2. Remove the app:
   - macOS: drag **Snapit** from Applications to the Bin.
   - Ubuntu, Debian: `sudo apt remove snapit`
   - AppImage: delete the file.
3. Delete what's left:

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

4. On Wayland, remove the shortcuts you added in your keyboard settings. On a Mac, remove Snapit from **Screen Recording**.

Your saved pictures stay where they are.
