import { describe, expect, it } from "vitest";
import type { CueRow } from "@/bindings";
import { srtTime } from "./manual-sync";
import {
  defaultLine,
  findCues,
  keepLines,
  lineOf,
  moveTo,
  onCues,
  pickLine,
  pointsOf,
  positionOf,
  setHere,
  setPos,
  startVisual,
  steppedPos,
} from "./visual-sync";

const FIFTH = { fromStart: 5, fromEnd: 5 };

const cue = (index: number, startMs: number, text = `Cue ${index}`): CueRow => ({
  index,
  start: srtTime(startMs),
  startMs,
  endMs: startMs + 2_000,
  text,
});
const cues = [cue(1, 46_250, "Hallo."), cue(212, 1_409_160, "BEN!\nICH BRAUCHE SIE!"), cue(1544, 5_180_520, "ALLES OKAY!")];

describe("scenes", () => {
  it("start on the lines the setting names, nothing set", () => {
    const many = Array.from({ length: 12 }, (_, i) => cue(i + 1, (i + 1) * 10_000));
    const v = startVisual("row");
    expect(lineOf(v, "a", many, FIFTH)?.index).toBe(5);
    expect(lineOf(v, "b", many, FIFTH)?.index).toBe(8);
    expect(positionOf(v, "b", many, FIFTH)).toBe(80_000);
    expect(lineOf(v, "a", many, { fromStart: 1, fromEnd: 1 })?.index).toBe(1);
    expect(lineOf(v, "b", many, { fromStart: 1, fromEnd: 1 })?.index).toBe(12);
    expect(pointsOf(v, many, FIFTH)).toBeNull();
    expect(lineOf(v, "a", [], FIFTH)).toBeNull();
  });

  it("start on the first and the last line when there are too few for the setting", () => {
    // 3 cues: the 5th does not exist, and 5th from both ends would put B before A.
    expect(defaultLine(cues, "a", FIFTH)?.index).toBe(1);
    expect(defaultLine(cues, "b", FIFTH)?.index).toBe(1544);
    const nine = Array.from({ length: 9 }, (_, i) => cue(i + 1, i * 1000));
    // The 5th and the 5th from the end of nine are the same line: first and last instead.
    expect(defaultLine(nine, "a", FIFTH)?.index).toBe(1);
    expect(defaultLine(nine, "b", FIFTH)?.index).toBe(9);
    expect(defaultLine([cue(1, 0)], "b", FIFTH)?.index).toBe(1);
  });

  it("go to another line, which drops what was set", () => {
    let v = setHere(startVisual("row"), "a", 50_000);
    v = pickLine(v, "a", cues[1]);
    expect(v.a).toEqual({ line: { index: 212, startMs: 1_409_160, text: "BEN!\nICH BRAUCHE SIE!" }, pos: 1_409_160, set: null });
    expect(v.active).toBe("a");
  });

  it("make two points once both are set, from the lines to where they are spoken", () => {
    let v = pickLine(startVisual("row"), "a", cues[1]);
    v = moveTo(v, "a", 1_413_591);
    expect(pointsOf(v, cues, FIFTH)).toBeNull();
    v = setHere(v, "a", 1_413_591);
    v = setHere(v, "b", 5_188_726);
    expect(v.active).toBe("b");
    expect(pointsOf(v, cues, FIFTH)).toEqual({
      kind: "points",
      a: { from: 1_409_160, to: 1_413_591 },
      b: { from: 5_180_520, to: 5_188_726 },
    });
  });
});

// "Remove HI" leaves lines out: the scenes went by number and slipped to other lines (D239).
describe("scenes after the lines changed", () => {
  const before = Array.from({ length: 20 }, (_, i) => cue(i + 1, (i + 1) * 10_000, `Line ${i + 1}`));
  /** Lines 2 and 3 gone, line 12 without its "(sighs)": numbers and texts change, times stay. */
  const after = before
    .filter((c) => c.index !== 2 && c.index !== 3)
    .map((c, i) => ({ ...c, index: i + 1, text: c.index === 12 ? "Twelve" : c.text }));
  const both = (a: CueRow, b: CueRow) => setHere(setHere(pickLine(pickLine(startVisual("row"), "a", a), "b", b), "a", 51_000), "b", 121_000);

  it("stay on their lines", () => {
    const v = onCues(both(before[4], before[11]), after);
    expect(lineOf(v, "a", after, FIFTH)).toMatchObject({ index: 3, text: "Line 5" });
    expect(lineOf(v, "b", after, FIFTH)).toMatchObject({ index: 10, text: "Twelve" });
    expect(pointsOf(v, after, FIFTH)).toEqual({ kind: "points", a: { from: 50_000, to: 51_000 }, b: { from: 120_000, to: 121_000 } });
  });

  it("stay on a default line that was set", () => {
    const v = keepLines(setHere(startVisual("row"), "a", 51_000), before, FIFTH);
    expect(lineOf(v, "a", after, FIFTH)?.text).toBe("Line 5");
    // B was not touched: it goes on following the setting.
    expect(v.b.line).toBeNull();
  });

  it("start anew when their line is gone", () => {
    const v = onCues(both(before[2], before[11]), after);
    expect(v.a).toEqual({ line: null, pos: null, set: null });
    expect(v.b.set).toBe(121_000);
    expect(pointsOf(v, after, FIFTH)).toBeNull();
  });

  it("stay on their lines when all of them moved", () => {
    const moved = before.map((c) => cue(c.index, c.startMs + 10_000, c.text));
    expect(lineOf(both(before[4], before[11]), "a", moved, FIFTH)?.text).toBe("Line 5");
  });
});

describe("findCues", () => {
  it("finds by text, number and time", () => {
    expect(findCues(cues, "brauche").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "#1544").map((c) => c.index)).toEqual([1544]);
    expect(findCues(cues, "212").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "23:29").map((c) => c.index)).toEqual([212]);
    expect(findCues(cues, "").length).toBe(3);
  });

  it("lists every cue without a search, so a line near the end is there too, and limits a search", () => {
    const many = Array.from({ length: 1214 }, (_, i) => cue(i + 1, 46_250 + i * 5000, i % 2 === 0 ? "yes" : "no"));
    expect(findCues(many, "", 200).map((c) => c.index)).toContain(1210);
    expect(findCues(many, "yes", 200).length).toBe(200);
  });
});

// D186: the steps came from mpv's frames (+1 s showed +1.002, ten −0.1 s made −0.849).
describe("steppedPos and setPos", () => {
  it("adds steps exactly, never below 0", () => {
    let pos = 50_382;
    for (let i = 0; i < 10; i++) pos = steppedPos(pos, -100);
    expect(pos).toBe(49_382);
    expect(steppedPos(50_382, 1000)).toBe(51_382);
    expect(steppedPos(40, -100)).toBe(0);
  });

  it("sets the scene's time while mpv shows its frame, else mpv's place", () => {
    expect(setPos(50_382, 50_384)).toBe(50_382);
    expect(setPos(50_382, 50_342)).toBe(50_382);
    expect(setPos(50_382, 52_000)).toBe(52_000);
    expect(setPos(null, 52_000)).toBe(52_000);
  });
});
