import { describe, expect, it } from "vitest";
import type { CueRow } from "@/bindings";
import {
  compareBlocked,
  compareCues,
  compareTracks,
  countsText,
  defaultPartner,
  normalCueText,
  shownRows,
  textSimilarity,
  timingText,
  type ComparedRow,
} from "./cue-compare";

/** Cues at irregular gaps (1.5 to 6 s) like real subtitles, 2 s long, from a fixed seed. */
function track(count: number, map: (startMs: number, i: number) => number = (t) => t): CueRow[] {
  let seed = 7;
  let t = 60_000;
  const cues: CueRow[] = [];
  for (let i = 0; i < count; i++) {
    seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
    t += 1_500 + (seed % 4_500);
    const startMs = Math.round(map(t, i));
    cues.push({ index: i + 1, start: `${startMs}`, startMs, endMs: startMs + 2_000, text: `Sentence number ${i + 1}.` });
  }
  return cues;
}

const renumber = (cues: CueRow[]) => cues.map((cue, i) => ({ ...cue, index: i + 1 }));
const statuses = (rows: ComparedRow[]) => rows.map((row) => row.status);

describe("compareCues", () => {
  it("pairs every cue of two equal tracks", () => {
    const a = track(120);
    const result = compareCues(a, track(120));
    expect(result.counts).toEqual({ same: 120, text: 0, time: 0, onlyA: 0, onlyB: 0 });
    expect(result.timing).toEqual({ startMs: 0, endMs: 0 });
  });

  it("leaves a gap where only one track has cues, and lines up the rest", () => {
    const b = track(120);
    // A has five extra cues (a song) between cue 50 and 51 of B.
    const song = [0, 1, 2, 3, 4].map((k) => ({
      index: 0,
      start: "",
      startMs: b[49].endMs + 50 + k * 60,
      endMs: b[49].endMs + 100 + k * 60,
      text: `♪ la la ${k} ♪`,
    }));
    const a = renumber([...b.slice(0, 50), ...song, ...b.slice(50)]);
    const result = compareCues(a, b);
    expect(result.counts).toEqual({ same: 120, text: 0, time: 0, onlyA: 5, onlyB: 0 });
    expect(statuses(result.rows).slice(49, 56)).toEqual(["same", "onlyA", "onlyA", "onlyA", "onlyA", "onlyA", "same"]);
    expect(result.rows[50].b).toBeNull();
    expect(result.rows[55].a?.text).toBe(result.rows[55].b?.text);
  });

  it("takes a constant offset out before pairing", () => {
    const a = track(150);
    const b = track(150, (t) => t + 500);
    const result = compareCues(a, b);
    expect(result.counts.same).toBe(150);
    expect(Math.abs(result.timing.startMs - 500)).toBeLessThanOrEqual(50);
    expect(result.rows.every((row) => Math.abs(row.shiftMs ?? 0) <= 50)).toBe(true);
    expect(timingText(result.timing, 0)).toBe("B is 0.5 s later");
  });

  it("follows an offset that grows over the file", () => {
    const a = track(400);
    const first = a[0].startMs;
    const span = a[399].startMs - first;
    // From 0.2 s to 3.2 s later over the file.
    const b = track(400, (t) => t + 200 + (3_000 * (t - first)) / span);
    const result = compareCues(a, b);
    expect(result.counts.same).toBeGreaterThanOrEqual(396);
    expect(Math.abs(result.timing.startMs - 200)).toBeLessThanOrEqual(150);
    expect(Math.abs(result.timing.endMs - 3_200)).toBeLessThanOrEqual(150);
    expect(timingText(result.timing, span)).toMatch(/^B drifts from 0\.\d s later to 3\.\d s later over \d+ min$/);
  });

  it("marks another text and another time of a pair", () => {
    const a = track(60);
    const b = track(60).map((cue, i) =>
      i === 10
        ? { ...cue, text: "A different sentence." }
        : i === 20
          ? { ...cue, startMs: cue.startMs + 700, endMs: cue.endMs + 700 }
          : cue,
    );
    const result = compareCues(a, b);
    expect(result.rows[10].status).toBe("text");
    expect(result.rows[20]).toMatchObject({ status: "time", shiftMs: 700 });
    expect(result.counts).toMatchObject({ same: 58, text: 1, time: 1 });
  });

  it("counts formatting and case as the same text", () => {
    const a = track(30);
    const b = a.map((cue) => ({ ...cue, text: `<i>${cue.text.toUpperCase()}</i>` }));
    expect(compareCues(a, b).counts.same).toBe(30);
  });

  it("puts every cue in a row of its own when the other track is empty", () => {
    const result = compareCues(track(5), []);
    expect(statuses(result.rows)).toEqual(["onlyA", "onlyA", "onlyA", "onlyA", "onlyA"]);
    expect(compareCues([], track(2)).counts.onlyB).toBe(2);
    expect(compareCues([], []).rows).toEqual([]);
  });
});

describe("texts", () => {
  it("normalizes tags, case and spaces", () => {
    expect(normalCueText("<i>Hello</i>  {\\an8}World\n")).toBe("hello world");
    expect(textSimilarity("hello world", "hello world")).toBe(1);
    expect(textSimilarity("hello", "xyz")).toBe(0);
  });

  it("says what is not zero", () => {
    expect(countsText({ same: 380, text: 12, time: 0, onlyA: 162, onlyB: 14 })).toBe(
      "380 same · 12 different text · 162 only in A · 14 only in B",
    );
    expect(countsText({ same: 0, text: 0, time: 0, onlyA: 0, onlyB: 0 })).toBe("No cues");
    expect(timingText({ startMs: 40, endMs: 60 }, 60_000)).toBe("Same timing");
    expect(timingText({ startMs: -1_250, endMs: -1_250 }, 60_000)).toBe("B is 1.3 s earlier");
  });

  it("filters to differences and to text", () => {
    const result = compareCues(track(10), [...track(10).slice(0, 9)]);
    expect(shownRows(result.rows, true, "")).toHaveLength(1);
    expect(shownRows(result.rows, false, "number 3.")).toHaveLength(1);
    expect(shownRows(result.rows, false, "")).toHaveLength(10);
  });
});

describe("defaultPartner", () => {
  const a = { id: 14, language: "en", kind: "full" };
  it("starts with the likely duplicate, else the same language, else the first other", () => {
    const sdh = { id: 13, language: "en", kind: "sdh" };
    const twin = { id: 15, language: "en", kind: "full" };
    const de = { id: 4, language: "de", kind: "full" };
    expect(defaultPartner(a, [de, sdh, a, twin])).toBe(15);
    expect(defaultPartner(a, [de, sdh, a])).toBe(13);
    expect(defaultPartner(a, [de, a])).toBe(4);
    expect(defaultPartner(a, [a])).toBeNull();
  });
});

describe("compareTracks and compareBlocked", () => {
  const tracks = [
    { id: 0, kind: "video", language: null, name: null },
    { id: 14, kind: "subtitles", language: "eng", name: "English" },
    { id: 15, kind: "subtitles", language: "eng", name: "English" },
    { id: 20, kind: "subtitles", language: "ger", name: "PGS" },
  ];
  const proposals = [
    { id: 14, language: { value: "en" }, subtitleKind: "full" },
    { id: 15, language: { value: "en" }, subtitleKind: "full" },
    { id: 20, language: { value: "de" }, subtitleKind: "full" },
  ];
  const checks = [
    { track: 14, cuesBlocked: null },
    { track: 15, cuesBlocked: null },
    { track: 20, cuesBlocked: "Image subtitles have no text." },
  ];
  const label = (t: { id: number }) => `Subtitle track ${t.id}`;

  it("offers the readable subtitle tracks with the proposed language and kind", () => {
    expect(compareTracks(tracks, proposals, checks, label)).toEqual([
      { id: 14, label: "Subtitle track 14", language: "en", kind: "full" },
      { id: 15, label: "Subtitle track 15", language: "en", kind: "full" },
    ]);
  });

  it("is blocked by the track's own reason, or when no other track can be read", () => {
    const readable = compareTracks(tracks, proposals, checks, label);
    expect(compareBlocked(14, null, readable)).toBeNull();
    expect(compareBlocked(20, "Image subtitles have no text.", readable)).toBe("Image subtitles have no text.");
    expect(compareBlocked(14, null, readable.slice(0, 1))).toBe(
      "No other subtitle track of this file can be read to compare with.",
    );
  });
});
