import { TEXT, TOOL_WIDTH } from "./constants";
import { createElement } from "./dom";
import type { Point } from "./geometry";

/** Floating textarea for typing an annotation. */
export class TextInput {
  private readonly element = createElement("textarea", { className: "text-input" });

  constructor(
    readonly position: Point,
    color: string,
    onCommit: () => void,
    onCancel: () => void,
  ) {
    const element = this.element;

    element.wrap = "off"; // only Shift+Enter breaks lines, matching the committed text
    element.rows = 1;

    Object.assign(element.style, {
      left: `${position.left}px`,
      top: `${position.top}px`,
      color,
      fontSize: `${TOOL_WIDTH.text}px`,
      fontFamily: TEXT.fontFamily,
      lineHeight: String(TEXT.lineHeight),
    });

    element.addEventListener("keydown", (event) => {
      // Esc and shortcuts while typing affect only the text box
      event.stopPropagation();

      if (event.key === "Escape") {
        onCancel();
      } else if (event.key === "Enter" && !event.shiftKey) {
        event.preventDefault();
        onCommit();
      }
    });

    element.addEventListener("input", () => this.fitContent());

    document.body.append(element);

    // focus after the pointer event ends, or the canvas takes focus back
    requestAnimationFrame(() => element.focus());
  }

  get value(): string {
    return this.element.value;
  }

  remove() {
    this.element.remove();
  }

  /** Grows with content: no soft wrap, no scrollbars. */
  private fitContent() {
    const style = this.element.style;

    style.width = style.height = "auto";
    style.width = `${this.element.scrollWidth}px`;
    style.height = `${this.element.scrollHeight}px`;
  }
}
