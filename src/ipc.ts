import { invoke } from "@tauri-apps/api/core";

// Command names match `generate_handler!` in src-tauri/src/lib.rs.

/** This overlay's frozen image; Rust sets `?monitor=` and serves it via `shot://`. */
export const shotUrl = () =>
  `shot://localhost/${new URLSearchParams(location.search).get("monitor")}`;

export const closeOverlays = () => invoke<void>("close_overlays");
/** Rust closes the overlays once the image is on the clipboard. PNG goes as a raw body. */
export const copyPng = (png: Uint8Array) => invoke<void>("copy_png", png);
/** Rust hides the overlays during the save dialog. Resolves false on cancel. */
export const savePng = (png: Uint8Array) => invoke<boolean>("save_png", png);

/** `global` is false on Wayland, where the desktop owns global shortcuts. */
type HotkeyInfo = { hotkey: string; global: boolean };
export const hotkeyInfo = () => invoke<HotkeyInfo>("hotkey_info");
/** Rejects with a readable message if the shortcut is taken. */
export const setHotkey = (hotkey: string) => invoke<void>("set_hotkey", { hotkey });
type Preferences = { save_folder: string; hotkey: HotkeyInfo; start_at_login: boolean };
export const preferences = () => invoke<Preferences>("preferences");
/** Resolves the new folder, or null if the picker was cancelled. */
export const chooseSaveFolder = () => invoke<string | null>("choose_save_folder");
export const openHotkey = () => invoke<void>("open_hotkey");
/** Resolves the new state, read back from the system. */
export const toggleStartAtLogin = () => invoke<boolean>("toggle_start_at_login");
/** Snap on Wayland: asks the desktop once, then closes this window and starts a capture. */
export const allowScreenshots = () => invoke<void>("allow_screenshots");
