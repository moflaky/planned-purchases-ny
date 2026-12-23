import { everyCounty, makeFile, makeProject } from "../test/data/make-projects";
import {
  expect,
  isPhone,
  open,
  pin,
  pins,
  rowIds,
  rows,
  showMap,
  sidewaysScroll,
  test,
  typeButton,
} from "./support";

/** Each pin's area and the number it shows. */
const pinCounts = async (page: Parameters<typeof pins>[0]) =>
  Object.fromEntries(
    await pins(page).evaluateAll((nodes) =>
      nodes.map((n): [string, number] => [n.getAttribute("data-area")!, Number(n.textContent)]),
    ),
  );

test.describe("P4 county map", () => {
  test("P4 pins count each county, with one pin for New York City", async ({ page }) => {
    await open(page);
    await showMap(page);
    expect(await pinCounts(page)).toEqual({
      Albany: 1,
      Erie: 1,
      // Manhattan, Brooklyn and Queens.
      "New York City": 3,
      "St. Lawrence": 1,
    });
    await expect(pin(page, "New York City")).toHaveAccessibleName("New York City: 3 projects");
    await expect(pin(page, "Erie")).toHaveAccessibleName("Erie County: 1 project");
  });

  test("P4 counts follow the other filters", async ({ page }) => {
    await open(page);
    await showMap(page);
    await typeButton(page, "Beds").click();
    expect(await pinCounts(page)).toEqual({ "New York City": 1 });
  });

  test("P4 choosing a pin filters the list to its count, and again clears it", async ({ page }) => {
    await open(page);
    await showMap(page);
    const counts = await pinCounts(page);
    for (const [area, count] of Object.entries(counts)) {
      await pin(page, area).click();
      await expect(pin(page, area)).toHaveAttribute("aria-pressed", "true");
      await expect(rows(page)).toHaveCount(count);
      // The other pins stay, so the visitor can move straight to another.
      expect(await pinCounts(page)).toEqual(counts);
      await pin(page, area).click();
      await expect(rows(page)).toHaveCount(8);
    }
    await pin(page, "New York City").click();
    expect(await rowIds(page)).toEqual(["900002", "900003", "900006"]);
    await page.getByRole("button", { name: /clear the county filter/ }).click();
    await expect(rows(page)).toHaveCount(8);
  });

  test("P4 with every county in use, each pin can still be pressed", async ({ page }) => {
    await open(page, everyCounty());
    await showMap(page);
    await expect(pins(page)).toHaveCount(58);
    const problems = await page.locator("#map").evaluate((map) => {
      const bounds = map.getBoundingClientRect();
      const boxes = [...map.querySelectorAll<HTMLElement>(".pin")].map((node) => {
        const r = node.getBoundingClientRect();
        return { area: node.dataset.area, r, x: r.x + r.width / 2, y: r.y + r.height / 2 };
      });
      const found: string[] = [];
      for (const [i, a] of boxes.entries()) {
        if (a.r.width < 44 || a.r.height < 44) found.push(`${a.area} is small`);
        if (a.r.left < bounds.left - 0.5 || a.r.right > bounds.right + 0.5) {
          found.push(`${a.area} leaves the map`);
        }
        for (const b of boxes.slice(i + 1)) {
          if (Math.hypot(a.x - b.x, a.y - b.y) < 43.9) found.push(`${a.area} overlaps ${b.area}`);
        }
      }
      return found;
    });
    expect(problems).toEqual([]);
    // A real press at its centre reaches each pin, not a neighbour.
    for (const area of ["New York City", "Nassau", "Westchester", "Rockland", "Albany"]) {
      await pin(page, area).click();
      await expect(pin(page, area)).toHaveAttribute("aria-pressed", "true");
      await pin(page, area).click();
    }
    expect(await sidewaysScroll(page)).toBe(0);
  });

  test("P4 the list gives the county that each pin counts", async ({ page }) => {
    await open(page, everyCounty());
    await showMap(page);
    const listed = await rows(page).locator(".row-who").allTextContents();
    for (const [area, count] of Object.entries(await pinCounts(page))) {
      const counties =
        area === "New York City" ? ["Bronx", "Kings", "New York", "Queens", "Richmond"] : [area];
      const inList = listed.filter((who) => counties.some((c) => who.endsWith(`, ${c} County`)));
      expect(inList, area).toHaveLength(count);
    }
  });

  test("P4 pins move with the screen size", async ({ page }) => {
    test.skip(isPhone(page), "resizes a computer window down to a phone");
    await open(page);
    await page.setViewportSize({ width: 390, height: 844 });
    await showMap(page);
    await expect(pins(page)).toHaveCount(4);
    expect(await sidewaysScroll(page)).toBe(0);
  });
});

test.describe("edge case: projects the map cannot place", () => {
  test("edge: no county is in the list, not on the map, and the page says how many", async ({ page }) => {
    await open(page);
    await showMap(page);
    await expect(rows(page)).toHaveCount(8);
    const onMap = Object.values(await pinCounts(page)).reduce((a, b) => a + b, 0);
    expect(onMap).toBe(6);
    await expect(page.locator("#unmapped")).toContainText("2 projects are in the list but not on the map");
  });

  test("edge: a county the map does not know is treated the same way", async ({ page }) => {
    await open(page, makeFile([makeProject(1, { county: "Atlantis" }), makeProject(2)]));
    await showMap(page);
    await expect(rows(page)).toHaveCount(2);
    await expect(pins(page)).toHaveCount(1);
    await expect(page.locator("#unmapped")).toContainText("1 project is in the list but not on the map");
  });
});
