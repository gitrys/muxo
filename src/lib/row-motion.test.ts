import { describe, expect, it } from "vitest";
import { rowShifts } from "./row-motion";

const tops = (entries: [string, number][]) => new Map(entries);

describe("rowShifts", () => {
  it("moves rows that changed place, from where they were", () => {
    // Track 2 moved up over track 1.
    const before = tops([["track-1", 100], ["track-2", 148]]);
    const after = tops([["track-2", 100], ["track-1", 148]]);
    expect(rowShifts(before, after)).toEqual({ moved: [["track-2", 48], ["track-1", -48]], added: [] });
  });

  it("leaves rows that stayed, also with sub-pixel rounding", () => {
    const before = tops([["track-1", 100], ["track-2", 148.4]]);
    const after = tops([["track-1", 100], ["track-2", 148]]);
    expect(rowShifts(before, after)).toEqual({ moved: [], added: [] });
  });

  it("finds a track again by its key when it changes group (a new element)", () => {
    // Track 1 is removed: it goes below the "Removed" header, track 2 comes up.
    const before = tops([["track-1", 100], ["track-2", 148], ["removed-group", 196]]);
    const after = tops([["track-2", 100], ["removed-group", 148], ["track-1", 180]]);
    expect(rowShifts(before, after)).toEqual({
      moved: [["track-2", 48], ["removed-group", 48], ["track-1", -80]],
      added: [],
    });
  });

  it("fades in rows that are new: an opened “Changes” row, the shown removed group", () => {
    const before = tops([["track-1", 100], ["track-2", 148]]);
    const after = tops([["track-1", 100], ["why-1", 148], ["track-2", 220]]);
    expect(rowShifts(before, after)).toEqual({ moved: [["track-2", -72]], added: ["why-1"] });
  });

  it("has nothing to do for rows that are gone", () => {
    const before = tops([["track-1", 100], ["why-1", 148], ["track-2", 220]]);
    const after = tops([["track-1", 100], ["track-2", 148]]);
    expect(rowShifts(before, after)).toEqual({ moved: [["track-2", 72]], added: [] });
  });
});
