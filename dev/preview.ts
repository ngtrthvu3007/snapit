// Overlay editor in a plain browser on a fake 2× screen, no Tauri.
// Open http://localhost:1420/dev/preview.html while `npm run dev` runs.
// Add ?image=<path> to use a real image as the screen (cover-cropped).
import { SHORTCUT_CODES } from "../src/constants";
import { Editor } from "../src/editor";
import { hasCommandKey } from "../src/keyboard";
import { mountToolbar } from "../src/toolbar";

const FAKE_SCREEN = {
  pixelRatio: 2,
  gradient: ["#4a90d9", "#d94a8c"],
  label: "Fake desktop",
  labelColor: "#fff",
  labelFontSize: 48,
  labelPosition: { left: 80, top: 120 },
} as const;

/** Window-sized canvas at the fake Retina resolution. */
function screenCanvas() {
  const ratio = FAKE_SCREEN.pixelRatio;
  const canvas = document.createElement("canvas");
  canvas.width = innerWidth * ratio;
  canvas.height = innerHeight * ratio;
  return { canvas, context: canvas.getContext("2d")!, ratio };
}

/** Real image covering the fake screen, centre-cropped like object-fit: cover. */
async function screenFromImage(source: string): Promise<string> {
  const picture = new Image();
  picture.src = source;
  await picture.decode();

  const { canvas, context } = screenCanvas();
  const cover = Math.max(
    canvas.width / picture.naturalWidth,
    canvas.height / picture.naturalHeight,
  );
  const width = picture.naturalWidth * cover;
  const height = picture.naturalHeight * cover;
  context.drawImage(
    picture,
    (canvas.width - width) / 2,
    (canvas.height - height) / 2,
    width,
    height,
  );

  return canvas.toDataURL();
}

function fakeScreenshot(): string {
  const { canvas, context, ratio } = screenCanvas();
  const gradient = context.createLinearGradient(0, 0, canvas.width, canvas.height);
  FAKE_SCREEN.gradient.forEach((color, index) => gradient.addColorStop(index, color));
  context.fillStyle = gradient;
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.fillStyle = FAKE_SCREEN.labelColor;
  context.font = `${FAKE_SCREEN.labelFontSize * ratio}px sans-serif`;
  context.fillText(
    FAKE_SCREEN.label,
    FAKE_SCREEN.labelPosition.left * ratio,
    FAKE_SCREEN.labelPosition.top * ratio,
  );
  return canvas.toDataURL();
}

const imageParameter = new URLSearchParams(location.search).get("image");

const image = new Image();
image.src = imageParameter ? await screenFromImage(imageParameter) : fakeScreenshot();
await image.decode();
const canvas = document.createElement("canvas");
document.body.append(canvas);
const editor = new Editor(canvas, image);
(window as unknown as { editor: Editor }).editor = editor;

const log = (action: string) => () => console.log(action);
mountToolbar(editor, { copy: log("copy"), save: log("save"), close: log("close") });
addEventListener("keydown", (event) => {
  if (hasCommandKey(event) && event.code === SHORTCUT_CODES.undo) editor.undo();
});
