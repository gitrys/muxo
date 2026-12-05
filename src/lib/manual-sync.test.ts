import { describe, expect, it } from "vitest";
import type { CueRow } from "@/bindings";
import { parseShift, playLabel, shiftSamples, shiftText, srtTime } from "./manual-sync";

const cue = (index: number, startMs: number): CueRow => ({
  index,
  start: srtTime(startMs),
  startMs,
  endMs: startMs + 2_000,
  text: `Cue ${index}`,
});

describe("srtTime", () => {
  it("writes SRT times and stops at zero", () => {
    expect(srtTime(7_290_867)).toBe("02:01:30,867");
    expect(srtTime(-500)).toBe("00:00:00,000");
  });
});

describe("playLabel", () => {
  it("says how long it plays", () => {
    expect(playLabel(2000)).toBe("Play 2 s and back");
    expect(playLabel(2500)).toBe("Play 2.5 s and back");
    expect(playLabel(500)).toBe("Play 0.5 s and back");
    expect(playLabel(10_000)).toBe("Play 10 s and back");
  });
});

describe("shiftText", () => {
  it("names the direction", () => {
    expect(shiftText(1500)).toBe("+1.500 s");
    expect(shiftText(-100)).toBe("−0.100 s");
    expect(shiftText(0)).toBe("0.000 s");
  });
});

describe("shiftSamples", () => {
  it("shows the first, a middle and the last cue before and after", () => {
    const cues = [cue(1, 46_250), cue(2, 60_000), cue(3, 1_409_160), cue(4, 3_000_000), cue(5, 7_198_040)];
    expect(shiftSamples(cues, 1500)).toEqual([
      { index: 1, before: "00:00:46,250", after: "00:00:47,750" },
      { index: 3, before: "00:23:29,160", after: "00:23:30,660" },
      { index: 5, before: "01:59:58,040", after: "01:59:59,540" },
    ]);
  });

  it("shows each cue once when there are few, and stops at zero", () => {
    expect(shiftSamples([cue(1, 1000)], -2000)).toEqual([{ index: 1, before: "00:00:01,000", after: "00:00:00,000" }]);
    expect(shiftSamples([], 100)).toEqual([]);
  });
});

describe("parseShift", () => {
  it("reads seconds as typed", () => {
    expect(parseShift("1.5")).toBe(1500);
    expect(parseShift("-0,25")).toBe(-250);
    expect(parseShift("+2")).toBe(2000);
    expect(parseShift("−0.1")).toBe(-100);
    expect(parseShift(".5")).toBe(500);
  });

  it("refuses what is no number or more than a day", () => {
    expect(parseShift("")).toBeNull();
    expect(parseShift("1.5s")).toBeNull();
    expect(parseShift("abc")).toBeNull();
    expect(parseShift("100000")).toBeNull();
  });
});
