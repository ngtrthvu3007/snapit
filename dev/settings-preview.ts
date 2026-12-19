// Hotkey settings page in a plain browser with fake IPC, no Tauri.
// Open http://localhost:1420/dev/settings-preview.html while `npm run dev` runs; add ?wayland for the Wayland view.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";

const TAKEN_HOTKEY = "Command+KeyQ";
const state = {
  hotkey: "CommandOrControl+Shift+Digit2",
  global: !location.search.includes("wayland"),
};

mockWindows("settings");
mockIPC((command, args) => {
  if (command === "hotkey_info") return { ...state };
  if (command === "set_hotkey") {
    const { hotkey } = args as { hotkey: string };
    if (hotkey === TAKEN_HOTKEY)
      throw "This shortcut is taken by another app or the system. Try another one.";
    state.hotkey = hotkey;
  }
});
(window as unknown as { snapitState: typeof state }).snapitState = state;

// the real page gets this HTML from settings.html
document.body.innerHTML = new DOMParser().parseFromString(
  await (await fetch("/settings.html")).text(),
  "text/html",
).body.innerHTML;
await import("../src/settings");
