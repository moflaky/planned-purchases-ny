import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { everyCounty } from "../test/data/make-projects";
import {
  expect,
  isPhone,
  open,
  openDetail,
  openLeads,
  pin,
  row,
  rows,
  SAMPLE,
  save,
  showMap,
  sidewaysScroll,
  stageButton,
  test,
  typeButton,
} from "./support";

/** Buttons, and links drawn as buttons, that are shorter than 44 px. */
const shortButtons = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("button, a.primary, a.secondary, .back-link, .leads-link-top")]
      .map((node) => ({ node, box: node.getBoundingClientRect() }))
      // Zero-size ones are hidden; the 1 px one is the keyboard-only "back".
      .filter(({ box }) => box.width > 1 && box.height < 43.9)
      .map(({ node, box }) => `${node.textContent?.trim()} is ${box.height}px`),
  );

/** Each main screen, reached the way a visitor would. */
const SCREENS: Record<string, (page: Page) => Promise<unknown>> = {
  list: (page) => open(page),
  map: async (page) => {
    await open(page, everyCounty());
    await showMap(page);
  },
  detail: async (page) => {
    await open(page);
    await openDetail(page, "900002");
  },
  "saved leads": async (page) => {
    await open(page);
    await save(page, "900001");
    await save(page, "900003");
    await openLeads(page);
  },
  "no matches": async (page) => {
    await open(page);
    await typeButton(page, "MRI").click();
    await stageButton(page, "Approved, not started").click();
    await expect(page.locator("#empty")).toBeVisible();
  },
  "failed load": async (page) => {
    await page.route("**/projects.json", (route) => route.fulfill({ status: 500, body: "" }));
    await page.goto("/");
    await expect(page.getByRole("alert")).toBeVisible();
  },
};

for (const [name, visit] of Object.entries(SCREENS)) {
  test(`P9 ${name}: no accessibility violations`, async ({ page }) => {
    await visit(page);
    const scan = await new AxeBuilder({ page }).analyze();
    expect(scan.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`)).toEqual([]);
  });

  test(`P9 ${name}: no sideways scrolling and no short buttons`, async ({ page }) => {
    await visit(page);
    expect(await sidewaysScroll(page)).toBe(0);
    expect(await shortButtons(page)).toEqual([]);
  });
}

test("P9 long names do not widen the page", async ({ page }) => {
  const long = "Supercalifragilisticexpialidocious".repeat(3);
  await open(page, {
    ...SAMPLE,
    projects: SAMPLE.projects.map((p) => ({ ...p, facility: long, title: long, description: long })),
  });
  expect(await sidewaysScroll(page)).toBe(0);
  await openDetail(page, "900001");
  expect(await sidewaysScroll(page)).toBe(0);
});

/** Presses Tab until the control has focus, as a keyboard user would. */
async function tabTo(page: Page, target: ReturnType<Page["locator"]>) {
  for (let i = 0; i < 80; i++) {
    await page.keyboard.press("Tab");
    if (await target.evaluate((node) => node === document.activeElement)) return;
  }
  throw new Error("Tab never reached the control");
}

test("P9 everything works by keyboard, with visible focus", async ({ page }) => {
  await open(page);
  await page.keyboard.press("Tab");
  await expect(page.locator(".skip-link")).toBeFocused();
  await expect(page.locator(".skip-link")).toBeInViewport();

  const mri = typeButton(page, "MRI");
  await tabTo(page, mri);
  await expect(mri).toHaveCSS("outline-style", "solid");
  await page.keyboard.press("Enter");
  await expect(rows(page)).toHaveCount(2);
  await expect(mri).toBeFocused();

  const stage = stageButton(page, "Under construction");
  await tabTo(page, stage);
  await page.keyboard.press("Space");
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press("Space");

  const sort = page.getByRole("button", { name: "Show largest first" });
  await tabTo(page, sort);
  await page.keyboard.press("Enter");

  if (isPhone(page)) {
    await tabTo(page, page.locator("#map-toggle"));
    await page.keyboard.press("Enter");
  }
  // On a phone the map comes before the list; on a computer, after it.
  const albany = pin(page, "New York City");
  const first = row(page, "900002").locator(".row-open");
  for (const target of isPhone(page) ? [albany, first] : [first, albany]) {
    await tabTo(page, target);
    await expect(target).toHaveCSS("outline-style", "solid");
    await page.keyboard.press("Enter");
    if (target === first) await page.keyboard.press("Escape");
  }
});

test("P9 announces filter changes to screen readers", async ({ page }) => {
  await open(page);
  const live = page.locator("#announce");
  await expect(live).toHaveAttribute("aria-live", "polite");
  await typeButton(page, "MRI").click();
  await expect(live).toHaveText("2 projects, newest first: MRI.");
  await stageButton(page, "Under construction").click();
  await expect(live).toHaveText("1 project, newest first: MRI, Under construction.");
  await page.getByRole("button", { name: "Show largest first" }).click();
  await expect(live).toHaveText("1 project, largest first: MRI, Under construction.");
});

test("P9 moves nothing, so reduced motion needs no special case", async ({ page }) => {
  await open(page);
  await showMap(page);
  const moving = await page.evaluate(() =>
    [...document.querySelectorAll("*")].filter((node) => {
      const style = getComputedStyle(node);
      return style.animationName !== "none" || parseFloat(style.transitionDuration) > 0;
    }).length,
  );
  expect(moving).toBe(0);
});
