import { ARROW_HEAD, MARKER_ALPHA, TEXT, TOOL_WIDTH } from "./constants";
import type { Point } from "./geometry";

export type Tool = "pen" | "line" | "arrow" | "rect" | "marker" | "text";
/** Coordinates in overlay CSS px. For text, `width` is the font size. */
export type Shape = {
  tool: Tool;
  color: string;
  width: number;
  points: Point[];
  text?: string;
};

/** Record every pointer point; other tools keep only start and end. */
export const FREEHAND_TOOLS: ReadonlySet<Tool> = new Set(["pen", "marker"]);

export const newShape = (tool: Tool, color: string, start: Point): Shape => ({
  tool,
  color,
  width: TOOL_WIDTH[tool],
  points: [start],
});

/** Empty or whitespace-only text makes no shape. */
export const textShape = (text: string, position: Point, color: string): Shape | null =>
  text.trim() ? { ...newShape("text", color, position), text } : null;

/** The two wing tips of an arrow pointing at `tip`. */
export function arrowHead(tail: Point, tip: Point, size: number): [Point, Point] {
  const shaftAngle = Math.atan2(tip.top - tail.top, tip.left - tail.left);
  const wing = (offset: number) => ({
    left: tip.left - size * Math.cos(shaftAngle + offset),
    top: tip.top - size * Math.sin(shaftAngle + offset),
  });

  return [wing(ARROW_HEAD.angle), wing(-ARROW_HEAD.angle)];
}

type DrawFunction = (
  context: CanvasRenderingContext2D,
  shape: Shape,
  start: Point,
  end: Point,
) => void;

function tracePath(context: CanvasRenderingContext2D, points: Point[]) {
  const [first, ...rest] = points;

  context.beginPath();
  context.moveTo(first.left, first.top);
  for (const point of rest) {
    context.lineTo(point.left, point.top);
  }
}

function strokePath(context: CanvasRenderingContext2D, points: Point[]) {
  tracePath(context, points);
  context.stroke();
}

function fillPolygon(context: CanvasRenderingContext2D, points: Point[]) {
  tracePath(context, points);
  context.closePath();
  context.fill();
}

const DRAW: Record<Tool, DrawFunction> = {
  pen: (context, shape) => strokePath(context, shape.points),
  marker: (context, shape) => {
    context.globalAlpha = MARKER_ALPHA;
    context.lineCap = "butt";
    strokePath(context, shape.points);
  },
  line: (context, _shape, start, end) => strokePath(context, [start, end]),
  arrow: (context, shape, start, end) => {
    strokePath(context, [start, end]);
    const size = Math.max(
      ARROW_HEAD.minSize,
      shape.width * ARROW_HEAD.sizePerStrokeWidth,
    );
    fillPolygon(context, [end, ...arrowHead(start, end, size)]);
  },
  rect: (context, _shape, start, end) =>
    context.strokeRect(
      Math.min(start.left, end.left),
      Math.min(start.top, end.top),
      Math.abs(end.left - start.left),
      Math.abs(end.top - start.top),
    ),
  text: (context, shape, start) => {
    context.font = `${shape.width}px ${TEXT.fontFamily}`;
    context.textBaseline = "top";
    const lineHeight = shape.width * TEXT.lineHeight;
    const lines = (shape.text ?? "").split("\n");

    lines.forEach((line, index) => {
      context.fillText(line, start.left, start.top + index * lineHeight);
    });
  },
};

/** Draws in the context's current transform; export scales the context first. */
export function drawShape(context: CanvasRenderingContext2D, shape: Shape) {
  const start = shape.points[0];
  const end = shape.points[shape.points.length - 1];

  context.save();
  context.strokeStyle = context.fillStyle = shape.color;
  context.lineWidth = shape.width;
  context.lineCap = context.lineJoin = "round";

  DRAW[shape.tool](context, shape, start, end);

  context.restore();
}
