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
import { button, byId, el, setText } from "./dom";

export interface LeadsView {
  leads: readonly Lead[];
  /** Null while the data has not loaded, so nothing can be said either way. */
  listingOf: ((id: string) => Listing) | null;
}

export interface LeadHandlers {
  onStatus(id: string, status: LeadStatus): void;
  onRemove(id: string): void;
  onOpen(id: string): void;
}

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
          "data-key": status,
        }),
      );
    }

    const actions = el("div", { class: "lead-actions" });
    if (view.listingOf?.(lead.id) === "open") {
      actions.append(
        button("Details", () => handlers.onOpen(lead.id), {
          class: "text-button",
          "data-key": "details",
          "aria-label": `Details: ${d.facility}, project ${lead.id}`,
        }),
      );
    }
    actions.append(
      button("Remove", () => handlers.onRemove(lead.id), {
        class: "text-button",
        "data-key": "remove",
        "aria-label": `Remove: ${d.facility}, project ${lead.id}`,
      }),
    );
    item.append(steps, actions);
    return item;
  }

  const position = (id: string) => [...rows.keys()].indexOf(id);
  const control = (id: string, key: string) =>
    rows.get(id)?.querySelector<HTMLElement>(`[data-key="${key}"]`);

  /**
   * Focuses a control of one lead. If that lead has gone, the one now standing
   * where it was (`index`) takes its place, and with none left, the heading.
   */
  function focusLead(id: string, index: number, key: string) {
    const ids = [...rows.keys()];
    const at = rows.has(id) ? id : ids[Math.min(index, ids.length - 1)];
    const target = at === undefined ? null : (control(at, key) ?? control(at, "remove"));
    (target ?? byId("leads-title")).focus();
  }

  return {
    position,
    focusLead,

    render(view: LeadsView) {
      setText(byId("leads-summary"), view.leads.length ? summarize(view.leads) : countText(0, "lead"));
      byId("no-leads").hidden = view.leads.length > 0;

      // Rows are rebuilt, so note which control had focus and give it back.
      const focused = document.activeElement;
      const id = focused?.closest<HTMLElement>("#lead-list > li")?.dataset.id;
      const key = focused?.getAttribute("data-key");
      const index = id === undefined ? -1 : position(id);

      rows.clear();
      for (const lead of view.leads) rows.set(lead.id, row(lead, view));
      list.replaceChildren(...rows.values());

      if (id !== undefined && key) focusLead(id, index, key);
    },
  };
}
