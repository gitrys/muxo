import { describe, expect, it } from "vitest";
import type { AlignResult_Serialize, Job_Serialize, Track_Serialize } from "@/bindings";
import {
  confidenceOf,
  dropGroup,
  emptyPair,
  factsOf,
  FRESH_STATE,
  measuringNow,
  neighbour,
  pairingInput,
  statusOf,
  wantsMeasuring,
  withFile,
  withoutGroup,
  withPairing,
  type Pair,
  type TrackLoad,
} from "./audio-batch";

function pair(id: number, reference: string | null, other: string | null, code: string | null = null): Pair {
  return { id, reference, other, code, state: FRESH_STATE };
}

function ids(start: number) {
  let next = start;
  return () => next++;
}

function result(points: [number, boolean][], extra: Partial<AlignResult_Serialize> = {}): AlignResult_Serialize {
  return {
    verdict: "constant",
    offsetMs: 1000,
    ratio: 1,
    frameRates: null,
    points: points.map(([offsetMs, used], i) => ({ atMs: i * 1000, offsetMs, confidence: 3, used })),
    referenceMs: 60_000,
    otherMs: 60_000,
    speech: [],
    ...extra,
  };
}

function audio(id: number): Track_Serialize {
  return {
    id,
    kind: "audio",
    codec: "AC-3",
    language: "ger",
    languageIetf: "de",
    name: "Deutsch",
    channels: 6,
    flags: {
      default: false,
      forced: false,
      enabled: true,
      hearingImpaired: false,
      visualImpaired: false,
      commentary: false,
      original: false,
    },
    cues: null,
    cuesEstimated: false,
    number: id + 1,
    external: null,
  };
}

function job(id: number, state: Job_Serialize["state"], extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind: "audio-align",
    title: "Line up audio",
    subject: "/a.mkv",
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: null,
    updatedAt: null,
    ...extra,
  };
}

const loaded: (path: string | null) => TrackLoad = (path) =>
  path === null ? { loading: false, tracks: null, error: null } : { loading: false, tracks: [audio(1)], error: null };

describe("dropGroup", () => {
  it("fills the group with fewer files, the references when even", () => {
    expect(dropGroup([emptyPair(0)])).toBe("reference");
    expect(dropGroup([pair(1, "/a.mkv", null)])).toBe("other");
    expect(dropGroup([pair(1, "/a.mkv", "/a.mka")])).toBe("reference");
    expect(dropGroup([pair(1, "/a.mkv", "/a.mka"), pair(2, null, "/b.mka")])).toBe("reference");
  });
});

describe("pairingInput", () => {
  it("pairs two files dropped into an empty tab with each other, as before the list", () => {
    expect(pairingInput([emptyPair(0)], "reference", ["/a.mkv", "/b.mka"])).toEqual({
      references: ["/a.mkv"],
      others: ["/b.mka"],
    });
  });

  it("takes the files of rows missing a partner and leaves complete rows out", () => {
    const pairs = [pair(1, "/e1.mkv", "/e1.mka"), pair(2, "/e2.mkv", null), pair(3, null, "/e3.mka")];
    expect(pairingInput(pairs, "other", ["/e2.mka"])).toEqual({
      references: ["/e2.mkv"],
      others: ["/e3.mka", "/e2.mka"],
    });
  });

  it("does not add a file twice to its group", () => {
    const pairs = [pair(1, "/e1.mkv", null)];
    expect(pairingInput(pairs, "reference", ["/e1.mkv", "/e2.mkv", "/e2.mkv"])).toEqual({
      references: ["/e1.mkv", "/e2.mkv"],
      others: [],
    });
  });
});

describe("withPairing", () => {
  it("keeps complete rows, keeps the id and state of the row that had the reference, and sorts by episode", () => {
    const typed = { ...FRESH_STATE, offset: { text: "480", edited: true } };
    const pairs = [pair(1, "/e2.mkv", "/e2.mka", "S01E02"), { ...pair(2, "/e1.mkv", null, "S01E01"), state: typed }];
    const input = { references: ["/e1.mkv"], others: ["/e1.mka", "/e3.mka"] };
    const next = withPairing(
      pairs,
      input,
      [
        { reference: 0, other: 0, code: "S01E01" },
        { reference: null, other: 1, code: "S01E03" },
      ],
      ids(10),
    );
    expect(next.map((p) => [p.id, p.reference, p.other, p.code])).toEqual([
      [2, "/e1.mkv", "/e1.mka", "S01E01"],
      [1, "/e2.mkv", "/e2.mka", "S01E02"],
      [10, null, "/e3.mka", "S01E03"],
    ]);
    expect(next[0].state).toBe(typed);
  });

  it("takes the empty pair of the single view for the first row, and puts rows without episode last by name", () => {
    const next = withPairing(
      [emptyPair(0)],
      { references: ["/Ep 10.mkv", "/Ep 2.mkv"], others: [] },
      [
        { reference: 0, other: null, code: null },
        { reference: 1, other: null, code: null },
      ],
      ids(5),
    );
    expect(next.map((p) => [p.id, p.reference])).toEqual([
      [5, "/Ep 2.mkv"],
      [0, "/Ep 10.mkv"],
    ]);
  });

  it("leaves an empty pair when nothing is left", () => {
    expect(withPairing([emptyPair(0)], { references: [], others: [] }, [], ids(3)).map((p) => p.id)).toEqual([0]);
  });
});

describe("withoutGroup and withFile", () => {
  it("clears a group, drops rows left empty and keeps one pair", () => {
    const pairs = [pair(1, "/a.mkv", "/a.mka"), pair(2, "/b.mkv", null)];
    expect(withoutGroup(pairs, "reference", ids(9)).map((p) => [p.id, p.reference, p.other])).toEqual([[1, null, "/a.mka"]]);
    expect(withoutGroup([pair(2, "/b.mkv", null)], "reference", ids(9)).map((p) => p.id)).toEqual([9]);
  });

  it("sets the chosen file of one row and keeps its state", () => {
    const pairs = [pair(1, "/a.mkv", null), pair(2, "/b.mkv", null)];
    const next = withFile(pairs, 2, "other", "/x.mka");
    expect(next[1]).toEqual({ ...pairs[1], other: "/x.mka" });
    expect(next[0]).toBe(pairs[0]);
  });
});

describe("neighbour", () => {
  it("pages through the rows and stops at either end", () => {
    const pairs = [pair(4, "/a", "/b"), pair(7, "/c", "/d")];
    expect(neighbour(pairs, 4, 1)).toBe(7);
    expect(neighbour(pairs, 7, 1)).toBeNull();
    expect(neighbour(pairs, 4, -1)).toBeNull();
    expect(neighbour(pairs, 99, 1)).toBeNull();
  });
});

describe("confidenceOf", () => {
  it("is sure when most windows agree closely on a constant offset", () => {
    const sure = confidenceOf(result([[1000, true], [1003, true], [998, true], [1001, true], [400, false]]));
    expect(sure).toEqual({ tone: "success", label: "80 %", share: 0.8, detail: "4 of 5 windows agree, within ±3 ms" });
  });

  it("asks for a check when too few windows agree or they lie too far apart", () => {
    expect(confidenceOf(result([[1000, true], [1000, true], [400, false]])).tone).toBe("warning");
    expect(confidenceOf(result([[1000, true], [1020, true]])).detail).toBe("2 of 2 windows agree, within ±20 ms");
    expect(confidenceOf(result([[1000, true], [1020, true]])).tone).toBe("warning");
  });

  it("names another speed and an unsure measurement", () => {
    expect(confidenceOf(result([[1000, true]], { verdict: "tempo" })).label).toBe("Other speed");
    const unsure = confidenceOf(result([[0, false]], { verdict: "unsure" }));
    expect(unsure).toEqual({ tone: "warning", label: "No reliable offset", share: null, detail: "0 of 1 windows agree" });
  });
});

describe("factsOf, wantsMeasuring, statusOf", () => {
  const complete = pair(1, "/a.mkv", "/a.mka");
  const key = JSON.stringify(["/a.mkv", 1, "/a.mka", 1]);
  const measured = { ...complete, state: { ...FRESH_STATE, align: { id: 3, key } } };
  const outcome = { kind: "audioAligned" as const, result: result([[1000, true], [1000, true]]) };

  it("takes the measured offset until it is typed over", () => {
    const jobs = (id: number | null) => (id === 3 ? job(3, "succeeded", { outcome }) : undefined);
    const facts = factsOf(measured, loaded, jobs, new Map());
    expect(facts.offsetMs).toBe(1000);
    expect(wantsMeasuring(facts)).toBe(false);
    expect(statusOf(measured, facts)).toEqual({ text: "Measured", tone: "muted" });
    const typed = { ...measured, state: { ...measured.state, offset: { text: "-20", edited: true } } };
    expect(factsOf(typed, loaded, jobs, new Map()).offsetMs).toBe(-20);
  });

  it("measures a pair not measured, or whose measurement failed, but not one waiting or missing a file", () => {
    const none = () => undefined;
    expect(wantsMeasuring(factsOf(complete, loaded, none, new Map()))).toBe(true);
    const failed = (id: number | null) => (id === 3 ? job(3, "failed", { error: "boom" }) : undefined);
    const failedFacts = factsOf(measured, loaded, failed, new Map());
    expect(wantsMeasuring(failedFacts)).toBe(true);
    expect(statusOf(measured, failedFacts)).toEqual({ text: "Measuring failed: boom", tone: "error" });
    const waiting = (id: number | null) => (id === 3 ? job(3, "queued") : undefined);
    const waitingFacts = factsOf(measured, loaded, waiting, new Map());
    expect(wantsMeasuring(waitingFacts)).toBe(false);
    expect(measuringNow(waitingFacts)).toBe(true);
    const half = pair(2, "/b.mkv", null);
    expect(wantsMeasuring(factsOf(half, loaded, none, new Map()))).toBe(false);
    expect(statusOf(half, factsOf(half, loaded, none, new Map())).text).toBe("Missing a file");
  });

  it("shows the track added as written", () => {
    const written = { ...measured, state: { ...measured.state, merge: { id: 4, target: "newFile" as const } } };
    const jobs = (id: number | null) =>
      id === 3 ? job(3, "succeeded", { outcome }) : id === 4 ? job(4, "succeeded", { kind: "audio-merge" }) : undefined;
    expect(statusOf(written, factsOf(written, loaded, jobs, new Map()))).toEqual({ text: "Written", tone: "success" });
  });
});
