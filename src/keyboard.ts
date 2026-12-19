export const IS_MAC = navigator.platform.startsWith("Mac");

const MODIFIER_CODE = /^(Shift|Control|Alt|Meta|OS)(Left|Right)?$/;

type ModifierState = Pick<KeyboardEvent, "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export const isModifierCode = (code: string) => MODIFIER_CODE.test(code);

export const hasModifier = (event: ModifierState) =>
  event.metaKey || event.ctrlKey || event.altKey || event.shiftKey;

/** ⌘ on Mac, Ctrl elsewhere; both are accepted everywhere. */
export const hasCommandKey = (event: ModifierState) => event.metaKey || event.ctrlKey;

/** e.g. "⌘Z" / "Ctrl+Z". */
export const COMMAND_KEY_LABEL = IS_MAC ? "⌘" : "Ctrl+";
