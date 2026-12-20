// "Change hotkey…" window: records a new capture shortcut.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { displayAccelerator, toAccelerator } from "./accelerator";
import { byId } from "./dom";
import {
  allowScreenshots,
  chooseSaveFolder,
  hotkeyInfo,
  openHotkey,
  preferences,
  setHotkey,
  toggleStartAtLogin,
} from "./ipc";
import { hasModifier, IS_MAC, isModifierCode } from "./keyboard";

const MODIFIER_HINT = IS_MAC ? "⌘ ⌃ ⌥ ⇧" : "Ctrl, Alt, Shift or Super";

const MESSAGE = {
  idle: "Click the box and press a new shortcut.",
  recording: "Press the new shortcut…",
  needsModifier: `Letters, digits and Space need ${MODIFIER_HINT}. F-keys and PrintScreen work alone.`,
  ready: "Press Save to use it.",
} as const;

const closeWindow = () => getCurrentWindow().close();

const label = getCurrentWindow().label;
if (label === "permission") {
  setUpPermission();
} else if (label === "preferences") {
  setUpPreferences();
} else {
  const info = await hotkeyInfo();
  if (info.global) {
    setUpRecorder(info.hotkey);
  } else {
    showWaylandHelp();
  }
}

function setUpPreferences() {
  byId("preferences").hidden = false;

  const folderPath = byId("folder-path");
  const hotkeyLabel = byId("hotkey-label");
  const hotkeyButton = byId<HTMLButtonElement>("change-hotkey");
  const startAtLogin = byId<HTMLInputElement>("start-at-login");
  const status = byId("preferences-status");
  const showError = (error: unknown) => {
    status.textContent = String(error);
  };

  // also on focus: the hotkey window may have changed the key meanwhile
  const refresh = async () => {
    const current = await preferences();
    folderPath.textContent = current.save_folder;
    hotkeyLabel.textContent = current.hotkey.global
      ? displayAccelerator(current.hotkey.hotkey)
      : "Set in your desktop's keyboard settings: run snapit --capture";
    startAtLogin.checked = current.start_at_login;
  };
  window.addEventListener("focus", () => void refresh().catch(showError));
  void refresh().catch(showError);

  byId("change-folder").addEventListener("click", async () => {
    try {
      const folder = await chooseSaveFolder();
      if (folder) folderPath.textContent = folder;
    } catch (error) {
      showError(error);
    }
  });
  hotkeyButton.addEventListener("click", () => void openHotkey().catch(showError));
  startAtLogin.addEventListener("change", async () => {
    startAtLogin.checked = await toggleStartAtLogin().catch((error) => {
      showError(error);
      return !startAtLogin.checked;
    });
  });
}

function setUpPermission() {
  byId("permission").hidden = false;

  const allowButton = byId<HTMLButtonElement>("allow");
  const status = byId("permission-status");
  byId("permission-cancel").addEventListener("click", closeWindow);

  allowButton.addEventListener("click", async () => {
    allowButton.disabled = true;
    status.textContent = "Waiting for your desktop…";
    try {
      await allowScreenshots(); // Rust closes this window on success
    } catch (error) {
      status.textContent = `Snapit still can't take screenshots: ${String(error)}`;
      allowButton.disabled = false;
    }
  });
  allowButton.focus();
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
