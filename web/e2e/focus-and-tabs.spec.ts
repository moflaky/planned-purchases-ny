// Where focus goes when controls disappear, and what one tab does when another
// changes the saved leads.

import type { Page } from "@playwright/test";

import {
  expect,
  fillableStorage,
  isPhone,
  open,
  openDetail,
  openLeads,
  row,
  save,
  setStorageFull,
  test,
} from "./support";

const lead = (page: Page, id: string) => page.locator(`#lead-list > li[data-id="${id}"]`);
const remove = (page: Page, id: string) => lead(page, id).getByRole("button", { name: /^Remove/ });
const details = (page: Page, id: string) => lead(page, id).getByRole("button", { name: /^Details/ });
const heading = (page: Page) => page.getByRole("heading", { name: "My leads", level: 1 });

/** Another tab of the same browser, so the two share storage. */
async function secondTab(page: Page) {
  const other = await page.context().newPage();
  await open(other);
  return other;
}

/** Saves or unsaves with the control a visitor at this width would use. */
async function toggle(page: Page, id: string) {
  if (isPhone(page)) return row(page, id).locator(".row-save").click();
  const detail = await openDetail(page, id);
  await detail.locator(".save").click();
}

test.describe("two tabs", () => {
  test("an open detail follows the other tab and keeps focus", async ({ page }) => {
    await open(page);
    const detail = await openDetail(page, "900001");
    await detail.getByRole("button", { name: "Save lead" }).focus();

    await save(await secondTab(page), "900001");

    const button = detail.getByRole("button", { name: "Saved to my leads" });
    await expect(button).toBeVisible();
    await expect(button).toBeFocused();
  });

  test("My leads keeps focus, or gives it to a neighbour, as the other tab edits", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await openLeads(page);
    await remove(page, "900001").focus();

    const other = await secondTab(page);
    await save(other, "900003");
    await expect(page.locator("#lead-list > li")).toHaveCount(2);
    await expect(remove(page, "900001")).toBeFocused();

    await openLeads(other);
    await remove(other, "900001").click();
    await expect(page.locator("#lead-list > li")).toHaveCount(1);
    await expect(remove(page, "900003")).toBeFocused();

    await remove(other, "900003").click();
    await expect(page.locator("#lead-list > li")).toHaveCount(0);
    await expect(heading(page)).toBeFocused();
  });

  test("a tab whose write failed does not undo what the other saved", async ({ page }) => {
    await fillableStorage(page);
    await open(page);
    await setStorageFull(page, true);
    await save(page, "900001");

    const other = await secondTab(page);
    await save(other, "900003");

    await setStorageFull(page, false);
    await save(page, "900004");
    const stored = await other.evaluate(
      () => localStorage.getItem("planned-purchases-ny:leads:v1")!,
    );
    const ids = (JSON.parse(stored) as { leads: { id: string }[] }).leads.map((l) => l.id);
    expect(ids.sort()).toEqual(["900001", "900003", "900004"]);
  });
});

test.describe("focus after a lead goes", () => {
  test("Remove moves it to the My leads heading", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await save(page, "900003");
    await openLeads(page);
    await remove(page, "900001").click();
    await expect(heading(page)).toBeFocused();
  });

  test("unsaving in a lead's detail moves it to the next lead, then the heading", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await save(page, "900003");
    await openLeads(page);
    const dialog = page.locator("#detail-dialog");

    for (const [id, next] of [
      ["900001", details(page, "900003")],
      ["900003", heading(page)],
    ] as const) {
      await details(page, id).click();
      await dialog.getByRole("button", { name: "Saved to my leads" }).click();
      await dialog.getByRole("button", { name: "Close" }).click();
      await expect(next).toBeFocused();
    }
  });

  test("browser Back with a detail open leaves focus on the new screen", async ({ page }) => {
    await open(page);
    await save(page, "900001");
    await openLeads(page);
    let target = page.locator("#leads-link-top");
    if (isPhone(page)) {
      // Back from a project's dialog returns to My leads.
      await page.getByRole("link", { name: "Back to planned purchases" }).click();
      await openDetail(page, "900001");
      target = heading(page);
    } else {
      // Back from a lead's dialog returns to the list.
      await details(page, "900001").click();
    }
    await expect(page.locator("#detail-dialog")).toBeVisible();
    await page.goBack();
    await expect(page.locator("#detail-dialog")).toBeHidden();
    // The dialog's close event arrives after the screen has changed.
    await page.waitForTimeout(100);
    await expect(target).toBeFocused();
  });
});

test("P6 saving again in the same visit brings back the status", async ({ page }) => {
  await open(page);
  await save(page, "900001");
  await openLeads(page);
  const contacted = lead(page, "900001").getByRole("button", { name: "Contacted" });
  await contacted.click();

  // Unsaved and saved again from the list or the detail...
  await page.getByRole("link", { name: "Back to planned purchases" }).click();
  await toggle(page, "900001");
  await toggle(page, "900001");
  await openLeads(page);
  await expect(contacted).toHaveAttribute("aria-pressed", "true");

  // ...and after Remove.
  await remove(page, "900001").click();
  await page.getByRole("link", { name: "Back to planned purchases" }).click();
  await toggle(page, "900001");
  await openLeads(page);
  await expect(contacted).toHaveAttribute("aria-pressed", "true");
});
