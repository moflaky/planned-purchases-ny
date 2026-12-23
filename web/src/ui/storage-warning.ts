// What to say when the browser will not keep leads as asked. It is shown
// wherever a lead can be saved or changed.

import type { StorageProblem } from "../data/lead-store";
import { setText } from "./dom";

const WARNINGS: Record<StorageProblem, string> = {
  blocked:
    "This browser is blocking storage, so your leads will be lost when you close the page.",
  full: "This device’s storage is full. Your latest changes will be lost when you close the page.",
  damaged: "Some saved leads could not be read and were left out.",
};

export const storageWarning = (problem: StorageProblem | null): string =>
  problem ? WARNINGS[problem] : "";

export function showWarning(node: HTMLElement, problem: StorageProblem | null): void {
  setText(node, storageWarning(problem));
  node.hidden = !problem;
}
