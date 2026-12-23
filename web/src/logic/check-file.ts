// Checks a downloaded projects.json before the page trusts it.
//
// The daily job already checks it against contract/projects.schema.json. This
// is a second, hand-written check so that a damaged or half-uploaded file shows
// a message instead of a broken page. A schema library would be bigger than the
// rest of the page, and compiles code at run time, which a strict content
// security policy forbids. test/check-file.test.ts holds it to the schema's
// shared cases.

import type { ProjectsFile } from "../contract";

export type FileCheck =
  | { ok: true; data: ProjectsFile }
  | { ok: false; reason: "version" | "invalid" };

type Rule = (value: unknown) => boolean;

const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);

/** Exactly these fields, each passing its rule. */
const object =
  (fields: Record<string, Rule>): Rule =>
  (v) =>
    isObject(v) &&
    Object.keys(v).every((key) => Object.hasOwn(fields, key)) &&
    Object.entries(fields).every(
      ([key, rule]) => Object.hasOwn(v, key) && rule(v[key]),
    );

const listOf =
  (rule: Rule): Rule =>
  (v) =>
    Array.isArray(v) && v.every(rule);

const distinct =
  (rule: Rule): Rule =>
  (v) =>
    listOf(rule)(v) && new Set(v as unknown[]).size === (v as unknown[]).length;

const isText: Rule = (v) => typeof v === "string";
const isFilled: Rule = (v) => typeof v === "string" && /\S/.test(v);
const orNull =
  (rule: Rule): Rule =>
  (v) =>
    v === null || rule(v);
const oneOf =
  (...allowed: string[]): Rule =>
  (v) =>
    allowed.includes(v as string);

const isDate: Rule = (v) => {
  if (typeof v !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(v)) return false;
  const time = Date.parse(`${v}T00:00:00Z`);
  // Some engines read "2026-02-30" as March 2, so compare the way back.
  return !Number.isNaN(time) && new Date(time).toISOString().startsWith(v);
};

const isUtcTime: Rule = (v) =>
  typeof v === "string" &&
  /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z$/.test(v) &&
  isDate(v.slice(0, 10)) &&
  !Number.isNaN(Date.parse(v));

const project = object({
  id: isFilled,
  title: isFilled,
  types: (v) => distinct(isText)(v) && (v as unknown[]).length > 0,
  facility: isFilled,
  city: orNull(isFilled),
  county: orNull(isFilled),
  stage: oneOf("review", "approved", "construction"),
  stage_label: oneOf(
    "Under state review",
    "Conditionally approved",
    "Approved, not started",
    "Under construction",
  ),
  cost_usd: orNull((v) => Number.isInteger(v) && (v as number) >= 1),
  received_on: isDate,
  status_on: isDate,
  description: isFilled,
});

const file = object({
  schema_version: (v) => v === 1,
  generated_at: isUtcTime,
  source_updated_at: isUtcTime,
  equipment_types: listOf(object({ id: isFilled, label: isFilled })),
  projects: listOf(project),
  closed_ids: distinct(isText),
});

export function checkProjectsFile(value: unknown): FileCheck {
  if (
    isObject(value) &&
    typeof value.schema_version === "number" &&
    value.schema_version !== 1
  ) {
    return { ok: false, reason: "version" };
  }
  return file(value)
    ? { ok: true, data: value as ProjectsFile }
    : { ok: false, reason: "invalid" };
}
