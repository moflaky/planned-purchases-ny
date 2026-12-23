// Redrawing replaces controls, which would drop a keyboard user's place.

/**
 * Runs `redraw`, which rebuilds what is inside `host`, then focuses the new
 * copy of the control that had focus. Controls are matched by `data-key`.
 */
export function keepingFocus(host: HTMLElement, redraw: () => void): void {
  const focused = document.activeElement;
  const key = focused && host.contains(focused) ? focused.getAttribute("data-key") : null;
  redraw();
  if (key) {
    host
      .querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`)
      ?.focus({ preventScroll: true });
  }
}
