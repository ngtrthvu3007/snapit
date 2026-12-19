import { EDGE_GRAB_TOLERANCE, MIN_SELECTION_SIZE } from "./constants";

export type Point = { left: number; top: number };

export type Rect = { left: number; top: number; width: number; height: number };

/** Image pixels per CSS pixel, per axis. */
export type Scale = { width: number; height: number };

/** Movement in CSS px. */
export type Offset = { horizontal: number; vertical: number };

/** Snap to device pixels. Wayland reports fractional pointer coords (1/256 px), and a
 * half-pixel offset blurs the selection, frame and toolbar. */
export const snapToPixel = (point: Point, pixelRatio: number): Point => ({
  left: Math.round(point.left * pixelRatio) / pixelRatio,
  top: Math.round(point.top * pixelRatio) / pixelRatio,
});

type Edge =
  | "top"
  | "bottom"
  | "left"
  | "right"
  | "top-left"
  | "top-right"
  | "bottom-left"
  | "bottom-right";

export type Handle = Edge | "move";

type Edges = { left: number; top: number; right: number; bottom: number };

const toEdges = (rect: Rect): Edges => ({
  left: rect.left,
  top: rect.top,
  right: rect.left + rect.width,
  bottom: rect.top + rect.height,
});

/** Any edge order gives a positive rect, so dragging backwards works. */
const fromEdges = ({ left, top, right, bottom }: Edges): Rect => ({
  left: Math.min(left, right),
  top: Math.min(top, bottom),
  width: Math.abs(right - left),
  height: Math.abs(bottom - top),
});

export const clamp = (value: number, min: number, max: number) =>
  Math.min(Math.max(value, min), max);

export const rectFromPoints = (start: Point, end: Point): Rect =>
  fromEdges({ left: start.left, top: start.top, right: end.left, bottom: end.top });

export const isValidSelection = (rect: Rect) =>
  rect.width >= MIN_SELECTION_SIZE && rect.height >= MIN_SELECTION_SIZE;

/** Too small after a drag: revert to `fallback` (null, or the rect before resizing). */
export const settleSelection = (rect: Rect, fallback: Rect | null) =>
  isValidSelection(rect) ? rect : fallback;

export const clampPoint = (point: Point, bounds: Rect): Point => ({
  left: clamp(point.left, bounds.left, bounds.left + bounds.width),
  top: clamp(point.top, bounds.top, bounds.top + bounds.height),
});

/** The edge `value` is near (first wins), or "". */
function nearEdge<Name extends string>(
  value: number,
  [first, second]: [number, number],
  [firstName, secondName]: [Name, Name],
  tolerance: number,
): Name | "" {
  if (Math.abs(value - first) <= tolerance) {
    return firstName;
  }

  if (Math.abs(value - second) <= tolerance) {
    return secondName;
  }

  return "";
}

/** Edges are grabbable along their full length; corners are where two meet. */
export function hitHandle(
  rect: Rect,
  point: Point,
  tolerance = EDGE_GRAB_TOLERANCE,
): Handle | null {
  const edges = toEdges(rect);

  const insideHorizontally =
    point.left >= edges.left - tolerance && point.left <= edges.right + tolerance;
  const insideVertically =
    point.top >= edges.top - tolerance && point.top <= edges.bottom + tolerance;
  if (!insideHorizontally || !insideVertically) {
    return null;
  }

  const vertical = nearEdge(
    point.top,
    [edges.top, edges.bottom],
    ["top", "bottom"],
    tolerance,
  );
  const horizontal = nearEdge(
    point.left,
    [edges.left, edges.right],
    ["left", "right"],
    tolerance,
  );

  const edge = [vertical, horizontal].filter(Boolean).join("-");
  return edge ? (edge as Edge) : "move";
}

/** Keeps the rect fully inside bounds. */
const moveRect = (rect: Rect, delta: Offset, bounds: Rect): Rect => ({
  ...rect,
  left: clamp(
    rect.left + delta.horizontal,
    bounds.left,
    bounds.left + bounds.width - rect.width,
  ),
  top: clamp(
    rect.top + delta.vertical,
    bounds.top,
    bounds.top + bounds.height - rect.height,
  ),
});

/** Dragging past the opposite edge flips the rect; the result is clipped to bounds. */
function resizeRect(rect: Rect, edge: Edge, delta: Offset, bounds: Rect): Rect {
  const edges = toEdges(rect);

  if (edge.includes("top")) edges.top += delta.vertical;
  if (edge.includes("bottom")) edges.bottom += delta.vertical;
  if (edge.includes("left")) edges.left += delta.horizontal;
  if (edge.includes("right")) edges.right += delta.horizontal;

  return intersect(fromEdges(edges), bounds);
}

export function applyDrag(rect: Rect, handle: Handle, delta: Offset, bounds: Rect): Rect {
  if (handle === "move") {
    return moveRect(rect, delta, bounds);
  }

  return resizeRect(rect, handle, delta, bounds);
}

function intersect(first: Rect, second: Rect): Rect {
  const [one, two] = [toEdges(first), toEdges(second)];

  const left = Math.max(one.left, two.left);
  const top = Math.max(one.top, two.top);
  const right = Math.max(left, Math.min(one.right, two.right));
  const bottom = Math.max(top, Math.min(one.bottom, two.bottom));

  return fromEdges({ left, top, right, bottom });
}
