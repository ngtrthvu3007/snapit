import { expect, test } from "vitest";
import { exportSourceRect } from "../src/export";
import { physicalSize } from "../src/renderer";

test("export size is in physical pixels (Retina 2×)", () => {
  expect(
    physicalSize({ left: 10, top: 10, width: 100, height: 50 }, { width: 2, height: 2 }),
  ).toEqual({
    width: 200,
    height: 100,
  });
});

test("export size rounds fractional scales", () => {
  expect(
    physicalSize(
      { left: 0, top: 0, width: 33.4, height: 10 },
      { width: 1.5, height: 1.5 },
    ),
  ).toEqual({ width: 50, height: 15 });
});

test("export uses separate horizontal and vertical scale", () => {
  expect(
    physicalSize({ left: 0, top: 0, width: 100, height: 100 }, { width: 2, height: 1.8 }),
  ).toEqual({
    width: 200,
    height: 180,
  });
});

test("crop source starts on a whole pixel so fractional scales stay sharp", () => {
  expect(
    exportSourceRect(
      { left: 10.3, top: 5, width: 33.4, height: 10 },
      { width: 1.5, height: 1.5 },
    ),
  ).toEqual({ left: 15, top: 8, width: 50, height: 15 });
});
