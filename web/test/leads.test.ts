import { describe, expect, it } from "vitest";

import { createLeadStore, STORAGE_KEY } from "../src/data/lead-store";
import {
  addLead,
  listingOf,
  parseLeads,
  refreshDetails,
  removeLead,
  serializeLeads,
  setStatus,
  summarize,
} from "../src/logic/leads";
import { makeProject } from "./data/make-projects";

const project = makeProject(1);
const saved = addLead([], project);

/** A stand-in for `localStorage` that can be made to fail. */
function fakeStorage(start: Record<string, string> = {}) {
  const values = new Map(Object.entries(start));
  const storage = {
    full: false,
    values,
    getItem: (key: string) => values.get(key) ?? null,
    setItem(key: string, value: string) {
      if (this.full) throw new DOMException("full", "QuotaExceededError");
      values.set(key, value);
    },
  };
  return storage;
}

const storeOn = (storage: ReturnType<typeof fakeStorage>) =>
  createLeadStore(() => storage as unknown as Storage);

describe("leads", () => {
  it("starts as To call, keeps a copy of the project and is not added twice", () => {
    expect(saved).toEqual([
      expect.objectContaining({ id: project.id, status: "to-call" }),
    ]);
    expect(saved[0]!.details.facility).toBe(project.facility);
    expect(addLead(saved, project)).toEqual(saved);
  });

  it("can be added back with the status it had", () => {
    expect(addLead([], project, "meeting")[0]!.status).toBe("meeting");
  });

  it("changes status and counts them", () => {
    expect(summarize(setStatus(saved, project.id, "meeting"))).toBe(
      "0 to call, 0 contacted, 1 meeting",
    );
    expect(removeLead(saved, project.id)).toEqual([]);
  });

  it("refreshes the copy while listed and keeps it afterwards", () => {
    const renamed = { ...project, title: "A newer title" };
    const refreshed = refreshDetails(saved, [renamed]);
    expect(refreshed[0]!.details.title).toBe("A newer title");
    expect(refreshDetails(refreshed, [])).toEqual(refreshed);
  });

  it("tells open, closed and no longer listed apart", () => {
    const open = new Set(["1"]);
    const closed = new Set(["2"]);
    expect(listingOf("1", open, closed)).toBe("open");
    expect(listingOf("2", open, closed)).toBe("closed");
    expect(listingOf("3", open, closed)).toBe("unlisted");
  });

  it("reads back what it wrote", () => {
    expect(parseLeads(serializeLeads(saved))).toEqual({ leads: saved, damaged: false });
  });

  it.each(["not json", "[]", "null", '{"leads":5}'])("survives %s", (raw) => {
    expect(parseLeads(raw)).toEqual({ leads: [], damaged: true });
  });

  it("keeps the good entries of a damaged list", () => {
    const raw = JSON.stringify({ leads: [{ id: "x" }, ...saved, ...saved] });
    expect(parseLeads(raw)).toEqual({ leads: saved, damaged: true });
  });
});

describe("the lead store", () => {
  it("writes under the versioned key", () => {
    const storage = fakeStorage();
    storeOn(storage).change((leads) => addLead(leads, project));
    expect(STORAGE_KEY).toMatch(/:v1$/);
    expect(parseLeads(storage.getItem(STORAGE_KEY)).leads).toEqual(saved);
  });

  it("works from memory when storage is blocked", () => {
    const store = createLeadStore(() => {
      throw new DOMException("no", "SecurityError");
    });
    store.change((leads) => addLead(leads, project));
    expect(store.read()).toEqual(saved);
    expect(store.problem()).toBe("blocked");
  });

  it("keeps changes and says so when storage is full, then recovers", () => {
    const storage = fakeStorage();
    const store = storeOn(storage);
    storage.full = true;
    store.change((leads) => addLead(leads, project));
    expect(store.read()).toEqual(saved);
    expect(store.problem()).toBe("full");

    storage.full = false;
    store.change((leads) => setStatus(leads, project.id, "contacted"));
    expect(store.problem()).toBeNull();
    expect(parseLeads(storage.getItem(STORAGE_KEY)).leads[0]!.status).toBe("contacted");
  });

  it("sets a damaged value aside before writing over it", () => {
    const storage = fakeStorage({ [STORAGE_KEY]: "{oops" });
    const store = storeOn(storage);
    store.change((leads) => addLead(leads, project));
    expect(store.problem()).toBe("damaged");
    expect(storage.getItem(`${STORAGE_KEY}:damaged`)).toBe("{oops");
    expect(store.read()).toEqual(saved);
  });

  it("does not overwrite another tab's saves after its own write failed", () => {
    const storage = fakeStorage();
    const first = storeOn(storage);
    const second = storeOn(storage);
    storage.full = true;
    first.change((leads) => addLead(leads, project));
    expect(first.kept()).toBe(false);

    storage.full = false;
    second.change((leads) => addLead(leads, makeProject(2)));
    first.change((leads) => addLead(leads, makeProject(3)));
    expect(first.kept()).toBe(true);
    expect(parseLeads(storage.getItem(STORAGE_KEY)).leads.map((lead) => lead.id)).toEqual([
      "800002",
      "800001",
      "800003",
    ]);
  });

  it("does not lose what another tab saved", () => {
    const storage = fakeStorage();
    const first = storeOn(storage);
    const second = storeOn(storage);
    first.change((leads) => addLead(leads, project));
    second.change((leads) => addLead(leads, makeProject(2)));
    expect(first.read()).toHaveLength(2);
  });
});
