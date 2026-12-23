// A visitor must learn that a lead will not be kept where they save it, not
// only if they happen to open My leads.

import type { Page } from "@playwright/test";

import { everyCounty } from "../test/data/make-projects";
import {
  expect,
  fillableStorage,
  isPhone,
  open,
  openDetail,
  openLeads,
  save,
  setStorageFull,
  test,
} from "./support";

const NOT_KEPT = "Saved to My leads, but not kept after you close this page.";

/** The warning beside the list: in the bottom bar on a phone, above it on a computer. */
const listWarning = (page: Page) =>
  page.locator(`#projects-screen ${isPhone(page) ? ".bottom-bar" : ".toolbar"} .page-warning`);

test("P6 the list warns, and says so aloud, when a save will not be kept", async ({ page }) => {
  await fillableStorage(page);
  await open(page, everyCounty());
  await expect(listWarning(page)).toBeHidden();
  await setStorageFull(page, true);

  // Far down the list on a phone, so the warning cannot just sit at the top.
  await save(page, "800000");
  await expect(listWarning(page)).toContainText("storage is full");
  await expect(listWarning(page)).toBeInViewport();
  await expect(page.locator("#announce")).toHaveText(NOT_KEPT);
});

test("P6 the detail warns, and says so aloud, when a save will not be kept", async ({ page }) => {
  await fillableStorage(page);
  await open(page);
  await setStorageFull(page, true);

  const detail = await openDetail(page, "900001");
  await expect(detail.locator(".notice")).toHaveCount(0);
  await detail.getByRole("button", { name: "Save lead" }).click();
  await expect(detail.locator(".notice")).toContainText("storage is full");
  await expect(detail.locator(".notice")).toBeInViewport();
  // A phone's dialog is modal, so only a live region inside it is heard.
  const live = isPhone(page) ? "#detail-dialog [aria-live]" : "#announce";
  await expect(page.locator(live)).toHaveText(NOT_KEPT);
});

test("P6 blocked storage is flagged before anything is saved, and on every change", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, "localStorage", {
      get() {
        throw new DOMException("blocked", "SecurityError");
      },
    });
  });
  await open(page);
  await expect(listWarning(page)).toContainText("blocking storage");

  await save(page, "900001");
  await expect(page.locator("#announce")).toHaveText(NOT_KEPT);

  await openLeads(page);
  await page.getByRole("button", { name: "Contacted" }).click();
  await expect(page.locator("#announce")).toHaveText(
    "Status set to Contacted, but not kept after you close this page.",
  );
  await page.getByRole("button", { name: /^Remove/ }).click();
  await expect(page.locator("#announce")).toHaveText(
    "Removed from My leads, but not kept after you close this page.",
  );
});

test("P6 damaged storage is flagged on the list, and new saves are still kept", async ({ page }) => {
  await open(page);
  await page.evaluate(() => localStorage.setItem("planned-purchases-ny:leads:v1", "{oops"));
  await page.reload();
  await expect(listWarning(page)).toContainText("could not be read");
  await save(page, "900001");
  await expect(page.locator("#announce")).toHaveText("Saved to My leads.");
});

test("P9 announces the same thing again the second time", async ({ page }) => {
  await open(page);
  await page.evaluate(() => {
    const live = document.getElementById("announce")!;
    const said: string[] = [];
    Object.assign(window, { said });
    new MutationObserver(() => {
      if (live.textContent) said.push(live.textContent);
    }).observe(live, { childList: true });
  });
  const said = () => page.evaluate(() => (window as unknown as { said: string[] }).said);

  await save(page, "900001");
  await expect.poll(said).toEqual(["Saved to My leads."]);
  await save(page, "900003");
  await expect.poll(said).toEqual(["Saved to My leads.", "Saved to My leads."]);
});
