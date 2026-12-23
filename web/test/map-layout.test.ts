import { describe, expect, it } from "vitest";

import { areaFinder } from "../src/logic/areas";
import { layoutMap, PIN_SIZE } from "../src/logic/map-layout";
import { COUNTIES, MAP_HEIGHT, MAP_WIDTH } from "../src/map/ny-counties";

const drawing = { width: MAP_WIDTH, height: MAP_HEIGHT };
const areaOf = areaFinder(COUNTIES.map((c) => c.name));
// One anchor per possible pin: the worst case is a project in every county.
const anchors = [
  ...new Map(
    COUNTIES.map((c) => [areaOf(c.name)!, { key: areaOf(c.name)!, x: c.x, y: c.y }]),
  ).values(),
];

it("draws all 62 counties, which make 58 pins", () => {
  expect(COUNTIES).toHaveLength(62);
  expect(anchors).toHaveLength(58);
});

describe.each([
  ["a small phone", 300],
  ["a 390 px phone", 350],
  ["a computer", 880],
])("on %s", (_, width) => {
  const layout = layoutMap(width, 460, drawing, anchors);

  it("places every pin inside the box", () => {
    expect(layout.pins).toHaveLength(anchors.length);
    for (const pin of layout.pins) {
      expect(pin.x).toBeGreaterThanOrEqual(PIN_SIZE / 2);
      expect(pin.x).toBeLessThanOrEqual(width - PIN_SIZE / 2);
      expect(pin.y).toBeGreaterThanOrEqual(PIN_SIZE / 2);
      expect(pin.y).toBeLessThanOrEqual(layout.height - PIN_SIZE / 2);
    }
  });

  it("never lets two pins overlap", () => {
    for (const [i, a] of layout.pins.entries()) {
      for (const b of layout.pins.slice(i + 1)) {
        expect(Math.hypot(a.x - b.x, a.y - b.y)).toBeGreaterThanOrEqual(PIN_SIZE - 0.001);
      }
    }
  });
});

it("leaves a lone pin on its county", () => {
  const erie = anchors.find((a) => a.key === "Erie")!;
  const [pin] = layoutMap(880, 460, drawing, [erie]).pins;
  expect(Math.hypot(pin!.x - pin!.anchorX, pin!.y - pin!.anchorY)).toBeLessThan(1);
});
