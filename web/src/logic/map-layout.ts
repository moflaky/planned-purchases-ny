// Where the map and its pins go, in screen pixels.
//
// Counties near New York City and Albany are only a few pixels apart on a
// phone, far less than a finger needs. So each pin sits as close to its county
// as it can without touching another pin, and a line leads back to the county
// when it had to move.

/** Pins are circles this wide, the smallest comfortable touch target. */
export const PIN_SIZE = 44;

export interface Anchor {
  key: string;
  /** In the county drawing's own units. */
  x: number;
  y: number;
}

export interface Pin {
  key: string;
  /** Centre of the pin, in pixels. */
  x: number;
  y: number;
  /** Where the county is, in pixels. */
  anchorX: number;
  anchorY: number;
}

export interface MapLayout {
  width: number;
  height: number;
  /** Turns the county drawing's units into pixels. */
  scale: number;
  offsetX: number;
  offsetY: number;
  pins: Pin[];
}

const EDGE = 8;
const RING_STEP = 4;

interface Point {
  x: number;
  y: number;
}

/** The free spot nearest to `wanted`, searching outward in rings. */
function nearestFree(
  wanted: Point,
  taken: readonly Point[],
  width: number,
  height: number,
): Point | null {
  const half = PIN_SIZE / 2;
  const clamp = (n: number, max: number) => Math.min(Math.max(n, half), max - half);
  const reach = Math.hypot(width, height);
  for (let radius = 0; radius <= reach; radius += RING_STEP) {
    const steps = Math.max(1, Math.ceil((2 * Math.PI * radius) / RING_STEP));
    for (let step = 0; step < steps; step++) {
      // Start down and to the left, where the map has the most empty room.
      const angle = (3 * Math.PI) / 4 + (2 * Math.PI * step) / steps;
      const spot = {
        x: clamp(wanted.x + radius * Math.cos(angle), width),
        y: clamp(wanted.y + radius * Math.sin(angle), height),
      };
      if (taken.every((t) => Math.hypot(t.x - spot.x, t.y - spot.y) >= PIN_SIZE)) {
        return spot;
      }
    }
  }
  return null;
}

/**
 * Fits the drawing into `width` (and `maxHeight`) and places one pin per
 * anchor, in the order given. Earlier anchors get the better spots. The box
 * grows downward if the pins do not all fit beside the drawing.
 */
export function layoutMap(
  width: number,
  maxHeight: number,
  drawing: { width: number; height: number },
  anchors: readonly Anchor[],
): MapLayout {
  const scale = Math.min(
    (width - 2 * EDGE) / drawing.width,
    maxHeight / drawing.height,
  );
  const offsetX = (width - drawing.width * scale) / 2;
  const offsetY = EDGE;

  let height = drawing.height * scale + 2 * EDGE;
  for (;;) {
    const pins: Pin[] = [];
    for (const anchor of anchors) {
      const anchorX = offsetX + anchor.x * scale;
      const anchorY = offsetY + anchor.y * scale;
      const spot = nearestFree({ x: anchorX, y: anchorY }, pins, width, height);
      if (spot === null) break;
      pins.push({ key: anchor.key, anchorX, anchorY, ...spot });
    }
    if (pins.length === anchors.length) {
      return { width, height: Math.ceil(height), scale, offsetX, offsetY, pins };
    }
    height += PIN_SIZE / 2;
  }
}
