// Runs the page's own check on a projects.json before it is published.
//
// `npm run check:data -- dist/projects.json`

import { readFileSync } from "node:fs";

import { checkProjectsFile } from "../src/logic/check-file.ts";

const path = process.argv[2];
const result = checkProjectsFile(JSON.parse(readFileSync(path, "utf8")));
if (!result.ok) {
  console.error(`${path}: the page would refuse this file (${result.reason})`);
  process.exit(1);
}
console.log(`${path}: the page accepts it, ${result.data.projects.length} projects`);
