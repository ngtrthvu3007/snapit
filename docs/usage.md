<script setup>
import { withBase } from "vitepress";
</script>

# How to use

<video :src="withBase('/images/demo.webm')" :poster="withBase('/images/draw.png')" autoplay muted loop playsinline style="width:100%;border-radius:8px"></video>

## Capture

1. Press the capture key: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> on a Mac, <kbd>PrintScreen</kbd> on Linux, or the key you set. **Capture** in the menu bar icon works too.
2. The screen freezes and dims. Drag to select an area. Drag an edge or corner to resize it, drag inside to move it. The label above shows the size of the image you'll get, in real pixels.

   ![A fresh selection: the rest of the screen dimmed, a dashed border, the size label and the toolbar below](/images/select.png)

3. Pick a tool in the toolbar and draw inside the selection.

   ![A red box around a lighthouse, an arrow, a note and 06:30 highlighted in yellow](/images/draw.png)

4. <kbd>⌘</kbd> <kbd>C</kbd> copies it so you can paste it anywhere, <kbd>⌘</kbd> <kbd>S</kbd> saves a PNG.

With several screens, each screen gets its own frozen layer; select on whichever one you like.

## Toolbar

![The Snapit toolbar](/images/toolbar.png)

From left to right: pen, line, arrow, rectangle, highlighter, text · 8 colors and a custom color picker · undo, copy, save, close.

Click the selected tool again to turn it off; dragging inside the selection then moves it.

**Text:** pick **T** and click where you want to type. <kbd>Enter</kbd> commits, <kbd>Shift</kbd> <kbd>Enter</kbd> adds a line, <kbd>Esc</kbd> discards. Clicking **Copy** in the toolbar while typing commits the text first, then copies.

## Shortcuts

| Action                      | macOS                     | Linux                        |
| --------------------------- | ------------------------- | ---------------------------- |
| Copy to clipboard and close | <kbd>⌘</kbd> <kbd>C</kbd> | <kbd>Ctrl</kbd> <kbd>C</kbd> |
| Save as PNG                 | <kbd>⌘</kbd> <kbd>S</kbd> | <kbd>Ctrl</kbd> <kbd>S</kbd> |
| Undo the last shape         | <kbd>⌘</kbd> <kbd>Z</kbd> | <kbd>Ctrl</kbd> <kbd>Z</kbd> |
| Cancel and close            | <kbd>Esc</kbd>            | <kbd>Esc</kbd>               |

Shortcuts match the physical key, so they work with any keyboard layout.

## Saving

- The save dialog opens in your **Pictures** folder with a name from the capture time, for example `Snapit_2026-11-18_09-05-07.png`.
- Type a name without an extension, like `foo`, and Snapit saves `foo.png`. If `foo.png` already exists Snapit does **not** overwrite it; to replace it, select `foo.png` itself and confirm in the dialog.
- **Cancel** takes you back to the capture with your drawing intact.

## Good to know

- Once you've drawn something, clicking outside the selection does **not** clear it. To start over, press <kbd>Esc</kbd> and capture again.
- Images come out at the screen's real resolution: on Retina, a 460 × 350 selection becomes a 920 × 700 image.
- Pressing the capture key while a capture is open does nothing.

## Changing the capture key

Menu bar icon → **Change hotkey…** → press the new combination → **Save**. It works right away, no restart needed.

![The Change hotkey window showing a newly pressed combination](/images/hotkey.png)

- Letters, digits and Space need <kbd>⌘</kbd>/<kbd>Ctrl</kbd>/<kbd>Alt</kbd>/<kbd>Shift</kbd>. F1–F24, PrintScreen, Pause, ScrollLock and Insert work on their own.
- If another app already owns the key, Snapit says so and keeps the old one.
- On Wayland this window only explains how to set the key in your system settings, as described in [Install](./install.md#setting-the-capture-key-on-wayland).

## Start at login

Snapit starts when you log in; this is turned on the first time it runs. Turn it off or back on from the menu bar icon → **Start at login**, and Snapit remembers your choice.

<small>Lighthouse photo in the examples: Nick Diamantidis, Unsplash.</small>
