import { expect, test } from "vitest";
import { isImeKey } from "../src/keyboard";

test("Enter that confirms an IME candidate is not a plain Enter", () => {
  expect(isImeKey({ isComposing: true, keyCode: 13 })).toBe(true);
  expect(isImeKey({ isComposing: false, keyCode: 229 })).toBe(true); // WebKit
  expect(isImeKey({ isComposing: false, keyCode: 13 })).toBe(false);
});
