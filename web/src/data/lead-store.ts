// Keeps saved leads in the browser's storage, which can be turned off, full or
// hold junk. Whatever happens, the page keeps working from memory and says what
// went wrong.

import { type Lead, parseLeads, serializeLeads } from "../logic/leads";

/** The "v1" lets a later format live beside this one. */
export const STORAGE_KEY = "planned-purchases-ny:leads:v1";

export type StorageProblem = "blocked" | "full" | "damaged";

type Edit = (leads: Lead[]) => Lead[];

export interface LeadStore {
  read(): Lead[];
  change(edit: Edit): void;
  /** False while a change exists only in this page's memory. */
  kept(): boolean;
  problem(): StorageProblem | null;
}

export function createLeadStore(getStorage: () => Storage): LeadStore {
  /** The list as storage last gave it. */
  let stored: Lead[] = [];
  // Edits storage has not taken. They are applied again to whatever it holds
  // now, so writing them later does not undo what another tab saved meanwhile.
  let pending: Edit[] = [];
  let problem: StorageProblem | null = null;

  const current = () => pending.reduce((leads, edit) => edit(leads), stored);

  function read(): Lead[] {
    let raw: string | null;
    try {
      // Merely touching `localStorage` throws when the browser blocks it.
      raw = getStorage().getItem(STORAGE_KEY);
    } catch {
      problem = "blocked";
      return current();
    }
    const parsed = parseLeads(raw);
    if (parsed.damaged) {
      problem = "damaged";
      keepCopy(raw!);
    }
    stored = parsed.leads;
    return current();
  }

  /** The next save overwrites the damaged value, so set it aside first. */
  function keepCopy(raw: string) {
    try {
      getStorage().setItem(`${STORAGE_KEY}:damaged`, raw);
    } catch {
      // No room or no access: there is nothing more to do.
    }
  }

  return {
    read,
    change(edit) {
      pending.push(edit);
      const next = read();
      try {
        getStorage().setItem(STORAGE_KEY, serializeLeads(next));
        stored = next;
        pending = [];
        if (problem !== "damaged") problem = null;
      } catch (error) {
        problem =
          error instanceof DOMException && error.name === "QuotaExceededError"
            ? "full"
            : "blocked";
      }
    },
    kept: () => pending.length === 0,
    problem: () => problem,
  };
}
