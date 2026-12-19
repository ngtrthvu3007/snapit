import type { Rect, Scale } from "./geometry";
import { physicalSize } from "./renderer";
import { drawShape, type Shape } from "./shapes";

/** Selection in source image pixels, rounded to avoid interpolation blur. */
export const exportSourceRect = (selection: Rect, scale: Scale): Rect => ({
  left: Math.round(selection.left * scale.width),
  top: Math.round(selection.top * scale.height),
  ...physicalSize(selection, scale),
});

/** Selection plus annotations as a PNG at native resolution. */
export async function composeExport(
  image: HTMLImageElement,
  selection: Rect,
  shapes: readonly Shape[],
  scale: Scale,
): Promise<Uint8Array> {
  const source = exportSourceRect(selection, scale);
  const { width, height } = source;

  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d")!;

  // copy screen pixels as-is
  context.imageSmoothingEnabled = false;
  context.drawImage(image, source.left, source.top, width, height, 0, 0, width, height);

  // annotations stay antialiased; map overlay CSS px onto the crop
  context.imageSmoothingEnabled = true;
  context.setTransform(scale.width, 0, 0, scale.height, -source.left, -source.top);
  for (const shape of shapes) {
    drawShape(context, shape);
  }

  const blob = await new Promise<Blob | null>((resolve) => {
    canvas.toBlob(resolve, "image/png");
  });
  if (!blob) {
    throw new Error("PNG encoding failed");
  }

  return new Uint8Array(await blob.arrayBuffer());
}
