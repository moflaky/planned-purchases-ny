// Which projects to show, in what order, and how many each area has.

import type { Project, Stage } from "../contract";
import type { AreaOf } from "./areas";

export interface Filters {
  /** An id from `equipment_types`. */
  type: string | null;
  stage: Stage | null;
  area: string | null;
}

export type FilterName = keyof Filters;

export const NO_FILTERS: Filters = { type: null, stage: null, area: null };

export type SortOrder = "newest" | "cost";

export function filterProjects(
  projects: readonly Project[],
  filters: Filters,
  areaOf: AreaOf,
): Project[] {
  return projects.filter(
    (p) =>
      (filters.type === null || p.types.includes(filters.type)) &&
      (filters.stage === null || p.stage === filters.stage) &&
      (filters.area === null || areaOf(p.county) === filters.area),
  );
}

// ISO dates and project numbers sort correctly as plain text.
const descending = (a: string, b: string) => (a < b ? 1 : a > b ? -1 : 0);

const newestFirst = (a: Project, b: Project) =>
  descending(a.received_on, b.received_on) || descending(a.id, b.id);

const largestFirst = (a: Project, b: Project) =>
  // A missing cost counts as less than any real one, so it sorts last.
  (b.cost_usd ?? 0) - (a.cost_usd ?? 0) || newestFirst(a, b);

/**
 * Ties end at the project number, which is unique, so the order never depends
 * on how the daily job happened to write the file.
 */
export function sortProjects(
  projects: readonly Project[],
  order: SortOrder,
): Project[] {
  return [...projects].sort(order === "cost" ? largestFirst : newestFirst);
}

export interface MapCounts {
  byArea: Map<string, number>;
  /** Projects with no county, or one the map does not know. */
  unplaced: number;
}

/**
 * Counts for the pins, under every filter except the area: choosing a pin must
 * not make the other pins disappear.
 */
export function countByArea(
  projects: readonly Project[],
  filters: Filters,
  areaOf: AreaOf,
): MapCounts {
  const byArea = new Map<string, number>();
  let unplaced = 0;
  for (const p of filterProjects(projects, { ...filters, area: null }, areaOf)) {
    const area = areaOf(p.county);
    if (area === null) unplaced += 1;
    else byArea.set(area, (byArea.get(area) ?? 0) + 1);
  }
  return { byArea, unplaced };
}

/**
 * For an empty list: which single filter, if cleared, would show something,
 * and how much. An empty answer means only clearing several will help.
 */
export function filtersToClear(
  projects: readonly Project[],
  filters: Filters,
  areaOf: AreaOf,
): { filter: FilterName; count: number }[] {
  return (Object.keys(filters) as FilterName[])
    .filter((filter) => filters[filter] !== null)
    .map((filter) => ({
      filter,
      count: filterProjects(projects, { ...filters, [filter]: null }, areaOf)
        .length,
    }))
    .filter((choice) => choice.count > 0);
}
