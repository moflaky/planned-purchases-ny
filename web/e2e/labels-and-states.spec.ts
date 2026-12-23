import {
  expect,
  open,
  openDetail,
  openLeads,
  rows,
  SAMPLE,
  save,
  showMap,
  stageButton,
  test,
  typeButton,
  pin,
} from "./support";

const COST_NOTE = "Cost is the whole project, not just the equipment.";

test.describe("P7 honest labels", () => {
  test("P7 puts the cost note, refresh date and independence with the results", async ({ page }) => {
    await open(page);
    const note = page.locator(".honest");
    await expect(note).toBeInViewport();
    await expect(note).toContainText(COST_NOTE);
    await expect(note).toContainText("Last refreshed Dec 22, 2026");
    await expect(note).toContainText("independent and not affiliated with New York State");
    await expect(page.locator("body")).not.toContainText(/ready to buy/i);
  });

  test("P7 keeps them on the saved leads screen and the cost note in the detail", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await expect(await openDetail(page, "900001")).toContainText(COST_NOTE);
    await page.goto("/#leads");
    const foot = page.locator(".leads-foot");
    await expect(foot).toContainText(COST_NOTE);
    await expect(foot).toContainText("Last refreshed Dec 22, 2026");
    await expect(foot).toContainText("not affiliated with New York State");
  });

  test("P7 dates the refresh and the state data apart", async ({ page }) => {
    await open(page, {
      ...SAMPLE,
      generated_at: "2026-12-24T11:00:00Z",
      source_updated_at: "2026-12-19T23:30:00Z",
    });
    await expect(page.locator(".honest")).toContainText(
      "Last refreshed Dec 24, 2026, with state data from Dec 19, 2026.",
    );
  });
});

test("shows more of a cut-off title in the list, and not twice in the detail", async ({ page }) => {
  const [first, ...rest] = SAMPLE.projects;
  const description = `Perform renovations to expand the lab, move the lounge, ${"and add a room ".repeat(12)}`.trim();
  const title = "Expand the lab, move…";
  await open(page, { ...SAMPLE, projects: [{ ...first!, title, description }, ...rest] });
  const shown = page.locator(`[data-id="${first!.id}"] .row-title`);
  await expect(shown).toContainText("Expand the lab, move the lounge, and add a room");
  const lines = await shown.evaluate(
    (node) => node.clientHeight / parseFloat(getComputedStyle(node).lineHeight),
  );
  expect(Math.round(lines)).toBe(3);
  const detail = await openDetail(page, first!.id);
  await expect(detail).toContainText(description);
  await expect(detail).not.toContainText(title);
});

test.describe("old data", () => {
  test("says so with the results and on the leads screen", async ({ page }) => {
    await open(page);
    const warning = page.locator(".stale-warning:visible");
    await expect(warning).toHaveCount(0);
    await page.clock.setFixedTime("2026-12-30T11:00:00Z");
    await page.reload();
    await expect(warning).toHaveText(
      "This list has not been refreshed for 8 days and may be out of date.",
    );
    await expect(warning).toBeInViewport();
    await openLeads(page);
    await expect(warning).toContainText("not been refreshed for 8 days");
  });
});

test.describe("P8 empty states", () => {
  test("P8 says which filter to clear and clears it", async ({ page }) => {
    await open(page);
    await typeButton(page, "MRI").click();
    await stageButton(page, "Approved, not started").click();
    await expect(rows(page)).toHaveCount(0);
    const empty = page.locator("#empty");
    await expect(empty).toContainText("No projects match MRI, Approved, not started.");
    await expect(empty.getByRole("button", { name: "Clear the equipment filter to see 2 projects" })).toBeVisible();
    await empty.getByRole("button", { name: "Clear the stage filter to see 2 projects" }).click();
    await expect(rows(page)).toHaveCount(2);
    await expect(page.locator("#results")).toBeFocused();
  });

  test("P8 names the county filter too", async ({ page }) => {
    await open(page);
    await showMap(page);
    await pin(page, "Erie").click();
    await typeButton(page, "Beds").click();
    await page.getByRole("button", { name: "Clear the county filter to see 2 projects" }).click();
    await expect(rows(page)).toHaveCount(2);
  });

  test("P8 offers to clear everything when no single filter is enough", async ({ page }) => {
    await open(page);
    await showMap(page);
    await pin(page, "Albany").click();
    // Albany's one project is a CT scanner under review, and no beds project is
    // under construction anywhere, so no single filter is to blame.
    await typeButton(page, "Beds").click();
    await stageButton(page, "Under construction").click();
    await expect(page.locator("#empty")).toContainText("No single filter is the cause.");
    await page.locator("#empty").getByRole("button", { name: "Clear all filters" }).click();
    await expect(rows(page)).toHaveCount(8);
  });

  test("P8 explains a file with no projects", async ({ page }) => {
    await open(page, { ...SAMPLE, projects: [] });
    await expect(page.locator("#empty")).toContainText("no open projects");
  });
});

test.describe("P8 failed load", () => {
  const failures = {
    "the server fails": [{ status: 500, body: "" }, "Could not load the projects"],
    "the file is missing": [{ status: 404, body: "" }, "Could not load the projects"],
    "the file is cut off": [{ body: '{"schema_version": 1, "proj' }, "damaged"],
    "the file has the wrong shape": [{ json: { ...SAMPLE, projects: [{ id: "1" }] } }, "damaged"],
    "the format is unknown": [{ json: { ...SAMPLE, schema_version: 2 } }, "newer than this page"],
  } as const;

  for (const [name, [response, message]] of Object.entries(failures)) {
    test(`P8 says so and retries when ${name}`, async ({ page }) => {
      let broken = true;
      await page.route("**/projects.json", (route) =>
        route.fulfill(broken ? { ...response } : { json: SAMPLE }),
      );
      await page.goto("/");
      await expect(page.getByRole("alert")).toContainText(message);
      await expect(page.locator("#content")).toBeHidden();

      broken = false;
      await page.getByRole("button", { name: "Try again" }).click();
      await expect(rows(page)).toHaveCount(8);
    });
  }

  test("P8 says so when there is no connection", async ({ page }) => {
    await page.route("**/projects.json", (route) => route.abort("internetdisconnected"));
    await page.goto("/");
    await expect(page.getByRole("alert")).toContainText("Check your connection");
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByRole("button", { name: "Try again" })).toBeFocused();
  });

  test("P8 still shows saved leads when the data will not load", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await page.unroute("**/projects.json");
    await page.route("**/projects.json", (route) => route.fulfill({ status: 500, body: "" }));
    await page.reload();
    await openLeads(page);
    await expect(page.locator("#lead-list > li")).toContainText("Under state review when last seen");
  });
});
