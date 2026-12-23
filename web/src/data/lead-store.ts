// Keeps saved leads in the browser's storage, which can be turned off, full or
// hold junk. Whatever happens, the page keeps working from memory and says what
// went wrong.

import { type Lead, parseLeads, serializeLeads } from "../logic/leads";

/** The "v1" lets a later format live beside this one. */
export const STORAGE_KEY = "planned-purchases-ny:leads:v1";

export type StorageProblem = "blocked" | "full" | "damaged";

export interface LeadStore {
  read(): Lead[];
  change(edit: (leads: Lead[]) => Lead[]): void;
  problem(): StorageProblem | null;
}

export function createLeadStore(getStorage: () => Storage): LeadStore {
  let memory: Lead[] = [];
  let problem: StorageProblem | null = null;
  // Set after a failed write: storage is now behind, so memory is the truth.
  let unsaved = false;

  function read(): Lead[] {
    if (unsaved) return memory;
    let raw: string | null;
    try {
      // Merely touching `localStorage` throws when the browser blocks it.
      raw = getStorage().getItem(STORAGE_KEY);
    } catch {
      problem = "blocked";
      return memory;
    }
    const parsed = parseLeads(raw);
    if (parsed.damaged) {
      problem = "damaged";
      keepCopy(raw!);
    }
    memory = parsed.leads;
    return memory;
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
    // Reading again before each edit keeps a second open tab's saves.
    change(edit) {
      memory = edit(read());
      try {
        getStorage().setItem(STORAGE_KEY, serializeLeads(memory));
        unsaved = false;
        if (problem !== "damaged") problem = null;
      } catch (error) {
        unsaved = true;
        problem =
          error instanceof DOMException && error.name === "QuotaExceededError"
            ? "full"
            : "blocked";
      }
    },
    problem: () => problem,
  };
}
