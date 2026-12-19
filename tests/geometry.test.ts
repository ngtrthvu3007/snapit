import { expect, test } from "vitest";
import {
  applyDrag,
  hitHandle,
  isValidSelection,
  snapToPixel,
  rectFromPoints,
  settleSelection,
} from "../src/geometry";

const bounds = { left: 0, top: 0, width: 500, height: 500 };
const selection = { left: 10, top: 10, width: 100, height: 50 };
const point = (left: number, top: number) => ({ left, top });
const offset = (horizontal: number, vertical: number) => ({ horizontal, vertical });

test("rectFromPoints handles right-to-left / bottom-to-top drags", () => {
  expect(rectFromPoints(point(100, 80), point(20, 10))).toEqual({
    left: 20,
    top: 10,
    width: 80,
    height: 70,
  });
});

test("isValidSelection rejects clicks and tiny drags", () => {
  expect(isValidSelection({ left: 5, top: 5, width: 2, height: 50 })).toBe(false);
  expect(isValidSelection({ left: 5, top: 5, width: 3, height: 3 })).toBe(true);
});

test("hitHandle finds corners, edges, inside and misses", () => {
  expect(hitHandle(selection, point(10, 10))).toBe("top-left");
  expect(hitHandle(selection, point(110, 60))).toBe("bottom-right");
  expect(hitHandle(selection, point(60, 10))).toBe("top");
  expect(hitHandle(selection, point(60, 35))).toBe("move");
  expect(hitHandle(selection, point(300, 300))).toBe(null);
});

test("applyDrag move is clamped to bounds", () => {
  expect(applyDrag(selection, "move", offset(-50, 0), bounds)).toEqual({
    left: 0,
    top: 10,
    width: 100,
    height: 50,
  });
  expect(applyDrag(selection, "move", offset(1000, 1000), bounds)).toEqual({
    left: 400,
    top: 450,
    width: 100,
    height: 50,
  });
});

test("applyDrag resize past the opposite edge flips and clamps", () => {
  // right edge: 110 → -40 flips to -40..10, clipped to 0..10
  expect(applyDrag(selection, "right", offset(-150, 0), bounds)).toEqual({
    left: 0,
    top: 10,
    width: 10,
    height: 50,
  });
  expect(applyDrag(selection, "bottom-right", offset(10, 20), bounds)).toEqual({
    left: 10,
    top: 10,
    width: 110,
    height: 70,
  });
});

test("settleSelection keeps a valid result", () => {
  const valid = { left: 1, top: 1, width: 50, height: 50 };
  expect(settleSelection(valid, null)).toEqual(valid);
});

test("settleSelection drops a click-sized new selection", () => {
  expect(settleSelection({ left: 1, top: 1, width: 1, height: 1 }, null)).toBeNull();
});

test("settleSelection reverts a resize that collapsed the selection", () => {
  const original = { left: 1, top: 1, width: 50, height: 50 };
  expect(settleSelection({ left: 0, top: 1, width: 0, height: 50 }, original)).toEqual(
    original,
  );
});

test("pointer points snap to the device pixel grid", () => {
  expect(snapToPixel({ left: 40.37, top: 60.61 }, 1)).toEqual({ left: 40, top: 61 });
  expect(snapToPixel({ left: 40.37, top: 60.61 }, 2)).toEqual({ left: 40.5, top: 60.5 });
  expect(snapToPixel({ left: 10.3, top: 10.5 }, 1.25)).toEqual({ left: 10.4, top: 10.4 });
});
