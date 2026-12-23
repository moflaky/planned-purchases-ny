// What ships: the files in dist/, which the daily job uploads with its own
// projects.json beside them.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, SAMPLE, test } from "./support";

const DIST = join(import.meta.dirname, "..", "dist");
const files = () =>
  readdirSync(DIST, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));

test.describe("the production build", () => {
  // The files are the same at both widths.
  test.skip(({ viewport }) => viewport!.width < 1000, "checked once");

  test("contains no made-up data", () => {
    const made = [
      ...SAMPLE.projects.flatMap((p) => [p.facility, p.title, p.description]),
      ...SAMPLE.closed_ids,
    ];
    for (const file of files()) {
      expect(file).not.toMatch(/projects.*\.json$/);
      const text = readFileSync(file, "utf8");
      for (const value of made) expect(text, `${file} holds "${value}"`).not.toContain(value);
    }
  });

  test("has no inline script or style, so a strict security policy works", async ({ request }) => {
    const response = await request.get("/");
    expect(response.headers()["content-security-policy"]).toContain("default-src 'self'");
    const html = await response.text();
    expect(html).not.toMatch(/\sstyle\s*=/i);
    expect(html).not.toMatch(/<style/i);
    expect(html).not.toMatch(/\son[a-z]+\s*=/i);
    for (const tag of html.match(/<script\b[^>]*>/gi) ?? []) expect(tag).toContain("src=");
  });

  test("ships the security headers, and is tested under them", async ({ request }) => {
    const shipped = readFileSync(join(DIST, "_headers"), "utf8");
    const sent = (await request.get("/")).headers();
    for (const name of [
      "Content-Security-Policy",
      "X-Frame-Options",
      "X-Content-Type-Options",
      "Referrer-Policy",
      "Permissions-Policy",
    ]) {
      expect(shipped).toContain(`  ${name}: ${sent[name.toLowerCase()]}\n`);
    }
  });

  test("ships the font and its licence", () => {
    const names = files().join("\n");
    expect(names).toMatch(/overpass-latin-wght-normal.*\.woff2/);
    expect(names).toMatch(/overpass-OFL\.txt/);
  });
});
