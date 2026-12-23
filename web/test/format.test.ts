import { describe, expect, it } from "vitest";

import {
  countText,
  formatCostFull,
  formatCostShort,
  formatDate,
  formatDayInNewYork,
  formatPlace,
  staleWarning,
  wholeSentence,
} from "../src/logic/format";

describe("cost", () => {
  it.each([
    [null, "Cost not given"],
    [0, "Cost not given"],
    [500, "$500"],
    [46_895, "$47K"],
    [999_499, "$999K"],
    [999_500, "$1.0M"],
    [5_899_581, "$5.9M"],
    [99_949_999, "$99.9M"],
    [99_950_000, "$100M"],
    [177_588_343, "$178M"],
    [999_500_000, "$1.0B"],
  ])("shortens %s to %s", (cost, text) => {
    expect(formatCostShort(cost)).toBe(text);
  });

  it("gives every dollar in full", () => {
    expect(formatCostFull(5_899_581)).toBe("$5,899,581");
    expect(formatCostFull(null)).toBe("Cost not given");
  });
});

describe("dates", () => {
  it("shows the day written in the file", () => {
    expect(formatDate("2026-01-01")).toBe("Jan 1, 2026");
    expect(formatDate("2026-12-31")).toBe("Dec 31, 2026");
  });

  it("gives the day in New York, in winter and summer time", () => {
    expect(formatDayInNewYork("2026-12-23T03:30:00Z")).toBe("Dec 22, 2026");
    expect(formatDayInNewYork("2026-12-23T05:00:00Z")).toBe("Dec 23, 2026");
    expect(formatDayInNewYork("2026-07-02T03:59:00Z")).toBe("Jul 1, 2026");
    expect(formatDayInNewYork("2026-07-02T04:00:00Z")).toBe("Jul 2, 2026");
  });
});

describe("a title that is a cut-off sentence", () => {
  const description = "Perform renovations to expand the lab, move the lounge, and add a room";

  it("continues from the point where the title starts", () => {
    expect(wholeSentence("Expand the lab, move…", description)).toBe(
      "Expand the lab, move the lounge, and add a room",
    );
  });

  it("leaves other titles alone", () => {
    expect(wholeSentence("New lab", description)).toBeNull();
    expect(wholeSentence("Something else…", description)).toBeNull();
  });
});

it("writes whichever half of a place there is", () => {
  expect(formatPlace("Rochester", "Monroe")).toBe("Rochester, Monroe County");
  expect(formatPlace("Testville", null)).toBe("Testville");
  expect(formatPlace(null, "Erie")).toBe("Erie County");
  expect(formatPlace(null, null)).toBe("");
});

it("counts in the singular and plural", () => {
  expect(countText(1)).toBe("1 project");
  expect(countText(0)).toBe("0 projects");
});

describe("old data", () => {
  it("is warned about once the file is more than three days old", () => {
    const built = "2026-03-01T15:17:00Z";
    const after = (days: number) => staleWarning(built, Date.parse(built) + days * 86_400_000);
    expect(after(-1)).toBe("");
    expect(after(3.9)).toBe("");
    expect(after(4)).toBe("This list has not been refreshed for 4 days and may be out of date.");
  });
});
