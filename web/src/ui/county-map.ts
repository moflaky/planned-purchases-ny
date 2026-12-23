// The drawn county map with one pin button per area that has projects.
// The drawing is SVG; the pins are ordinary buttons laid over it.

import { type AreaOf, areaName } from "../logic/areas";
import { countText } from "../logic/format";
import { type Anchor, layoutMap } from "../logic/map-layout";
import { COUNTIES, MAP_HEIGHT, MAP_WIDTH } from "../map/ny-counties";
import { button, el } from "./dom";

export interface MapView {
  byArea: ReadonlyMap<string, number>;
  /** The area the list is filtered to. */
  chosen: string | null;
  /** The area of the project being read, shaded to show where it is. */
  highlighted: string | null;
}

const SVG = "http://www.w3.org/2000/svg";
/** Tallest the drawing gets, so the detail stays on screen beside the list. */
const MAX_DRAWING_HEIGHT = 400;
/** A pin this far from its county gets a line back to it. */
const LINE_FROM = 12;

function svg<K extends keyof SVGElementTagNameMap>(
  tag: K,
  attributes: Record<string, string | number> = {},
): SVGElementTagNameMap[K] {
  const node = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) {
    node.setAttribute(name, String(value));
  }
  return node;
}

/**
 * Where each area's pin belongs, in drawing units. New York City's is the
 * middle of its five counties, weighted by size.
 */
function areaAnchors(areaOf: AreaOf): Map<string, Anchor> {
  const sums = new Map<string, { x: number; y: number; weight: number }>();
  for (const county of COUNTIES) {
    const key = areaOf(county.name)!;
    const sum = sums.get(key) ?? { x: 0, y: 0, weight: 0 };
    sum.x += county.x * county.area;
    sum.y += county.y * county.area;
    sum.weight += county.area;
    sums.set(key, sum);
  }
  return new Map(
    [...sums].map(([key, s]) => [key, { key, x: s.x / s.weight, y: s.y / s.weight }]),
  );
}

export function createCountyMap(
  host: HTMLElement,
  areaOf: AreaOf,
  onPick: (area: string) => void,
) {
  const anchors = areaAnchors(areaOf);
  const drawing = svg("svg", { "aria-hidden": "true", focusable: "false" });
  const land = svg("g");
  const lines = svg("g", { class: "pin-lines" });
  const counties = COUNTIES.map((county) => {
    const path = svg("path", { d: county.path, class: "county" });
    land.append(path);
    return { area: areaOf(county.name)!, path };
  });
  drawing.append(land, lines);
  const pinLayer = el("div", { class: "pins" });
  host.replaceChildren(drawing, pinLayer);

  const pins = new Map<string, HTMLButtonElement>();
  let view: MapView = { byArea: new Map(), chosen: null, highlighted: null };

  function pinFor(key: string): HTMLButtonElement {
    let pin = pins.get(key);
    if (!pin) {
      pin = button("", () => onPick(key), { class: "pin", "data-area": key });
      pin.append(el("span", { class: "pin-count" }));
      pins.set(key, pin);
    }
    return pin;
  }

  function draw() {
    const width = host.clientWidth;
    if (width === 0) return; // Hidden; the resize observer calls again.

    // New York City first and then by name, so a pin's place depends only on
    // which areas are shown, never on their counts.
    const shown = [...view.byArea.keys()].sort(
      (a, b) =>
        Number(b === "New York City") - Number(a === "New York City") ||
        a.localeCompare(b, "en"),
    );
    const layout = layoutMap(
      width,
      MAX_DRAWING_HEIGHT,
      { width: MAP_WIDTH, height: MAP_HEIGHT },
      shown.map((key) => anchors.get(key)!),
    );

    drawing.setAttribute("width", String(layout.width));
    drawing.setAttribute("height", String(layout.height));
    drawing.setAttribute("viewBox", `0 0 ${layout.width} ${layout.height}`);
    land.setAttribute(
      "transform",
      `translate(${layout.offsetX} ${layout.offsetY}) scale(${layout.scale})`,
    );
    for (const { area, path } of counties) {
      path.classList.toggle("has-projects", view.byArea.has(area));
      path.classList.toggle("highlighted", area === (view.chosen ?? view.highlighted));
    }

    lines.replaceChildren();
    const nodes = layout.pins.map((spot) => {
      if (Math.hypot(spot.x - spot.anchorX, spot.y - spot.anchorY) > LINE_FROM) {
        lines.append(
          svg("line", { x1: spot.anchorX, y1: spot.anchorY, x2: spot.x, y2: spot.y }),
          svg("circle", { cx: spot.anchorX, cy: spot.anchorY, r: 2.5 }),
        );
      }
      const pin = pinFor(spot.key);
      const count = view.byArea.get(spot.key)!;
      pin.firstElementChild!.textContent = String(count);
      pin.setAttribute("aria-label", `${areaName(spot.key)}: ${countText(count)}`);
      pin.setAttribute("aria-pressed", String(view.chosen === spot.key));
      pin.classList.toggle("current", view.highlighted === spot.key);
      // Set through the style object, which a content security policy allows.
      pin.style.left = `${spot.x}px`;
      pin.style.top = `${spot.y}px`;
      return pin;
    });

    // Tab order follows the names, which is easier to predict than position.
    nodes.sort((a, b) => a.dataset.area!.localeCompare(b.dataset.area!, "en"));
    const same =
      nodes.length === pinLayer.children.length &&
      nodes.every((node, i) => pinLayer.children[i] === node);
    if (!same) {
      const focused = document.activeElement as HTMLElement | null;
      pinLayer.replaceChildren(...nodes);
      if (focused && nodes.includes(focused as HTMLButtonElement)) focused.focus();
    }
  }

  // Drawing changes the map's height. Done inside the observer's own callback,
  // that makes Safari report an error, so it waits for the next frame.
  new ResizeObserver(() => requestAnimationFrame(draw)).observe(host);

  return {
    render(next: MapView) {
      view = next;
      draw();
    },
  };
}
