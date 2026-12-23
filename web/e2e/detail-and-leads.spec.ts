import { makeFile, makeProject } from "../test/data/make-projects";
import {
  expect,
  isPhone,
  open,
  openDetail,
  openLeads,
  row,
  rowIds,
  SAMPLE,
  save,
  serve,
  test,
} from "./support";

const KEY = "planned-purchases-ny:leads:v1";
const lead = (page: Parameters<typeof open>[0], id: string) =>
  page.locator(`#lead-list > li[data-id="${id}"]`);

test.describe("P5 project detail", () => {
  test("P5 shows the description, stage, cost, date and number, with a link to the state", async ({ page }) => {
    await open(page);
    const detail = await openDetail(page, "900002");
    for (const text of [
      "Placeholder Medical Center (made up)",
      "Renovate the imaging suite to add one MRI unit and one PET/CT scanner.",
      "Conditionally approved",
      "$7,400,000",
      "Oct 14, 2026",
      "900002",
      "New York, New York County",
      "MRI, CT and PET",
    ]) {
      await expect(detail).toContainText(text);
    }
    const link = detail.getByRole("link", { name: "Search the state’s filing site" });
    await expect(link).toHaveAttribute(
      "href",
      "https://healthapps.health.ny.gov/facilities/cons/nysecon/AdvancedSearch",
    );
    await expect(link).toHaveAttribute("target", "_blank");
    await expect(link).toHaveAttribute("rel", "noopener noreferrer");
    await expect(detail).toContainText("Enter project number 900002 there.");
  });

  test("P5 takes focus when it opens and gives it back when it closes", async ({ page }) => {
    await open(page);
    const opener = row(page, "900003").locator(".row-open");
    await opener.focus();
    await page.keyboard.press("Enter");

    if (isPhone(page)) {
      const dialog = page.locator("#detail-dialog");
      await expect(dialog.getByRole("heading")).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(opener).toBeFocused();
      await page.keyboard.press("Enter");
      await dialog.getByRole("button", { name: "Close" }).click();
      await expect(dialog).toBeHidden();
    } else {
      const panel = page.locator("#detail-panel");
      await expect(panel.getByRole("heading")).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(opener).toBeFocused();
      await page.keyboard.press("Enter");
      await page.keyboard.press("Shift+Tab");
      await expect(panel.getByRole("button", { name: "Back to the list" })).toBeFocused();
      await page.keyboard.press("Enter");
    }
    await expect(opener).toBeFocused();
  });
});

test.describe("P6 save a lead", () => {
  test("P6 keeps the lead and its status after a reload, with no typing", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await openLeads(page);
    const item = lead(page, "900001");
    await expect(item).toContainText("Example Valley Hospital (made up)");
    await expect(item.getByRole("button", { name: "To call" })).toHaveAttribute("aria-pressed", "true");

    await item.getByRole("button", { name: "Meeting" }).click();
    await expect(item.getByRole("button", { name: "Meeting" })).toBeFocused();
    await expect(page.locator("#leads-summary")).toHaveText("0 to call, 0 contacted, 1 meeting");
    await item.getByRole("button", { name: "Contacted" }).click();

    await page.reload();
    await expect(lead(page, "900001").getByRole("button", { name: "Contacted" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await expect(page.locator("input, textarea, select, [contenteditable]")).toHaveCount(0);
    expect(await page.evaluate((key) => localStorage.getItem(key), KEY)).toContain('"contacted"');
    await expect(page.getByRole("heading", { name: "Saved on this device only" })).toBeVisible();
  });

  test("P6 saves from the row on a phone and from the detail anywhere", async ({ page }) => {
    await open(page);
    if (isPhone(page)) {
      const button = row(page, "900001").locator(".row-save");
      await button.click();
      await expect(button).toHaveText("Saved");
      await expect(button).toBeFocused();
      await button.click();
      await expect(button).toHaveText("Save");
    }
    const detail = await openDetail(page, "900001");
    await detail.getByRole("button", { name: "Save lead" }).click();
    const saved = detail.getByRole("button", { name: "Saved to my leads" });
    await expect(saved).toBeFocused();
    await saved.click();
    await expect(detail.getByRole("button", { name: "Save lead" })).toBeVisible();
  });

  test("P6 removes a lead and can read its detail", async ({ page }) => {
    await open(page);
    await save(page, "900004");
    await openLeads(page);
    await lead(page, "900004").getByRole("button", { name: /^Details/ }).click();
    const dialog = page.locator("#detail-dialog");
    await expect(dialog).toContainText("treatment vault");
    await dialog.getByRole("button", { name: "Close" }).click();
    await expect(lead(page, "900004").getByRole("button", { name: /^Details/ })).toBeFocused();

    await lead(page, "900004").getByRole("button", { name: /^Remove/ }).click();
    await expect(page.locator("#no-leads")).toBeVisible();
    await page.reload();
    await expect(page.locator("#no-leads")).toBeVisible();
  });

  test("P6 works, and says so, when the browser blocks storage", async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(window, "localStorage", {
        get() {
          throw new DOMException("blocked", "SecurityError");
        },
      });
    });
    await open(page);
    await save(page, "900001");
    await openLeads(page);
    await expect(lead(page, "900001")).toBeVisible();
    await expect(page.locator("#leads-screen .page-warning")).toContainText("blocking storage");
  });

  test("P6 works, and says so, when storage is full", async ({ page }) => {
    await page.addInitScript(() => {
      Storage.prototype.setItem = () => {
        throw new DOMException("full", "QuotaExceededError");
      };
    });
    await open(page);
    await save(page, "900001");
    await openLeads(page);
    await expect(lead(page, "900001")).toBeVisible();
    await expect(page.locator("#leads-screen .page-warning")).toContainText("storage is full");
  });

  test("P6 starts over, and says so, when the stored value is junk", async ({ page }) => {
    await open(page);
    await page.evaluate((key) => localStorage.setItem(key, "{oops"), KEY);
    await page.reload();
    await expect(page.locator("#content")).toBeVisible();
    await openLeads(page);
    await expect(page.locator("#leads-screen .page-warning")).toContainText("could not be read");
    await expect(page.locator("#no-leads")).toBeVisible();
    expect(await page.evaluate((key) => localStorage.getItem(`${key}:damaged`), KEY)).toBe("{oops");
  });
});

test.describe("edge case: a saved project leaves the data", () => {
  test("edge: a closed project stays in saved leads, marked closed", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await save(page, "900003");

    // The next day's file: one project closed, the other simply gone.
    await serve(page, {
      ...SAMPLE,
      projects: SAMPLE.projects.filter((p) => p.id !== "900001" && p.id !== "900003"),
      closed_ids: ["900001"],
    });
    await page.reload();
    await openLeads(page);

    await expect(lead(page, "900001")).toContainText("Closed");
    await expect(lead(page, "900001")).toContainText("Example Valley Hospital (made up)");
    await expect(lead(page, "900001")).toContainText("$1.9M");
    await expect(lead(page, "900003")).toContainText("No longer listed");
    await expect(lead(page, "900003").getByRole("button", { name: /^Details/ })).toHaveCount(0);
  });
});

test.describe("edge case: no cost", () => {
  test("edge: reads Cost not given and sorts last by cost", async ({ page }) => {
    const newest = makeProject(1, { cost_usd: null, received_on: "2026-12-20" });
    await open(page, makeFile([newest, makeProject(2), makeProject(3)]));
    await expect(row(page, newest.id)).toContainText("Cost not given");
    expect((await rowIds(page))[0]).toBe(newest.id);
    await page.getByRole("button", { name: "Show largest first" }).click();
    expect((await rowIds(page)).at(-1)).toBe(newest.id);
    await expect(await openDetail(page, newest.id)).toContainText("Cost not given");
  });
});
