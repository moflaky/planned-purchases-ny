// Everything the file says about one project. The same view fills the panel
// beside the map on a computer and the full-screen dialog on a phone.

import type { EquipmentType, Project } from "../contract";
import { formatCostFull, formatDate, formatPlace, wholeSentence } from "../logic/format";
import { button, el } from "./dom";

/**
 * The state's public search. Its project pages only open from a search inside
 * the same visit, so no address leads straight to one project.
 */
export const STATE_SEARCH_URL =
  "https://healthapps.health.ny.gov/facilities/cons/nysecon/AdvancedSearch";

export interface DetailOptions {
  types: readonly EquipmentType[];
  saved: boolean;
  /** Why the browser may not keep the lead, or "". */
  warning: string;
  onToggleSave(): void;
  close: { label: string; run(): void };
}

export function detailView(project: Project, options: DetailOptions): Node[] {
  const labels = new Map(options.types.map((t) => [t.id, t.label]));
  const fact = (term: string, value: string) =>
    value ? [el("dt", {}, term), el("dd", {}, value)] : [];

  const save = button(options.saved ? "Saved to my leads" : "Save lead", options.onToggleSave, {
    class: "save",
    "aria-pressed": String(options.saved),
    "data-key": "save",
  });

  return [
    button(options.close.label, options.close.run, {
      class: "text-button close",
      "data-key": "close",
    }),
    el(
      "div",
      { class: "detail-head" },
      el("h2", { tabindex: "-1", "data-key": "heading" }, project.facility),
      el("strong", { class: "detail-cost" }, formatCostFull(project.cost_usd)),
    ),
    // A cut-off title would only repeat the start of the description below.
    ...(wholeSentence(project.title, project.description)
      ? []
      : [el("p", { class: "detail-title" }, project.title)]),
    el(
      "div",
      { class: "detail-actions" },
      save,
      el(
        "a",
        {
          class: "secondary",
          href: STATE_SEARCH_URL,
          target: "_blank",
          rel: "noopener noreferrer",
          "data-key": "site",
        },
        "Search the state’s filing site",
      ),
    ),
    ...(options.warning ? [el("p", { class: "notice" }, options.warning)] : []),
    el("p", { class: "fine" }, `Enter project number ${project.id} there. It opens in a new tab.`),
    el("p", { class: "detail-description" }, project.description),
    el(
      "dl",
      { class: "facts" },
      ...fact("Stage", project.stage_label),
      ...fact("Filed", formatDate(project.received_on)),
      ...fact("Project number", project.id),
      ...fact("Place", formatPlace(project.city, project.county)),
      ...fact("Equipment", project.types.map((id) => labels.get(id) ?? id).join(", ")),
    ),
    el("p", { class: "fine" }, "Cost is the whole project, not just the equipment."),
  ];
}
