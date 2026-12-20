// Overlay page: one window per monitor, showing its frozen image.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SHORTCUT_CODES } from "./constants";
import { Editor } from "./editor";
import { composeExport } from "./export";
import { closeOverlays, copyPng, savePng, shotUrl } from "./ipc";
import { hasCommandKey } from "./keyboard";
import { showNotice } from "./notice";
import { mountToolbar } from "./toolbar";

const overlayWindow = getCurrentWindow();

/** The window stays hidden until the image has loaded. */
async function createEditor(): Promise<Editor> {
  const image = new Image();
  image.crossOrigin = "anonymous"; // keeps the canvas exportable (not tainted)
  image.src = shotUrl();
  await image.decode();

  const canvas = document.createElement("canvas");
  document.body.append(canvas);

  return new Editor(canvas, image);
}

let busy = false;

/** Ignores copy/save while one is running (double click, key repeat). */
async function exportSelection(send: (png: Uint8Array) => Promise<unknown>) {
  const selection = editor.selection;
  if (busy || !selection) {
    return;
  }

  busy = true;
  try {
    editor.commitText();
    const png = await composeExport(editor.image, selection, editor.shapes, editor.scale);
    await send(png);
  } catch (error) {
    showNotice(String(error));
  } finally {
    busy = false;
  }
}

const copy = () => exportSelection(copyPng);
const save = () => exportSelection(savePng);

let editor: Editor;

try {
  editor = await createEditor();
  mountToolbar(editor, { copy, save, close: closeOverlays });

  await overlayWindow.show();
  await overlayWindow.setFocus();
} catch (error) {
  // an invisible overlay would hold the capture forever; give up so the hotkey works again
  console.error("overlay failed to start", error);
  await closeOverlays();
  throw error;
}

const COMMAND_SHORTCUTS: Record<string, () => unknown> = {
  [SHORTCUT_CODES.copy]: copy,
  [SHORTCUT_CODES.save]: save,
  [SHORTCUT_CODES.undo]: () => editor.undo(),
  [SHORTCUT_CODES.selectAll]: () => editor.selectAll(),
};

function shortcutFor(event: KeyboardEvent): (() => unknown) | undefined {
  if (event.key === "Escape") {
    return closeOverlays;
  }

  if (hasCommandKey(event)) {
    return COMMAND_SHORTCUTS[event.code];
  }

  return undefined;
}

addEventListener("keydown", (event) => {
  const action = shortcutFor(event);
  if (!action) {
    return;
  }

  event.preventDefault();

  if (!event.repeat) {
    action();
  }
});
