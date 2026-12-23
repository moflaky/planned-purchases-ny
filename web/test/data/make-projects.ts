// Made-up projects for tests that need more than the small shared sample: every
// county, ties, missing costs and places the map does not know. Nothing here
// comes from a real filing.

import type { EquipmentType, Project, ProjectsFile, Stage } from "../../src/contract";
import { COUNTIES } from "../../src/map/ny-counties";

export const TYPES: EquipmentType[] = [
  { id: "ct-pet", label: "CT and PET" },
  { id: "mri", label: "MRI" },
  { id: "procedure-rooms", label: "Procedure rooms" },
  { id: "cancer-treatment", label: "Cancer treatment" },
  { id: "beds", label: "Beds" },
];

const STAGES: [Stage, Project["stage_label"]][] = [
  ["review", "Under state review"],
  ["review", "Conditionally approved"],
  ["approved", "Approved, not started"],
  ["construction", "Under construction"],
];

export function makeProject(n: number, fields: Partial<Project> = {}): Project {
  const type = TYPES[n % TYPES.length]!;
  const [stage, stage_label] = STAGES[n % STAGES.length]!;
  const day = String((n % 27) + 1).padStart(2, "0");
  const month = String((n % 11) + 1).padStart(2, "0");
  return {
    id: String(800000 + n),
    title: `Made-up ${type.label} project ${n}`,
    types: [type.id],
    facility: `Pretend Facility ${n} (made up)`,
    city: `Testburg ${n}`,
    county: COUNTIES[n % COUNTIES.length]!.name,
    stage,
    stage_label,
    cost_usd: n % 9 === 0 ? null : ((n * 7919) % 5000) * 10_000 + 50_000,
    received_on: `2026-${month}-${day}`,
    status_on: "2026-12-01",
    description: `Invented description number ${n} for testing the page.`,
    ...fields,
  };
}

export function makeFile(
  projects: Project[],
  fields: Partial<ProjectsFile> = {},
): ProjectsFile {
  return {
    schema_version: 1,
    generated_at: "2026-12-22T11:00:00Z",
    source_updated_at: "2026-12-21T06:30:00Z",
    equipment_types: TYPES,
    projects,
    closed_ids: [],
    ...fields,
  };
}

/** One project in each of the 62 counties, so the map is as crowded as it gets. */
export const everyCounty = (): ProjectsFile =>
  makeFile(COUNTIES.map((_, n) => makeProject(n)));
