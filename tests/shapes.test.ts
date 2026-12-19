import { expect, test } from "vitest";
import { arrowHead, textShape } from "../src/shapes";

test("arrowHead wings sit behind the tip, mirrored", () => {
  const [upperWing, lowerWing] = arrowHead(
    { left: 0, top: 0 },
    { left: 100, top: 0 },
    10,
  );
  expect(upperWing.left).toBeCloseTo(100 - 10 * Math.cos(Math.PI / 6));
  expect(lowerWing.left).toBeCloseTo(upperWing.left);
  expect(upperWing.top).toBeCloseTo(-lowerWing.top);
  expect(Math.abs(upperWing.top)).toBeGreaterThan(0);
});

test("textShape ignores empty / whitespace text", () => {
  expect(textShape("", { left: 1, top: 1 }, "#f00")).toBeNull();
  expect(textShape("  \n", { left: 1, top: 1 }, "#f00")).toBeNull();
  expect(textShape("hi", { left: 1, top: 1 }, "#f00")).toEqual({
    tool: "text",
    color: "#f00",
    width: 18,
    points: [{ left: 1, top: 1 }],
    text: "hi",
  });
});
