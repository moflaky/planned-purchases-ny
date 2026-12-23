// Fetches projects.json from beside the page.

import type { ProjectsFile } from "../contract";
import { checkProjectsFile } from "../logic/check-file";

export type LoadFailure = "network" | "invalid" | "version";

export type LoadResult =
  | { ok: true; data: ProjectsFile }
  | { ok: false; reason: LoadFailure };

export async function loadProjects(): Promise<LoadResult> {
  let text: string;
  try {
    // "no-cache" still uses the browser's copy, but asks the server first
    // whether today's build replaced it.
    const response = await fetch("projects.json", { cache: "no-cache" });
    if (!response.ok) return { ok: false, reason: "network" };
    text = await response.text();
  } catch {
    return { ok: false, reason: "network" };
  }
  try {
    return checkProjectsFile(JSON.parse(text));
  } catch {
    return { ok: false, reason: "invalid" };
  }
}
