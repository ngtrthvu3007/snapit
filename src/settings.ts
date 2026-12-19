// "Change hotkey…" window: records a new capture shortcut.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { displayAccelerator, toAccelerator } from "./accelerator";
import { byId } from "./dom";
import { hotkeyInfo, setHotkey } from "./ipc";
import { hasModifier, IS_MAC, isModifierCode } from "./keyboard";

const MODIFIER_HINT = IS_MAC ? "⌘ ⌃ ⌥ ⇧" : "Ctrl, Alt, Shift or Super";

const MESSAGE = {
  idle: "Click the box and press a new shortcut.",
  recording: "Press the new shortcut…",
  needsModifier: `Letters, digits and Space need ${MODIFIER_HINT}. F-keys and PrintScreen work alone.`,
  ready: "Press Save to use it.",
} as const;

const closeWindow = () => getCurrentWindow().close();

const info = await hotkeyInfo();

if (info.global) {
  setUpRecorder(info.hotkey);
} else {
  showWaylandHelp();
}

function showWaylandHelp() {
  byId("wayland").hidden = false;

  const closeButton = byId("close");
  closeButton.addEventListener("click", closeWindow);
  closeButton.focus();
}

function setUpRecorder(currentHotkey: string) {
  const recorder = byId<HTMLButtonElement>("recorder");
  const status = byId("status");
  const saveButton = byId<HTMLButtonElement>("save");

  let picked: string | null = null;

  const showStatus = (message: string, isError = false) => {
    status.textContent = message;
    status.classList.toggle("error", isError);
  };

  byId("record").hidden = false;
  recorder.textContent = displayAccelerator(currentHotkey);
  showStatus(MESSAGE.idle);

  recorder.addEventListener("focus", () => {
    showStatus(picked ? MESSAGE.ready : MESSAGE.recording);
  });

  recorder.addEventListener("keydown", (event) => {
    const plain = !hasModifier(event);

    // keep keyboard navigation
    if (plain && event.key === "Tab") {
      return;
    }

    event.preventDefault();

    if (plain && event.key === "Escape") {
      return closeWindow();
    }

    const accelerator = toAccelerator(event, IS_MAC);
    if (!accelerator) {
      // hint only after a real key, not while modifiers are held
      if (!isModifierCode(event.code)) {
        showStatus(MESSAGE.needsModifier);
      }
      return;
    }

    picked = accelerator;
    recorder.textContent = displayAccelerator(accelerator);
    saveButton.disabled = false;
    showStatus(MESSAGE.ready);
  });

  saveButton.addEventListener("click", async () => {
    if (!picked) {
      return;
    }

    try {
      await setHotkey(picked);
      await closeWindow();
    } catch (error) {
      showStatus(String(error), true);
    }
  });

  byId("cancel").addEventListener("click", closeWindow);

  recorder.focus();
}
