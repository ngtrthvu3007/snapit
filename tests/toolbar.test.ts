import { expect, test } from "vitest";
import { TOOLBAR_GAP } from "../src/constants";
import { toolbarPosition } from "../src/toolbar";

const view = { width: 1000, height: 600 };
const bar = { width: 300, height: 36 };

test("toolbar sits below the selection, right-aligned", () => {
  expect(
    toolbarPosition({ left: 100, top: 100, width: 400, height: 200 }, bar, view),
  ).toEqual({ left: 200, top: 300 + TOOLBAR_GAP });
});

test("toolbar goes above when there is no room below", () => {
  expect(
    toolbarPosition({ left: 100, top: 300, width: 400, height: 290 }, bar, view),
  ).toEqual({ left: 200, top: 300 - bar.height - TOOLBAR_GAP });
});

test("toolbar goes inside the bottom when the selection fills the screen", () => {
  expect(
    toolbarPosition({ left: 0, top: 0, width: 1000, height: 600 }, bar, view),
  ).toEqual({
    left: 700,
    top: 600 - bar.height - TOOLBAR_GAP,
  });
});

test("toolbar never leaves the screen horizontally", () => {
  expect(
    toolbarPosition({ left: 10, top: 10, width: 50, height: 50 }, bar, view).left,
  ).toBe(0);
});
