import { DEFAULT_COLOR } from "./constants";
import {
  applyDrag,
  clampPoint,
  type Handle,
  type Offset,
  hitHandle,
  type Point,
  type Rect,
  rectFromPoints,
  type Scale,
  settleSelection,
  snapToPixel,
} from "./geometry";
import { renderScene } from "./renderer";
import { FREEHAND_TOOLS, newShape, type Shape, textShape, type Tool } from "./shapes";
import { TextInput } from "./text-input";

const HANDLE_CURSOR: Record<Handle, string> = {
  top: "ns-resize",
  bottom: "ns-resize",
  left: "ew-resize",
  right: "ew-resize",
  "top-right": "nesw-resize",
  "bottom-left": "nesw-resize",
  "top-left": "nwse-resize",
  "bottom-right": "nwse-resize",
  move: "move",
};

/** `handle: "new"` means drawing a new selection. */
type SelectionDrag = {
  handle: Handle | "new";
  start: Point;
  original: Rect | null;
};

const pointOf = (event: PointerEvent): Point =>
  snapToPixel({ left: event.clientX, top: event.clientY }, devicePixelRatio);

const offset = (from: Point, to: Point): Offset => ({
  horizontal: to.left - from.left,
  vertical: to.top - from.top,
});

/** Selection and annotations over one monitor's frozen image. */
export class Editor {
  selection: Rect | null = null;
  readonly shapes: Shape[] = [];
  tool: Tool | null = null;
  color = DEFAULT_COLOR;

  /** Called after every render. */
  onChange: () => void = () => {};

  private readonly context: CanvasRenderingContext2D;
  private drag: SelectionDrag | null = null;
  private drawing: Shape | null = null;
  private textInput: TextInput | null = null;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    readonly image: HTMLImageElement,
  ) {
    this.context = canvas.getContext("2d")!;

    // the window may resize after showing (Linux goes fullscreen late)
    addEventListener("resize", () => this.fitCanvas());

    canvas.addEventListener("pointerdown", (event) => this.onPointerDown(event));
    canvas.addEventListener("pointermove", (event) => this.onPointerMove(event));
    canvas.addEventListener("pointerup", () => this.onPointerUp());
    // the system took the pointer away: end the drag, or it follows the mouse forever
    canvas.addEventListener("pointercancel", () => this.onPointerUp());
    // the webview's own menu has Reload, which would throw the drawing away
    addEventListener("contextmenu", (event) => event.preventDefault());

    this.fitCanvas();
  }

  /** Image px per CSS px; read live because the window can resize. */
  get scale(): Scale {
    return {
      width: this.image.naturalWidth / innerWidth,
      height: this.image.naturalHeight / innerHeight,
    };
  }

  get bounds(): Rect {
    return { left: 0, top: 0, width: innerWidth, height: innerHeight };
  }

  /** True while the selection itself is dragged (toolbar hidden). */
  get adjusting(): boolean {
    return this.drag !== null;
  }

  /** Selects the whole screen; existing shapes stay inside it. */
  selectAll() {
    this.selection = this.bounds;
    this.render();
  }

  /** Also recolours the text being typed, so it matches the committed shape. */
  setColor(color: string) {
    this.color = color;
    this.textInput?.setColor(color);
  }

  undo() {
    this.shapes.pop();
    this.render();
  }

  /** Turns the open text box into a shape; empty text is dropped. */
  commitText() {
    const input = this.textInput;
    if (!input) {
      return;
    }

    this.closeTextInput();

    const shape = textShape(input.value, input.position, this.color);
    if (shape) {
      this.shapes.push(shape);
    }

    this.render();
  }

  closeTextInput() {
    this.textInput?.remove();
    this.textInput = null;
  }

  render() {
    const shapes = this.drawing ? [...this.shapes, this.drawing] : this.shapes;

    renderScene(this.context, {
      image: this.image,
      viewport: this.bounds,
      scale: this.scale,
      selection: this.selection,
      shapes,
    });

    this.onChange();
  }

  private fitCanvas() {
    const pixelRatio = devicePixelRatio;

    this.canvas.width = innerWidth * pixelRatio;
    this.canvas.height = innerHeight * pixelRatio;
    this.context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);

    this.render();
  }

  private onPointerDown(event: PointerEvent) {
    // left button, touch or pen tip only
    if (event.button !== 0) {
      return;
    }

    // clicking elsewhere commits the text being typed
    if (this.textInput) {
      return this.commitText();
    }

    const point = pointOf(event);
    const handle = this.handleAt(point);

    if (this.tool && handle === "move") {
      this.startAnnotation(this.tool, point);
    } else if (handle) {
      this.drag = { handle, start: point, original: this.selection };
    } else if (this.shapes.length === 0) {
      // once something is drawn, clicking outside must not throw it away
      this.drag = { handle: "new", start: point, original: null };
    } else {
      return;
    }

    this.canvas.setPointerCapture(event.pointerId);
  }

  private onPointerMove(event: PointerEvent) {
    const point = clampPoint(pointOf(event), this.bounds);

    if (this.drawing) {
      return this.extendAnnotation(point);
    }

    if (this.drag) {
      return this.dragSelection(this.drag, point);
    }

    this.canvas.style.cursor = this.cursorAt(point);
  }

  private onPointerUp() {
    if (this.drawing) {
      if (this.drawing.points.length > 1) {
        this.shapes.push(this.drawing);
      }
      this.drawing = null;
    }

    if (this.drag && this.selection) {
      this.selection = settleSelection(this.selection, this.drag.original);
    }
    this.drag = null;

    this.render();
  }

  private handleAt(point: Point): Handle | null {
    return this.selection && hitHandle(this.selection, point);
  }

  private startAnnotation(tool: Tool, point: Point) {
    if (tool !== "text") {
      this.drawing = newShape(tool, this.color, point);
      return;
    }

    this.textInput = new TextInput(
      point,
      this.color,
      () => this.commitText(),
      () => this.closeTextInput(),
    );
  }

  private extendAnnotation(point: Point) {
    const shape = this.drawing!;

    if (FREEHAND_TOOLS.has(shape.tool)) {
      shape.points.push(point);
    } else {
      shape.points[1] = point;
    }

    this.render();
  }

  private dragSelection(drag: SelectionDrag, point: Point) {
    if (drag.handle === "new") {
      this.selection = rectFromPoints(drag.start, point);
    } else {
      const movement = offset(drag.start, point);
      this.selection = applyDrag(drag.original!, drag.handle, movement, this.bounds);
    }

    this.render();
  }

  private cursorAt(point: Point): string {
    const handle = this.handleAt(point);

    // inside the selection with a tool picked: drawing, not moving
    if (handle === "move" && this.tool) {
      return this.tool === "text" ? "text" : "crosshair";
    }

    return handle ? HANDLE_CURSOR[handle] : "crosshair";
  }
}
