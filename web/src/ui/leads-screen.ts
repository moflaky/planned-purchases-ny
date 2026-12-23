// "My leads": each saved project with its status, including ones that have left
// the data file.

import { countText, formatCostShort, formatDate, formatPlace } from "../logic/format";
import {
  type Lead,
  LEAD_STATUSES,
  type LeadStatus,
  type Listing,
  STATUS_LABELS,
  summarize,
} from "../logic/leads";
import type { StorageProblem } from "../data/lead-store";
import { button, byId, el, setText } from "./dom";

export interface LeadsView {
  leads: readonly Lead[];
  /** Null while the data has not loaded, so nothing can be said either way. */
  listingOf: ((id: string) => Listing) | null;
  problem: StorageProblem | null;
}

export interface LeadHandlers {
  onStatus(id: string, status: LeadStatus): void;
  onRemove(id: string): void;
  onOpen(id: string): void;
}

const PROBLEMS: Record<StorageProblem, string> = {
  blocked:
    "This browser is blocking storage, so your leads will be lost when you close the page.",
  full: "This device’s storage is full. Your latest changes will be lost when you close the page.",
  damaged:
    "Some saved leads could not be read and were left out. The rest are shown.",
};

export function createLeadsScreen(handlers: LeadHandlers) {
  const list = byId("lead-list");
  const rows = new Map<string, HTMLLIElement>();

  function stateText(lead: Lead, view: LeadsView): { text: string; gone: boolean } {
    const listing = view.listingOf?.(lead.id);
    if (listing === "closed") return { text: "Closed", gone: true };
    if (listing === "unlisted") return { text: "No longer listed", gone: true };
    if (listing === "open") return { text: lead.details.stage_label, gone: false };
    return { text: `${lead.details.stage_label} when last seen`, gone: false };
  }

  function row(lead: Lead, view: LeadsView): HTMLLIElement {
    const d = lead.details;
    const state = stateText(lead, view);
    const item = el(
      "li",
      { class: "lead", "data-id": lead.id },
      el("h2", {}, d.facility),
      el(
        "p",
        { class: "lead-sub" },
        [d.title, formatPlace(d.city, d.county)].filter(Boolean).join(", "),
      ),
      el(
        "p",
        { class: "lead-sub" },
        `${formatCostShort(d.cost_usd)}, filed ${formatDate(d.received_on)}, project ${lead.id}`,
      ),
      el("p", { class: state.gone ? "lead-state gone" : "lead-state" }, state.text),
    );

    const steps = el("div", {
      class: "segments",
      role: "group",
      "aria-label": `Status of ${d.facility}, project ${lead.id}`,
    });
    for (const status of LEAD_STATUSES) {
      steps.append(
        button(STATUS_LABELS[status], () => handlers.onStatus(lead.id, status), {
          "aria-pressed": String(lead.status === status),
          "data-status": status,
        }),
      );
    }

    const actions = el("div", { class: "lead-actions" });
    if (view.listingOf?.(lead.id) === "open") {
      actions.append(
        button("Details", () => handlers.onOpen(lead.id), {
          class: "text-button",
          "data-action": "details",
          "aria-label": `Details: ${d.facility}, project ${lead.id}`,
        }),
      );
    }
    actions.append(
      button("Remove", () => handlers.onRemove(lead.id), {
        class: "text-button",
        "aria-label": `Remove: ${d.facility}, project ${lead.id}`,
      }),
    );
    item.append(steps, actions);
    return item;
  }

  return {
    render(view: LeadsView) {
      setText(byId("leads-summary"), view.leads.length ? summarize(view.leads) : countText(0, "lead"));
      const notice = byId("storage-notice");
      setText(notice, view.problem ? PROBLEMS[view.problem] : "");
      notice.hidden = !view.problem;
      byId("no-leads").hidden = view.leads.length > 0;

      // Rows are rebuilt, so note which control had focus and give it back.
      const focused = document.activeElement;
      const focusedRow = focused?.closest<HTMLElement>("#lead-list > li")?.dataset.id;
      const focusedControl = focused?.getAttribute("data-status") ?? focused?.getAttribute("data-action");

      rows.clear();
      for (const lead of view.leads) rows.set(lead.id, row(lead, view));
      list.replaceChildren(...rows.values());

      if (focusedRow && focusedControl) {
        rows
          .get(focusedRow)
          ?.querySelector<HTMLElement>(`[data-status="${focusedControl}"], [data-action="${focusedControl}"]`)
          ?.focus();
      }
    },

    /** A lead's Details button, for giving focus back after the dialog. */
    detailsButton(id: string): HTMLElement | null {
      return rows.get(id)?.querySelector<HTMLElement>('[data-action="details"]') ?? null;
    },
  };
}
