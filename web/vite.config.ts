import { readFileSync } from "node:fs";
import type { Plugin } from "vite";
import { defineConfig } from "vitest/config";

/**
 * Serves the made-up sample at /projects.json while developing. It lives
 * outside public/, so no build can carry invented projects to the live site.
 */
function sampleData(): Plugin {
  return {
    name: "sample-data",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/projects.json", (_request, response) => {
        response.setHeader("Content-Type", "application/json");
        response.end(
          readFileSync(new URL("../fixtures/projects.sample.json", import.meta.url)),
        );
      });
    },
  };
}

/** The headers in public/_headers, which has one block, for every address. */
function siteHeaders(): Record<string, string> {
  const text = readFileSync(new URL("public/_headers", import.meta.url), "utf8");
  const lines = text.matchAll(/^ +([\w-]+): (.+?)\r?$/gm);
  return Object.fromEntries([...lines].map(([, name, value]) => [name, value]));
}

export default defineConfig({
  // Relative addresses, so the built page works from any folder.
  base: "./",
  plugins: [sampleData()],
  build: {
    // No data: URLs, which a strict content security policy would refuse.
    assetsInlineLimit: 0,
    modulePreload: { polyfill: false },
  },
  // The browser tests run against `vite preview`, so they run under the headers
  // the live site sends. The dev server does not send them.
  preview: { headers: siteHeaders() },
  test: {
    include: ["test/**/*.test.ts"],
  },
});
