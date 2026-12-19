export const byId = <ElementType extends HTMLElement = HTMLElement>(id: string) =>
  document.getElementById(id) as ElementType;

type ElementOptions = { id?: string; className?: string; title?: string };

/** `title` doubles as aria-label. */
export function createElement<Tag extends keyof HTMLElementTagNameMap>(
  tag: Tag,
  options: ElementOptions = {},
) {
  const element = document.createElement(tag);

  if (options.id) element.id = options.id;
  if (options.className) element.className = options.className;

  if (options.title) {
    element.title = options.title;
    element.setAttribute("aria-label", options.title);
  }

  return element;
}
