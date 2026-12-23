// Speaks to screen readers through a live region.

/** Long enough for the region to be seen as empty before it is filled again. */
const PAUSE_MS = 100;

/**
 * A live region only speaks when its text changes, so the same sentence twice
 * in a row ("Saved to My leads.") would be heard once. Emptying it first and
 * filling it a moment later makes each one a change.
 *
 * `region` is asked every time: while a modal dialog is open, anything outside
 * it is silent.
 */
export function createAnnouncer(region: () => HTMLElement) {
  let timer = 0;
  return (text: string) => {
    const node = region();
    node.textContent = "";
    window.clearTimeout(timer);
    timer = window.setTimeout(() => (node.textContent = text), PAUSE_MS);
  };
}
