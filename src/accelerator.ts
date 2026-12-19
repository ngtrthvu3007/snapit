// Key press → Tauri global-shortcut accelerator, e.g. "Command+Shift+Digit2".
import { hasModifier, isModifierCode } from "./keyboard";

type KeyPress = Pick<
  KeyboardEvent,
  "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey"
>;

/** Keys allowed without a modifier. */
const STANDALONE_KEY = /^(F\d{1,2}|PrintScreen|Pause|ScrollLock|Insert)$/;

/** Stripped for display: "KeyS" → "S", "Digit2" → "2". */
const DISPLAY_PREFIX = /\b(Key|Digit)(?=\w)/g;

const MODIFIER_NAMES = {
  mac: { meta: "Command", ctrl: "Control", alt: "Option", shift: "Shift" },
  other: { meta: "Super", ctrl: "Control", alt: "Alt", shift: "Shift" },
} as const;

/** null while only modifiers are held, or for plain keys that would hijack typing. */
export function toAccelerator(press: KeyPress, isMac: boolean): string | null {
  if (isModifierCode(press.code)) {
    return null;
  }

  if (!hasModifier(press) && !STANDALONE_KEY.test(press.code)) {
    return null;
  }

  const names = isMac ? MODIFIER_NAMES.mac : MODIFIER_NAMES.other;
  const held: [boolean, string][] = [
    [press.metaKey, names.meta],
    [press.ctrlKey, names.ctrl],
    [press.altKey, names.alt],
    [press.shiftKey, names.shift],
  ];
  const modifiers = held.filter(([isHeld]) => isHeld).map(([, name]) => name);

  return [...modifiers, press.code].join("+");
}

export const displayAccelerator = (accelerator: string) =>
  accelerator.replace(DISPLAY_PREFIX, "").split("+").join(" + ");
