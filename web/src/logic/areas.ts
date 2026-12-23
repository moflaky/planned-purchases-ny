// An "area" is what one map pin stands for: a county, except that the five
// counties of New York City share one pin because they are too small to
// separate on a state map.

export const NEW_YORK_CITY = "New York City";

const CITY_COUNTIES = new Set([
  "Bronx",
  "Kings",
  "New York",
  "Queens",
  "Richmond",
]);

/** Maps a county to its area, or null when the map cannot place it. */
export type AreaOf = (county: string | null) => string | null;

export function areaFinder(mapCounties: Iterable<string>): AreaOf {
  const known = new Set(mapCounties);
  return (county) => {
    if (county === null || !known.has(county)) return null;
    return CITY_COUNTIES.has(county) ? NEW_YORK_CITY : county;
  };
}

/** "New York City" or "Monroe County". */
export function areaName(area: string): string {
  return area === NEW_YORK_CITY ? area : `${area} County`;
}
