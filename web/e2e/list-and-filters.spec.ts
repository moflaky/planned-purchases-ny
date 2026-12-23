import { makeFile, makeProject, TYPES } from "../test/data/make-projects";
import {
  expect,
  open,
  row,
  rowIds,
  rows,
  SAMPLE,
  stageButton,
  test,
  typeButton,
} from "./support";

const NEWEST = ["900008", "900001", "900002", "900005", "900003", "900006", "900004", "900007"];
const LARGEST = ["900002", "900004", "900008", "900003", "900007", "900006", "900001", "900005"];

test.describe("P1 list of open projects", () => {
  test("P1 shows newest first, and each row its title, facility, city, cost and date", async ({ page }) => {
    await open(page);
    expect(await rowIds(page)).toEqual(NEWEST);
    for (const project of SAMPLE.projects) {
      const item = row(page, project.id);
      await expect(item).toContainText(project.title);
      await expect(item).toContainText(project.facility);
      await expect(item).toContainText(project.city ?? project.facility);
      await expect(item).toContainText(project.stage_label);
    }
    await expect(row(page, "900001")).toContainText("Sampleton");
    await expect(row(page, "900001")).toContainText("$1.9M");
    await expect(row(page, "900001")).toContainText("Filed Nov 30, 2026");
  });

  test("P1 switches to largest cost first and back", async ({ page }) => {
    await open(page);
    await page.getByRole("button", { name: "Show largest first" }).click();
    expect(await rowIds(page)).toEqual(LARGEST);
    await page.getByRole("button", { name: "Show newest first" }).click();
    expect(await rowIds(page)).toEqual(NEWEST);
  });

  test("P1 keeps tied projects in one order however the file lists them", async ({ page }) => {
    const tied = [1, 2, 3, 4].map((n) =>
      makeProject(n, { received_on: "2026-05-05", cost_usd: 1_000_000 }),
    );
    for (const projects of [tied, [...tied].reverse()]) {
      await open(page, makeFile(projects));
      const expected = ["800004", "800003", "800002", "800001"];
      expect(await rowIds(page)).toEqual(expected);
      await page.getByRole("button", { name: "Show largest first" }).click();
      expect(await rowIds(page)).toEqual(expected);
    }
  });

  for (const timezoneId of ["Pacific/Auckland", "Pacific/Honolulu"]) {
    test.describe(timezoneId, () => {
      test.use({ timezoneId });
      test(`P1 shows the filed day unchanged in ${timezoneId}`, async ({ page }) => {
        await open(page);
        await expect(row(page, "900001")).toContainText("Filed Nov 30, 2026");
      });
    });
  }

  test("P1 shows data as text, never as markup", async ({ page }) => {
    const title = '<img src="x" onerror="alert(1)"> scanner';
    await open(page, makeFile([makeProject(1, { title, description: "<b>bold</b>" })]));
    await expect(row(page, "800001")).toContainText(title);
    await expect(page.locator("#project-list img")).toHaveCount(0);
  });
});

test.describe("P2 filter by equipment type", () => {
  test("P2 offers the types in the file and shows a two-type project under both", async ({ page }) => {
    await open(page);
    const buttons = page.getByRole("group", { name: "Equipment type" }).getByRole("button");
    await expect(buttons).toHaveText(["All", ...TYPES.map((t) => t.label)]);

    await typeButton(page, "MRI").click();
    await expect(typeButton(page, "MRI")).toHaveAttribute("aria-pressed", "true");
    expect(await rowIds(page)).toEqual(["900002", "900007"]);

    await typeButton(page, "CT and PET").click();
    expect(await rowIds(page)).toEqual(["900001", "900002"]);

    await typeButton(page, "All").click();
    await expect(rows(page)).toHaveCount(8);
  });

  test("P2 shows a type the page has never heard of", async ({ page }) => {
    await open(
      page,
      makeFile([makeProject(1), makeProject(2, { types: ["dialysis"] })], {
        equipment_types: [...TYPES, { id: "dialysis", label: "Dialysis" }],
      }),
    );
    await typeButton(page, "Dialysis").click();
    expect(await rowIds(page)).toEqual(["800002"]);
  });
});

test.describe("P3 filter by stage", () => {
  test("P3 filters by each stage, and pressing it again clears it", async ({ page }) => {
    await open(page);
    const stages = {
      // "Conditionally approved" (900002) is still under state review.
      "Under state review": ["900008", "900001", "900002", "900005"],
      "Approved, not started": ["900003", "900006"],
      "Under construction": ["900004", "900007"],
    };
    for (const [name, ids] of Object.entries(stages)) {
      await stageButton(page, name).click();
      expect(await rowIds(page)).toEqual(ids);
    }
    await stageButton(page, "Under construction").click();
    await expect(rows(page)).toHaveCount(8);
    await expect(stageButton(page, "Under construction")).toHaveAttribute("aria-pressed", "false");
  });

  test("P3 combines with the type filter and clears all at once", async ({ page }) => {
    await open(page);
    await typeButton(page, "Beds").click();
    await stageButton(page, "Approved, not started").click();
    expect(await rowIds(page)).toEqual(["900006"]);
    await page.getByRole("button", { name: "Clear all filters" }).click();
    await expect(rows(page)).toHaveCount(8);
  });
});
