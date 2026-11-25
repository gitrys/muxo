import { describe, expect, it } from "vitest";
import { filterCues, removedSegments } from "./removed-segments";

describe("removed segments", () => {
  it("marks the removed words and keeps the rest plain", () => {
    expect(removedSegments("[door creaks] Hello there.", "Hello there.")).toEqual([
      { text: "[door creaks] ", removed: true },
      { text: "Hello there.", removed: false },
    ]);
  });

  it("marks a speaker label in a line of its own", () => {
    expect(removedSegments("JOHN: Where were you?", "Where were you?")).toEqual([
      { text: "JOHN: ", removed: true },
      { text: "Where were you?", removed: false },
    ]);
  });

  it("marks everything of a cue that is left out, nothing of an unchanged one", () => {
    expect(removedSegments("(sighs)", "")).toEqual([{ text: "(sighs)", removed: true }]);
    expect(removedSegments("Same line", "Same line")).toEqual([{ text: "Same line", removed: false }]);
  });

  it("never highlights whitespace alone", () => {
    const segments = removedSegments("a\n[noise]\nb", "a\nb");
    expect(segments.every((s) => !s.removed || s.text.trim() !== "")).toBe(true);
    expect(segments.filter((s) => s.removed).map((s) => s.text.trim())).toEqual(["[noise]"]);
  });
});

describe("cue filter", () => {
  const cues = [
    { index: 1, start: "00:00:01,000", text: "Hello there" },
    { index: 12, start: "00:01:02,500", text: "General Kenobi" },
  ];

  it("finds text without case, the start time and the exact number", () => {
    expect(filterCues(cues, "  ")).toEqual(cues);
    expect(filterCues(cues, "KENOBI").map((c) => c.index)).toEqual([12]);
    expect(filterCues(cues, "01:02").map((c) => c.index)).toEqual([12]);
    expect(filterCues(cues, "12").map((c) => c.index)).toEqual([12]);
    // A digit also finds the times that contain it.
    expect(filterCues(cues, "1").map((c) => c.index)).toEqual([1, 12]);
  });
});
