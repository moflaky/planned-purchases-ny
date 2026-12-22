import Ajv2020 from "ajv/dist/2020";
import addFormats from "ajv-formats";
import { describe, expect, it } from "vitest";

import schema from "../../contract/projects.schema.json";
import cases from "../../fixtures/contract-cases.json";
import sample from "../../fixtures/projects.sample.json";
import type {
  EquipmentType,
  Project,
  ProjectsFile,
  Stage,
  StageLabel,
} from "../src/contract";

const ajv = new Ajv2020({ allErrors: true });
addFormats(ajv);
const validate = ajv.compile(schema);

/** Applies one broken-variant case to a copy of the sample. */
function broken(variant: (typeof cases)[number]): unknown {
  const document: unknown = structuredClone(sample);
  const keys = variant.path.split("/").slice(1);
  const last = keys.pop()!;
  let target = document as Record<string, unknown>;
  for (const key of keys) {
    target = target[key] as Record<string, unknown>;
  }
  if (variant.op === "set") {
    target[last] = variant.value;
  } else if (variant.op === "remove" && last in target) {
    delete target[last];
  } else {
    throw new Error(`unsupported case: ${variant.name}`);
  }
  return document;
}

describe("the schema", () => {
  it("accepts the sample", () => {
    validate(sample);
    expect(validate.errors).toBeNull();
  });

  // "rules" cases break a cross-field rule. Only the Rust `validate` function
  // can see those, and it runs before anything is published.
  it.each(cases)("$rejected_by: $name", (variant) => {
    expect(["schema", "rules"]).toContain(variant.rejected_by);
    expect(validate(broken(variant))).toBe(variant.rejected_by === "rules");
  });
});

// The compiler makes each object below list exactly the fields or values of its
// TypeScript type, no more and no fewer. The assertions then compare those
// lists with the schema.
type NullableKeys<T> = {
  [K in keyof T]: null extends T[K] ? K : never;
}[keyof T];

const fileKeys: Record<keyof ProjectsFile, true> = {
  schema_version: true,
  generated_at: true,
  source_updated_at: true,
  equipment_types: true,
  projects: true,
  closed_ids: true,
};
const equipmentTypeKeys: Record<keyof EquipmentType, true> = {
  id: true,
  label: true,
};
const projectKeys: Record<keyof Project, true> = {
  id: true,
  title: true,
  types: true,
  facility: true,
  city: true,
  county: true,
  stage: true,
  stage_label: true,
  cost_usd: true,
  received_on: true,
  status_on: true,
  description: true,
};
const nullableProjectKeys: Record<NullableKeys<Project>, true> = {
  city: true,
  county: true,
  cost_usd: true,
};
const stages: Record<Stage, true> = {
  review: true,
  approved: true,
  construction: true,
};
const stageLabels: Record<StageLabel, true> = {
  "Under state review": true,
  "Conditionally approved": true,
  "Approved, not started": true,
  "Under construction": true,
};

const sorted = (values: object) => Object.keys(values).sort();

describe("the TypeScript types", () => {
  const { equipmentType, project } = schema.$defs;

  it("name the same fields as the schema", () => {
    expect(sorted(fileKeys)).toEqual(sorted(schema.properties));
    expect(sorted(equipmentTypeKeys)).toEqual(sorted(equipmentType.properties));
    expect(sorted(projectKeys)).toEqual(sorted(project.properties));
  });

  it("allow null where the schema does", () => {
    const nullable = Object.entries(project.properties)
      .filter(([, rule]) => "type" in rule && [rule.type].flat().includes("null"))
      .map(([name]) => name);
    expect(sorted(nullableProjectKeys)).toEqual(nullable.sort());
  });

  it("list the same stages and labels", () => {
    expect(sorted(stages)).toEqual([...project.properties.stage.enum].sort());
    expect(sorted(stageLabels)).toEqual(
      [...project.properties.stage_label.enum].sort(),
    );
  });
});
