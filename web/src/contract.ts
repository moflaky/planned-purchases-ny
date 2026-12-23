// The shape of projects.json. It mirrors contract/projects.schema.json and
// crates/core/src/contract.rs; web/test/contract.test.ts fails if the field
// names, the nullable fields or the stage values drift from the schema.

export type Stage = "review" | "approved" | "construction";

export type StageLabel =
  | "Under state review"
  | "Conditionally approved"
  | "Approved, not started"
  | "Under construction";

export interface EquipmentType {
  id: string;
  label: string;
}

export interface Project {
  id: string;
  title: string;
  /** At least one id from `equipment_types`. */
  types: string[];
  facility: string;
  city: string | null;
  county: string | null;
  stage: Stage;
  stage_label: StageLabel;
  /** Whole dollars above zero, or null when the state gives no cost. */
  cost_usd: number | null;
  /** YYYY-MM-DD */
  received_on: string;
  /** YYYY-MM-DD */
  status_on: string;
  description: string;
}

export interface ProjectsFile {
  schema_version: 1;
  /** RFC 3339, UTC */
  generated_at: string;
  /** RFC 3339, UTC */
  source_updated_at: string;
  equipment_types: EquipmentType[];
  projects: Project[];
  closed_ids: string[];
}
