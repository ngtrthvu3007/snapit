---
description: "How to use Snapit: select an area, draw arrows, boxes, text and highlights, copy or save a PNG, copy the whole screen and change the capture key."
---

<script setup>
import { withBase } from "vitepress";
</script>

# How to use

<video :poster="withBase('/images/demo-poster.webp')" autoplay muted loop playsinline style="width:100%;border-radius:8px">
  <source :src="withBase('/images/demo.mp4')" type="video/mp4" />
  <source :src="withBase('/images/demo.webm')" type="video/webm" />
</video>

## Capture

1. Press the capture key: <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>2</kbd> on a Mac, <kbd>PrintScreen</kbd> on Linux, or the key you picked. You can also click the Snapit icon → **Capture**.
2. The screen freezes and goes a bit dark. Drag over the part you want. Pull an edge or a corner to make it bigger or smaller, or drag inside to move it. The small label on top shows how big your picture will be.

   ![A fresh selection: the rest of the screen dimmed, a dashed border, the size label and the toolbar below](/images/select.png)

3. Pick a tool from the bar under your selection and draw on it.

   ![A red box around a lighthouse, an arrow, a note and 06:30 highlighted in yellow](/images/draw.png)

4. Press <kbd>⌘</kbd> <kbd>C</kbd> to copy it, then paste it anywhere. A small message pops up to say it's copied. Press <kbd>⌘</kbd> <kbd>S</kbd> to save it as a picture file instead.

Got more than one screen? Each one freezes. Select on whichever you like, but one screen at a time: a selection stops at the edge of its screen.

## Examples

**Show someone a bug in a chat**

1. Press the capture key.
2. Drag over the broken part.
3. Draw a box around it, add an arrow, then pick **T** and type what's wrong.
4. Press <kbd>Ctrl</kbd> <kbd>C</kbd> (<kbd>⌘</kbd> <kbd>C</kbd> on a Mac). Go to the chat and paste with <kbd>Ctrl</kbd> <kbd>V</kbd>.

**Send your whole screen**

Press the capture key, then <kbd>Ctrl</kbd> <kbd>A</kbd>, then <kbd>Ctrl</kbd> <kbd>C</kbd>. Even quicker, if you don't need to draw: click the Snapit icon → **Copy screen**.

**Keep a picture as a file**

Press the capture key, select, then <kbd>Ctrl</kbd> <kbd>S</kbd>. The save window opens in your save folder (Pictures unless you changed it) with a name like `Snapit_2026-12-20_09-05-07.png`. Type your own name, like `invoice`, and you get `invoice.png`.

## Copy the whole screen in one go

Click the Snapit icon → **Copy screen**. Your main screen is copied right away, no selecting. Snapit also saves it in your save folder as `Snapit_<date>_<time>.png`, and a message tells you where. If you have several screens, it takes the main one.

On Linux you can put this on a key too: make a shortcut that runs `snapit --capture-screen` (on Wayland, the same way as [the capture key](./install.md#setting-the-capture-key-on-wayland)).

## Toolbar

![The Snapit toolbar](/images/toolbar.png)

From left to right: pen, line, arrow, box, highlighter, text. Then 8 colours and a button to pick your own. Then undo, copy, save and close.

Click a tool again to put it down. Then dragging inside the selection moves it again.

**Text:** pick **T** and click where you want to write. <kbd>Enter</kbd> finishes, <kbd>Shift</kbd> <kbd>Enter</kbd> starts a new line, <kbd>Esc</kbd> throws it away. If you click **Copy** while typing, your text is kept and copied too.

## Shortcuts

| To do this                    | Mac                       | Linux                        |
| ----------------------------- | ------------------------- | ---------------------------- |
| Select the whole screen       | <kbd>⌘</kbd> <kbd>A</kbd> | <kbd>Ctrl</kbd> <kbd>A</kbd> |
| Copy and close                | <kbd>⌘</kbd> <kbd>C</kbd> | <kbd>Ctrl</kbd> <kbd>C</kbd> |
| Save as a picture (PNG)       | <kbd>⌘</kbd> <kbd>S</kbd> | <kbd>Ctrl</kbd> <kbd>S</kbd> |
| Undo the last thing you drew  | <kbd>⌘</kbd> <kbd>Z</kbd> | <kbd>Ctrl</kbd> <kbd>Z</kbd> |
| Cancel                        | <kbd>Esc</kbd>            | <kbd>Esc</kbd>               |

These keys work the same on any keyboard language.

## Saving

- The save window opens in **Pictures** with a name from the time you captured, like `Snapit_2026-11-18_09-05-07.png`.
- Want another folder? Click the Snapit icon → **Save folder…** and pick one. The save window and **Copy screen** both use it from then on.
- <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>C</kbd> only copies, it doesn't save a file. To keep one, use <kbd>⌘</kbd>/<kbd>Ctrl</kbd> <kbd>S</kbd>, or **Copy screen**, which does both.
- Type a name like `foo` and Snapit saves `foo.png`. If `foo.png` is already there, Snapit won't replace it. To replace it, click `foo.png` in the window and confirm.
- **Cancel** takes you back to your capture. Nothing you drew is lost.

## Good to know

- After you've drawn something, clicking outside the selection won't clear it. To start over, press <kbd>Esc</kbd> and capture again.
- Pictures are as sharp as your screen. On a Retina Mac, a 460 × 350 selection gives a 920 × 700 picture.
- Pressing the capture key while a capture is already open does nothing.

## Changing the capture key

Click the Snapit icon → **Change hotkey…** → press the keys you want → **Save**. It works straight away.

For example, to use <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd>: open **Change hotkey…**, click the box, hold <kbd>Ctrl</kbd> and <kbd>Shift</kbd>, press <kbd>S</kbd>, then **Save**.

![The Change hotkey window showing a newly pressed combination](/images/hotkey.png)

- Letters, numbers and Space need <kbd>⌘</kbd>, <kbd>Ctrl</kbd>, <kbd>Alt</kbd> or <kbd>Shift</kbd> with them. F1–F24, PrintScreen, Pause, ScrollLock and Insert work alone.
- If another app already uses that key, Snapit tells you and keeps your old one.
- On Wayland, this window just explains how to set the key in your system settings. See [Install](./install.md#setting-the-capture-key-on-wayland).

## Settings

Snapit already running? Open it again from your app list or Dock and its settings window shows up: the save folder, the capture key and Start at login, each with a button to change it. The same options are in the Snapit icon's menu.

## Start at login

Snapit opens by itself when you log in. To turn that off or on, click the Snapit icon → **Start at login**. Snapit remembers what you chose.

<small>Lighthouse photo in the examples: Nick Diamantidis, Unsplash.</small>
