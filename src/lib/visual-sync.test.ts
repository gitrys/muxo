import { describe, expect, it } from "vitest";
import type { CueRow } from "@/bindings";
import { srtTime } from "./manual-sync";
import { findCues, lineOf, moveTo, pickLine, pointsOf, positionOf, setHere, startVisual } from "./visual-sync";

const cue = (index: number, startMs: number, text = `Cue ${index}`): CueRow => ({
  index,
  start: srtTime(startMs),
  startMs,
  text,
});
const cues = [cue(1, 46_250, "Hallo."), cue(212, 1_409_160, "BEN!\nICH BRAUCHE SIE!"), cue(1544, 5_180_520, "ALLES OKAY!")];

describe("scenes", () => {
  it("start on the first and the last line, nothing set", () => {
    const v = startVisual("row");
    expect(lineOf(v, "a", cues)?.index).toBe(1);
    expect(lineOf(v, "b", cues)?.index).toBe(1544);
    expect(positionOf(v, "b", cues)).toBe(5_180_520);
    expect(pointsOf(v, cues)).toBeNull();
    expect(lineOf(v, "a", [])).toBeNull();
  });

  it("go to another line, which drops what was set", () => {
    let v = setHere(startVisual("row"), "a", 50_000);
    v = pickLine(v, "a", cues[1]);
    expect(v.a).toEqual({ line: 212, pos: 1_409_160, set: null });
    expect(v.active).toBe("a");
  });

  it("make two points once both are set, from the lines to where they are spoken", () => {
    let v = pickLine(startVisual("row"), "a", cues[1]);
    v = moveTo(v, "a", 1_413_591);
    expect(pointsOf(v, cues)).toBeNull();
    v = setHere(v, "a", 1_413_591);
    v = setHere(v, "b", 5_188_726);
    expect(v.active).toBe("b");
    expect(pointsOf(v, cues)).toEqual({
      kind: "points",
      a: { from: 1_409_160, to: 1_413_591 },
      b: { from: 5_180_520, to: 5_188_726 },
    });
  });
});

describe("findCues", () => {
  it("finds by text, number and time", () => {
    expect(findCues(cues, "brauche").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "#1544").map((c) => c.index)).toEqual([1544]);
    expect(findCues(cues, "212").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "23:29").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "").length).toBe(3);
    expect(findCues(cues, "", 2).length).toBe(2);
  });
});
