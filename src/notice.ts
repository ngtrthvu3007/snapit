import { NOTICE_DURATION_MS } from "./constants";
import { createElement } from "./dom";

const notice = createElement("div", { id: "notice" });
notice.setAttribute("role", "alert");
notice.hidden = true;
document.body.append(notice);

let hideTimer: ReturnType<typeof setTimeout> | undefined;

/** Errors show inside the overlay because it covers system dialogs. */
export function showNotice(message: string) {
  notice.textContent = message;
  notice.hidden = false;
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => (notice.hidden = true), NOTICE_DURATION_MS);
}
