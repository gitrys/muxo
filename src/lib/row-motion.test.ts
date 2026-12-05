import { describe, expect, it } from "vitest";
import { appear, appearSpans, glide, rowShifts } from "./row-motion";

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

describe("appear", () => {
  it("opens a new row as fast as the rows below glide away", () => {
    // The rows below a new row (e.g. an opened "Why") glide down by its height. Its lower edge
    // keeps pace with them only if it opens with the same duration and curve; before, it only
    // faded in (150 ms) while they glided over it (200 ms).
    const open = appear().find((a) => a.keyframes.some((k) => "clipPath" in k));
    expect(open?.keyframes).toEqual([{ clipPath: "inset(0 0 100% 0)" }, { clipPath: "inset(0)" }]);
    expect(open?.options).toEqual(glide(48).options);
  });

  it("opens a row inside a block only while the block's edge passes it (D157)", () => {
    // The second of two rows of 24 px: hidden until the edge has opened the first half.
    const open = appear(0.5, 1).find((a) => a.keyframes.some((k) => "clipPath" in k));
    expect(open?.keyframes).toEqual([
      { clipPath: "inset(0 0 100% 0)", offset: 0 },
      { clipPath: "inset(0 0 100% 0)", offset: 0.5 },
      { clipPath: "inset(0)", offset: 1 },
    ]);
    expect(open?.options).toEqual(glide(48).options);
    // The first: open once the edge has passed it, then stays open.
    expect(appear(0, 0.5).find((a) => a.keyframes.some((k) => "clipPath" in k))?.keyframes).toEqual([
      { clipPath: "inset(0 0 100% 0)", offset: 0 },
      { clipPath: "inset(0)", offset: 0.5 },
      { clipPath: "inset(0)", offset: 1 },
    ]);
  });

  it("fades in to the row's own opacity", () => {
    const fade = appear().find((a) => a.keyframes.some((k) => "opacity" in k));
    expect(fade?.keyframes).toEqual([{ opacity: 0, offset: 0 }]);
  });
});

describe("appearSpans (D157)", () => {
  const row = (key: string, top: number, height: number, added: boolean) => ({ key, top, height, added });

  it("makes new rows that follow each other one block, each its share of it", () => {
    // An opened row: Language 24 px, Default, Original and Enabled 30 px each, then the next row.
    const spans = appearSpans([
      row("row:a", 0, 40, false),
      row("language:a", 40, 24, true),
      row("flag:a:default", 64, 30, true),
      row("flag:a:original", 94, 30, true),
      row("flag:a:enabled", 124, 30, true),
      row("row:b", 154, 40, false),
    ]);
    expect([...spans]).toEqual([
      ["language:a", { from: 0, to: 24 / 114 }],
      ["flag:a:default", { from: 24 / 114, to: 54 / 114 }],
      ["flag:a:original", { from: 54 / 114, to: 84 / 114 }],
      ["flag:a:enabled", { from: 84 / 114, to: 1 }],
    ]);
  });

  it("opens a row alone as before, and blocks apart separately", () => {
    const spans = appearSpans([row("why-1", 40, 60, true), row("track-2", 100, 40, false), row("why-2", 140, 0, true)]);
    expect(spans.get("why-1")).toEqual({ from: 0, to: 1 });
    // A row without height (not laid out yet) opens as a whole.
    expect(spans.get("why-2")).toEqual({ from: 0, to: 1 });
  });
});
