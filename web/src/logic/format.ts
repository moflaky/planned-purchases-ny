// Text for money, dates and places.

export const NO_COST = "Cost not given";

const MONTHS = [
  "Jan", "Feb", "Mar", "Apr", "May", "Jun",
  "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/** "$47K", "$5.9M", "$178M": short enough for a list row. */
export function formatCostShort(cost: number | null): string {
  if (cost === null || cost <= 0) return NO_COST;
  // Each unit starts where the one below would round up to 1000 of itself.
  if (cost >= 999_500_000) return `$${(cost / 1e9).toFixed(1)}B`;
  if (cost >= 99_950_000) return `$${Math.round(cost / 1e6)}M`;
  if (cost >= 999_500) return `$${(cost / 1e6).toFixed(1)}M`;
  if (cost >= 1_000) return `$${Math.round(cost / 1e3)}K`;
  return `$${cost}`;
}

/** Every dollar, for the detail view. */
export function formatCostFull(cost: number | null): string {
  if (cost === null || cost <= 0) return NO_COST;
  return `$${cost.toLocaleString("en-US")}`;
}

/**
 * "2026-11-06" as "Nov 6, 2026".
 * It reads the digits and never builds a `Date`, so the visitor's time zone
 * cannot move the day.
 */
export function formatDate(isoText: string): string {
  const year = isoText.slice(0, 4);
  const month = MONTHS[Number(isoText.slice(5, 7)) - 1];
  const day = Number(isoText.slice(8, 10));
  return `${month} ${day}, ${year}`;
}

const NEW_YORK_DAY = new Intl.DateTimeFormat("en-US", {
  timeZone: "America/New_York",
  year: "numeric",
  month: "short",
  day: "numeric",
});

/**
 * The day in New York at a moment such as "2026-12-23T03:30:00Z": Dec 22, 2026.
 * The same for every visitor, wherever they are.
 */
export function formatDayInNewYork(timestamp: string): string {
  return NEW_YORK_DAY.format(new Date(timestamp));
}

/**
 * A title ending in "…" is only the start of the state's sentence. This gives
 * that sentence from the same point on, for a place that can show more of it.
 * Any other title gives null.
 */
export function wholeSentence(title: string, description: string): string | null {
  if (!title.endsWith("…")) return null;
  const start = title.slice(0, -1);
  const at = description.toLowerCase().indexOf(start.toLowerCase());
  return at < 0 ? null : start + description.slice(at + start.length);
}

/** "Rochester, Monroe County", or whichever half the filing has. */
export function formatPlace(city: string | null, county: string | null): string {
  return [city, county === null ? null : `${county} County`]
    .filter((part) => part !== null)
    .join(", ");
}

/** The refresh runs daily, so this allows for two missed runs. */
const STALE_AFTER_DAYS = 3;

/**
 * A warning when the file has not been rebuilt for more than three days, else
 * "". A refresh that stops or keeps refusing shows nowhere else on the page.
 */
export function staleWarning(generatedAt: string, now: number): string {
  const days = Math.floor((now - Date.parse(generatedAt)) / 86_400_000);
  return days > STALE_AFTER_DAYS
    ? `This list has not been refreshed for ${days} days and may be out of date.`
    : "";
}

export function countText(count: number, noun = "project"): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}
