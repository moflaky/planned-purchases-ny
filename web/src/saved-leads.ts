// What the visitor can do with saved leads, and what they are told afterwards.

import type { Project } from "./contract";
import type { LeadStore } from "./data/lead-store";
import {
  addLead,
  type LeadStatus,
  refreshDetails,
  removeLead,
  setStatus,
  STATUS_LABELS,
} from "./logic/leads";

export function createSavedLeads(
  store: LeadStore,
  announce: (text: string) => void,
  changed: () => void,
) {
  // One tap removes a lead. Saving it again in the same visit brings back the
  // status it had, so a slip does not cost "Contacted" or "Meeting".
  const removedStatus = new Map<string, LeadStatus>();
  const find = (id: string) => store.read().find((lead) => lead.id === id);

  function finish(done: string) {
    announce(store.kept() ? `${done}.` : `${done}, but not kept after you close this page.`);
    changed();
  }

  function remove(id: string) {
    const lead = find(id);
    if (lead) removedStatus.set(id, lead.status);
    store.change((leads) => removeLead(leads, id));
    finish("Removed from My leads");
  }

  return {
    list: () => store.read(),
    has: (id: string) => find(id) !== undefined,
    problem: () => store.problem(),
    remove,

    toggle(project: Project) {
      if (find(project.id)) return remove(project.id);
      const status = removedStatus.get(project.id);
      store.change((leads) => addLead(leads, project, status));
      finish("Saved to My leads");
    },

    setStatus(id: string, status: LeadStatus) {
      store.change((leads) => setStatus(leads, id, status));
      finish(`Status set to ${STATUS_LABELS[status]}`);
    },

    /** Updates the saved copies from a newly loaded file, saying nothing. */
    refresh(projects: readonly Project[]) {
      const before = store.read();
      if (JSON.stringify(refreshDetails(before, projects)) !== JSON.stringify(before)) {
        store.change((leads) => refreshDetails(leads, projects));
      }
    },
  };
}
