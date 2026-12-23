// Saved leads: what is kept, how it changes, and how it is written down.

import type { Project, StageLabel } from "../contract";

export const LEAD_STATUSES = ["to-call", "contacted", "meeting"] as const;
export type LeadStatus = (typeof LEAD_STATUSES)[number];

export const STATUS_LABELS: Record<LeadStatus, string> = {
  "to-call": "To call",
  contacted: "Contacted",
  meeting: "Meeting",
};

/**
 * A copy of the project, so a lead can still be shown after the filing leaves
 * the data file.
 */
export interface SavedDetails {
  title: string;
  facility: string;
  city: string | null;
  county: string | null;
  cost_usd: number | null;
  received_on: string;
  stage_label: StageLabel | string;
}

export interface Lead {
  id: string;
  status: LeadStatus;
  details: SavedDetails;
}

export function detailsOf(project: Project): SavedDetails {
  const { title, facility, city, county, cost_usd, received_on, stage_label } =
    project;
  return { title, facility, city, county, cost_usd, received_on, stage_label };
}

export function addLead(
  leads: readonly Lead[],
  project: Project,
  status: LeadStatus = "to-call",
): Lead[] {
  if (leads.some((lead) => lead.id === project.id)) return [...leads];
  return [...leads, { id: project.id, status, details: detailsOf(project) }];
}

export function removeLead(leads: readonly Lead[], id: string): Lead[] {
  return leads.filter((lead) => lead.id !== id);
}

export function setStatus(
  leads: readonly Lead[],
  id: string,
  status: LeadStatus,
): Lead[] {
  return leads.map((lead) => (lead.id === id ? { ...lead, status } : lead));
}

/** Brings the copies up to date for filings that are still listed. */
export function refreshDetails(
  leads: readonly Lead[],
  projects: readonly Project[],
): Lead[] {
  const byId = new Map(projects.map((p) => [p.id, p]));
  return leads.map((lead) => {
    const project = byId.get(lead.id);
    return project ? { ...lead, details: detailsOf(project) } : lead;
  });
}

export type Listing = "open" | "closed" | "unlisted";

export function listingOf(
  id: string,
  openIds: ReadonlySet<string>,
  closedIds: ReadonlySet<string>,
): Listing {
  if (openIds.has(id)) return "open";
  return closedIds.has(id) ? "closed" : "unlisted";
}

export function summarize(leads: readonly Lead[]): string {
  const count = (status: LeadStatus) =>
    leads.filter((lead) => lead.status === status).length;
  const meetings = count("meeting");
  return `${count("to-call")} to call, ${count("contacted")} contacted, ${meetings} meeting${meetings === 1 ? "" : "s"}`;
}

export function serializeLeads(leads: readonly Lead[]): string {
  return JSON.stringify({ leads });
}

const isText = (v: unknown): v is string => typeof v === "string";
const isTextOrNull = (v: unknown) => v === null || isText(v);
const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);

function isLead(value: unknown): value is Lead {
  if (!isObject(value) || !isObject(value.details)) return false;
  const d = value.details;
  return (
    isText(value.id) &&
    LEAD_STATUSES.includes(value.status as LeadStatus) &&
    isText(d.title) &&
    isText(d.facility) &&
    isTextOrNull(d.city) &&
    isTextOrNull(d.county) &&
    (d.cost_usd === null || typeof d.cost_usd === "number") &&
    isText(d.received_on) &&
    isText(d.stage_label)
  );
}

/**
 * Reads what was stored. Anything another program, an old bug or a half-written
 * save left behind is dropped, and `damaged` says so.
 */
export function parseLeads(raw: string | null): {
  leads: Lead[];
  damaged: boolean;
} {
  if (raw === null) return { leads: [], damaged: false };
  let stored: unknown;
  try {
    stored = JSON.parse(raw);
  } catch {
    return { leads: [], damaged: true };
  }
  if (!isObject(stored) || !Array.isArray(stored.leads)) {
    return { leads: [], damaged: true };
  }
  const leads: Lead[] = [];
  const seen = new Set<string>();
  for (const item of stored.leads) {
    if (isLead(item) && !seen.has(item.id)) {
      seen.add(item.id);
      leads.push(item);
    }
  }
  return { leads, damaged: leads.length !== stored.leads.length };
}
