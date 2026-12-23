// Shared set-up for the browser tests. Importing `test` from here also checks,
// after every test, that the page raised no error, broke no security policy and
// asked no other host for anything.

import { test as base, expect, type Page } from "@playwright/test";

import sample from "../../fixtures/projects.sample.json" with { type: "json" };
import type { ProjectsFile } from "../src/contract";

export { expect };

export const SAMPLE = sample as ProjectsFile;

export const test = base.extend<{ guard: void }>({
  guard: [
    async ({ page, baseURL }, use) => {
      const problems: string[] = [];
      page.on("pageerror", (error) => problems.push(`error: ${error.message}`));
      page.on("request", (request) => {
        if (!request.url().startsWith(`${baseURL}/`)) {
          problems.push(`request to another host: ${request.url()}`);
        }
      });
      await page.exposeFunction("reportViolation", (what: string) =>
        problems.push(`security policy: ${what}`),
      );
      await page.addInitScript(() => {
        document.addEventListener("securitypolicyviolation", (event) => {
          const report = (window as unknown as { reportViolation(t: string): void })
            .reportViolation;
          report(`${event.violatedDirective} ${event.blockedURI}`);
        });
      });
      // The sample's dates are fixed, so the clock is too: otherwise every test
      // would start to see the old-data warning a few days after they were set.
      await page.clock.setFixedTime(SAMPLE.generated_at);
      await use();
      expect(problems).toEqual([]);
    },
    { auto: true },
  ],
});

/** Lets a test fill the page's storage later, with `setStorageFull`. */
export async function fillableStorage(page: Page) {
  await page.addInitScript(() => {
    const write = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      if ((window as { storageFull?: boolean }).storageFull) {
        throw new DOMException("full", "QuotaExceededError");
      }
      write.call(this, key, value);
    };
  });
}

export const setStorageFull = (page: Page, full: boolean) =>
  page.evaluate((value) => Object.assign(window, { storageFull: value }), full);

/** Makes /projects.json answer with this data from now on. */
export async function serve(page: Page, data: unknown) {
  await page.unroute("**/projects.json");
  await page.route("**/projects.json", (route) => route.fulfill({ json: data }));
}

export async function open(page: Page, data: unknown = SAMPLE) {
  await serve(page, data);
  await page.goto("/");
  await expect(page.locator("#content")).toBeVisible();
}

export const isPhone = (page: Page) => page.viewportSize()!.width < 1000;

export const rows = (page: Page) => page.locator("#project-list > li");

export const rowIds = (page: Page) =>
  rows(page).evaluateAll((items) => items.map((item) => item.getAttribute("data-id")));

export const row = (page: Page, id: string) =>
  page.locator(`#project-list > li[data-id="${id}"]`);

export const typeButton = (page: Page, name: string) =>
  page.getByRole("group", { name: "Equipment type" }).getByRole("button", { name, exact: true });

export const stageButton = (page: Page, name: string) =>
  page.getByRole("group", { name: "Stage" }).getByRole("button", { name, exact: true });

/** The map starts closed on a phone and is always there on a computer. */
export async function showMap(page: Page) {
  if (isPhone(page)) await page.getByRole("button", { name: "Show county map" }).click();
  await expect(page.locator("#map")).toBeVisible();
}

export const pins = (page: Page) => page.locator("#map .pin");

export const pin = (page: Page, area: string) => page.locator(`#map .pin[data-area="${area}"]`);

/** Opens a project and returns wherever its detail appeared. */
export async function openDetail(page: Page, id: string) {
  await row(page, id).locator(".row-open").click();
  const detail = page.locator(isPhone(page) ? "#detail-dialog" : "#detail-panel");
  await expect(detail.getByRole("heading")).toBeFocused();
  return detail;
}

export async function openLeads(page: Page) {
  await page.getByRole("link", { name: /my leads/i }).click();
  await expect(page.getByRole("heading", { name: "My leads", level: 1 })).toBeVisible();
}

/** Saves a project by the control a visitor at this width would use. */
export async function save(page: Page, id: string) {
  if (isPhone(page)) {
    await row(page, id).locator(".row-save").click();
  } else {
    const detail = await openDetail(page, id);
    await detail.getByRole("button", { name: "Save lead" }).click();
  }
}

export const sidewaysScroll = (page: Page) =>
  page.evaluate(() => {
    const boxes = [document.documentElement, ...document.querySelectorAll("dialog[open]")];
    return Math.max(...boxes.map((box) => box.scrollWidth - box.clientWidth));
  });
