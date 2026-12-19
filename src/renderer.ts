import { FRAME, MASK_COLOR, SIZE_LABEL } from "./constants";
import type { Rect, Scale } from "./geometry";
import { drawShape, type Shape } from "./shapes";

type Scene = {
  image: HTMLImageElement;
  /** Window size, CSS px. */
  viewport: Rect;
  scale: Scale;
  selection: Rect | null;
  shapes: readonly Shape[];
};

/** Native (image pixel) size of a rect, rounded. */
export const physicalSize = (rect: Rect, scale: Scale) => ({
  width: Math.round(rect.width * scale.width),
  height: Math.round(rect.height * scale.height),
});

/** Frozen screen dimmed outside the selection, plus annotations and frame. */
export function renderScene(context: CanvasRenderingContext2D, scene: Scene) {
  const { image, viewport, selection } = scene;

  context.clearRect(0, 0, viewport.width, viewport.height);
  context.drawImage(image, 0, 0, viewport.width, viewport.height);

  context.fillStyle = MASK_COLOR;
  context.fillRect(0, 0, viewport.width, viewport.height);

  if (!selection) {
    return;
  }

  renderSelection(context, scene, selection);
  renderFrame(context, selection);
  renderSizeLabel(context, selection, scene.scale);
}

/** Redraws the undimmed image inside the selection, with annotations clipped to it. */
function renderSelection(
  context: CanvasRenderingContext2D,
  { image, scale, shapes }: Scene,
  selection: Rect,
) {
  const { left, top, width, height } = selection;
  const source = {
    left: left * scale.width,
    top: top * scale.height,
    width: width * scale.width,
    height: height * scale.height,
  };

  context.drawImage(
    image,
    source.left,
    source.top,
    source.width,
    source.height,
    left,
    top,
    width,
    height,
  );

  context.save();
  context.beginPath();
  context.rect(left, top, width, height);
  context.clip();

  for (const shape of shapes) {
    drawShape(context, shape);
  }

  context.restore();
}

function renderFrame(context: CanvasRenderingContext2D, selection: Rect) {
  const { left, top, width, height } = selection;
  const { handleSize, hairlineOffset } = FRAME;
  const halfHandle = handleSize / 2;

  context.save();
  context.strokeStyle = context.fillStyle = FRAME.color;

  context.setLineDash([...FRAME.dash]);
  context.strokeRect(
    left + hairlineOffset,
    top + hairlineOffset,
    width - 2 * hairlineOffset,
    height - 2 * hairlineOffset,
  );

  for (const [anchorX, anchorY] of FRAME.handleAnchors) {
    const handleX = left + width * anchorX - halfHandle;
    const handleY = top + height * anchorY - halfHandle;
    context.fillRect(handleX, handleY, handleSize, handleSize);
  }

  context.restore();
}

/** "W × H" in native pixels above the selection, or inside it when there is no room. */
function renderSizeLabel(
  context: CanvasRenderingContext2D,
  selection: Rect,
  scale: Scale,
) {
  const label = SIZE_LABEL;
  const size = physicalSize(selection, scale);
  const text = `${size.width} × ${size.height}`;

  context.save();
  context.font = label.font;

  const width = context.measureText(text).width + 2 * label.paddingX;
  const above = selection.top - label.height - label.gap;
  const top = above >= 0 ? above : selection.top + label.gap;

  context.fillStyle = label.background;
  context.fillRect(selection.left, top, width, label.height);

  context.fillStyle = label.color;
  context.fillText(text, selection.left + label.paddingX, top + label.baseline);

  context.restore();
}
