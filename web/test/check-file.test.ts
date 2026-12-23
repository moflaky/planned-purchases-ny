import Ajv2020 from "ajv/dist/2020";
import addFormats from "ajv-formats";
import { describe, expect, it } from "vitest";

import schema from "../../contract/projects.schema.json";
import cases from "../../fixtures/contract-cases.json";
import sample from "../../fixtures/projects.sample.json";
import { checkProjectsFile } from "../src/logic/check-file";
import { everyCounty } from "./data/make-projects";

function apply(variant: (typeof cases)[number]): unknown {
  const document = structuredClone(sample) as unknown as Record<string, unknown>;
  const keys = variant.path.split("/").slice(1);
  const last = keys.pop()!;
  let target = document;
  for (const key of keys) target = target[key] as Record<string, unknown>;
  if (variant.op === "set") target[last] = variant.value;
  else delete target[last];
  return document;
}

it("accepts the shared sample", () => {
  expect(checkProjectsFile(sample).ok).toBe(true);
});

// The page must refuse whatever the schema refuses. Cross-field "rules" cases
// are the daily job's to catch before anything is published.
it.each(cases.filter((c) => c.rejected_by === "schema"))("refuses: $name", (variant) => {
  expect(checkProjectsFile(apply(variant)).ok).toBe(false);
});

it("tells a newer format apart from a damaged file", () => {
  expect(checkProjectsFile({ ...sample, schema_version: 2 })).toEqual({
    ok: false,
    reason: "version",
  });
  for (const junk of [null, [], "text", {}, { ...sample, projects: "no" }]) {
    expect(checkProjectsFile(junk)).toEqual({ ok: false, reason: "invalid" });
  }
});

describe("the larger made-up data", () => {
  it("matches the schema", () => {
    const ajv = new Ajv2020({ allErrors: true });
    addFormats(ajv);
    const validate = ajv.compile(schema);
    validate(everyCounty());
    expect(validate.errors).toBeNull();
    expect(checkProjectsFile(everyCounty()).ok).toBe(true);
  });
});
