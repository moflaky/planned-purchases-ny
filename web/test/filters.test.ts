import { describe, expect, it } from "vitest";

import { areaFinder, NEW_YORK_CITY } from "../src/logic/areas";
import {
  countByArea,
  filterProjects,
  filtersToClear,
  NO_FILTERS,
  sortProjects,
} from "../src/logic/filters";
import { COUNTIES } from "../src/map/ny-counties";
import { makeProject } from "./data/make-projects";

const areaOf = areaFinder(COUNTIES.map((c) => c.name));
const ids = (list: { id: string }[]) => list.map((p) => p.id);

const projects = [
  makeProject(1, { id: "a", types: ["mri", "ct-pet"], county: "Kings", stage: "review" }),
  makeProject(2, { id: "b", types: ["mri"], county: "Queens", stage: "approved" }),
  makeProject(3, { id: "c", types: ["beds"], county: "Erie", stage: "review" }),
  makeProject(4, { id: "d", types: ["beds"], county: null, stage: "review" }),
  makeProject(5, { id: "e", types: ["beds"], county: "Atlantis", stage: "construction" }),
];

describe("filters", () => {
  it("finds a two-type project under both types", () => {
    for (const type of ["mri", "ct-pet"]) {
      expect(ids(filterProjects(projects, { ...NO_FILTERS, type }, areaOf))).toContain("a");
    }
  });

  it("treats the five city counties as one area", () => {
    const found = filterProjects(projects, { ...NO_FILTERS, area: NEW_YORK_CITY }, areaOf);
    expect(ids(found)).toEqual(["a", "b"]);
  });

  it("counts areas under the other filters, not under the area", () => {
    const counts = countByArea(
      projects,
      { type: null, stage: "review", area: "Erie" },
      areaOf,
    );
    expect(Object.fromEntries(counts.byArea)).toEqual({ [NEW_YORK_CITY]: 1, Erie: 1 });
    expect(counts.unplaced).toBe(1);
  });

  it("counts missing and unknown counties as unplaced", () => {
    expect(countByArea(projects, NO_FILTERS, areaOf).unplaced).toBe(2);
  });

  it("says which single filters would each show something", () => {
    const stuck = { type: "mri", stage: "review" as const, area: "Erie" };
    expect(filterProjects(projects, stuck, areaOf)).toEqual([]);
    // Without the type: the Erie beds project. Without the county: the city's
    // MRI project. Without the stage there is still no MRI in Erie.
    expect(filtersToClear(projects, stuck, areaOf)).toEqual([
      { filter: "type", count: 1 },
      { filter: "area", count: 1 },
    ]);
  });

  it("offers no single filter when only clearing several would help", () => {
    const stuck = { type: "mri", stage: "construction" as const, area: "Erie" };
    expect(filtersToClear(projects, stuck, areaOf)).toEqual([]);
  });
});

describe("sorting", () => {
  const list = [
    makeProject(1, { id: "100", received_on: "2026-05-01", cost_usd: null }),
    makeProject(2, { id: "101", received_on: "2026-05-01", cost_usd: 900 }),
    makeProject(3, { id: "102", received_on: "2026-06-01", cost_usd: 500 }),
    makeProject(4, { id: "103", received_on: "2026-04-01", cost_usd: 900 }),
    makeProject(5, { id: "104", received_on: "2026-07-01", cost_usd: null }),
  ];

  it("puts the newest filing first and breaks ties by project number", () => {
    expect(ids(sortProjects(list, "newest"))).toEqual(["104", "102", "101", "100", "103"]);
  });

  it("puts the largest cost first and no cost last", () => {
    expect(ids(sortProjects(list, "cost"))).toEqual(["101", "103", "102", "104", "100"]);
  });

  it("gives the same order however the file was written", () => {
    for (const order of ["newest", "cost"] as const) {
      expect(ids(sortProjects([...list].reverse(), order))).toEqual(
        ids(sortProjects(list, order)),
      );
    }
  });
});
