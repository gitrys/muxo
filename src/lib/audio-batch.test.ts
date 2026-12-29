import { describe, expect, it } from "vitest";
import type { AlignResult_Serialize, Job_Serialize, Track_Serialize } from "@/bindings";
import {
  addUse,
  batchBlocker,
  batchOf,
  confidenceOf,
  dropGroup,
  emptyPair,
  factsOf,
  FRESH_STATE,
  isChecked,
  kindLabel,
  kindsOf,
  measuringNow,
  neighbour,
  NOTHING_SHARED,
  pairingInput,
  shownStatus,
  statusOf,
  trackKind,
  trackUse,
  wantsMeasuring,
  withFile,
  withoutGroup,
  withPairing,
  type Pair,
  type PairState,
  type Shared,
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
    frameDurationNs: null,
    audioProfile: null,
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

const NONE = NOTHING_SHARED;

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

  // What was typed, ticked and written for one pair of files, and what names its file itself.
  const used: PairState = {
    ...FRESH_STATE,
    align: { id: 5, key: "a" },
    merge: { id: 7, target: "newFile" },
    mergeError: "No space left",
    offset: { text: "1251", edited: true },
    checked: true,
    stretchOff: true,
  };
  const forgotten: PairState = { ...FRESH_STATE, align: used.align };

  it("forgets the offset, the tick and what was written once a file is another one", () => {
    const row = { ...pair(1, "/a.mkv", "/a.mka"), state: used };
    expect(withFile([row], 1, "other", "/x.mka")[0].state).toEqual(forgotten);
    expect(withFile([row], 1, "reference", "/x.mkv")[0].state).toEqual(forgotten);
    expect(withoutGroup([row], "other", ids(9))[0].state).toEqual(forgotten);
  });

  it("keeps them for the same file and for an offset typed before the files were chosen", () => {
    const row = { ...pair(1, "/a.mkv", "/a.mka"), state: used };
    expect(withFile([row], 1, "other", "/a.mka")[0].state).toEqual(used);
    const open = { ...pair(1, "/a.mkv", null), state: used };
    expect(withFile([open], 1, "other", "/a.mka")[0].state).toEqual(used);
    const paired = [{ reference: 0, other: 0, code: null }];
    expect(withPairing([open], { references: ["/a.mkv"], others: ["/a.mka"] }, paired, ids(9))[0].state).toEqual(used);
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

  it("rates another speed by the windows on its sloped line, with the frame rates known (D174)", () => {
    const pal = { verdict: "tempo" as const, ratio: 1.0427, frameRates: [25, 23.976023976] as [number, number] };
    const sure = confidenceOf(result([[1000, true], [1043, true], [1086, true], [1129, true], [400, false]], pal));
    expect(sure).toEqual({
      tone: "success",
      label: "80 % · 25 → 23.976",
      share: 0.8,
      detail: "4 of 5 windows agree, within ±0 ms of the line; runs at another speed (25 → 23.976 fps)",
    });
    // Off the line by more than the spread allowed.
    expect(confidenceOf(result([[1000, true], [1063, true], [1086, true], [1129, true]], pal)).tone).toBe("warning");
    // A factor without frame rates may be a measuring error: checked by hand.
    expect(confidenceOf(result([[1000, true], [1043, true]], { ...pal, frameRates: null })).label).toBe("Other speed");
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
    const facts = factsOf(measured, loaded, jobs, new Map(), NONE);
    expect(facts.offsetMs).toBe(1000);
    expect(wantsMeasuring(facts)).toBe(false);
    expect(statusOf(measured, facts)).toEqual({ text: "Measured", tone: "muted" });
    const typed = { ...measured, state: { ...measured.state, offset: { text: "-20", edited: true } } };
    expect(factsOf(typed, loaded, jobs, new Map(), NONE).offsetMs).toBe(-20);
  });

  it("takes the offset of another speed with the stretch, unless stretching is off (D174)", () => {
    const pal = { verdict: "tempo" as const, offsetMs: 834, ratio: 1.0427, frameRates: [25, 23.976023976] as [number, number] };
    const tempo = { kind: "audioAligned" as const, result: result([[1000, true], [1043, true]], pal) };
    const jobs = (id: number | null) => (id === 3 ? job(3, "succeeded", { outcome: tempo }) : undefined);
    const facts = factsOf(measured, loaded, jobs, new Map(), NONE);
    expect(facts.offsetMs).toBe(834);
    expect(facts.speed).toEqual({ ratio: 1.0427, pitch: "resample", format: "flac" });
    const chosen = factsOf(measured, loaded, jobs, new Map(), { ...NONE, pitch: "keepPitch", format: "ac3" });
    expect(chosen.speed).toEqual({ ratio: 1.0427, pitch: "keepPitch", format: "ac3" });
    const off = { ...measured, state: { ...measured.state, stretchOff: true } };
    const moved = factsOf(off, loaded, jobs, new Map(), NONE);
    expect(moved.speed).toBeNull();
    expect(moved.offsetChosen).toBe(false);
    expect(batchBlocker(off, moved, "newFile", { kind: "outputFolder" })).toBe("Measure first or type the offset");
    // A constant offset asks for no stretch.
    const constant = (id: number | null) => (id === 3 ? job(3, "succeeded", { outcome }) : undefined);
    expect(factsOf(measured, loaded, constant, new Map(), NONE).speed).toBeNull();
  });

  it("measures a pair not measured, or whose measurement failed, but not one waiting or missing a file", () => {
    const none = () => undefined;
    expect(wantsMeasuring(factsOf(complete, loaded, none, new Map(), NONE))).toBe(true);
    const failed = (id: number | null) => (id === 3 ? job(3, "failed", { error: "boom" }) : undefined);
    const failedFacts = factsOf(measured, loaded, failed, new Map(), NONE);
    expect(wantsMeasuring(failedFacts)).toBe(true);
    expect(statusOf(measured, failedFacts)).toEqual({ text: "Measuring failed: boom", tone: "error" });
    const waiting = (id: number | null) => (id === 3 ? job(3, "queued") : undefined);
    const waitingFacts = factsOf(measured, loaded, waiting, new Map(), NONE);
    expect(wantsMeasuring(waitingFacts)).toBe(false);
    expect(measuringNow(waitingFacts)).toBe(true);
    const half = pair(2, "/b.mkv", null);
    expect(wantsMeasuring(factsOf(half, loaded, none, new Map(), NONE))).toBe(false);
    expect(statusOf(half, factsOf(half, loaded, none, new Map(), NONE)).text).toBe("Missing a file");
  });

  it("shows why a job could not start", () => {
    const failed = { ...complete, state: { ...FRESH_STATE, alignError: "Measuring could not start: busy" } };
    expect(statusOf(failed, factsOf(failed, loaded, () => undefined, new Map(), NONE))).toEqual({
      text: "Measuring could not start: busy",
      tone: "error",
    });
  });

  it("shows the track added as written", () => {
    const written = { ...measured, state: { ...measured.state, merge: { id: 4, target: "newFile" as const } } };
    const jobs = (id: number | null) =>
      id === 3 ? job(3, "succeeded", { outcome }) : id === 4 ? job(4, "succeeded", { kind: "audio-merge" }) : undefined;
    expect(statusOf(written, factsOf(written, loaded, jobs, new Map(), NONE))).toEqual({ text: "Written", tone: "success" });
  });
});

describe("ticks and writing many (D151)", () => {
  const sure = { kind: "audioAligned" as const, result: result([[1000, true], [1000, true]]) };
  // Constant but few windows agree: taken over, as in the single view, yet not ticked by itself.
  const doubtful = { kind: "audioAligned" as const, result: result([[1000, true], [400, false], [300, false]]) };
  // No offset to take over: the row keeps its "0".
  const unsure = { kind: "audioAligned" as const, result: result([[0, false]], { verdict: "unsure", offsetMs: 0 }) };
  const row = (extra: Partial<Pair["state"]> = {}, reference = "/a.mkv"): Pair => ({
    ...pair(1, reference, "/a.mka"),
    state: { ...FRESH_STATE, align: { id: 3, key: JSON.stringify([reference, 1, "/a.mka", 1]) }, ...extra },
  });
  const measuredAs = (outcome: typeof sure, merge?: Job_Serialize["state"]) => (id: number | null) =>
    id === 3 ? job(3, "succeeded", { outcome }) : id === 4 && merge !== undefined ? job(4, merge) : undefined;
  const folder = { kind: "outputFolder" as const };

  it("ticks a sure row by itself, not a doubtful, unmeasured or written one, and keeps a tick set by hand", () => {
    expect(isChecked(row(), factsOf(row(), loaded, measuredAs(sure), new Map(), NONE))).toBe(true);
    expect(isChecked(row(), factsOf(row(), loaded, measuredAs(doubtful), new Map(), NONE))).toBe(false);
    expect(isChecked(pair(1, "/a.mkv", "/a.mka"), factsOf(pair(1, "/a.mkv", "/a.mka"), loaded, () => undefined, new Map(), NONE))).toBe(false);
    const written = row({ merge: { id: 4, target: "newFile" } });
    expect(isChecked(written, factsOf(written, loaded, measuredAs(sure, "succeeded"), new Map(), NONE))).toBe(false);
    const off = row({ checked: false });
    expect(isChecked(off, factsOf(off, loaded, measuredAs(sure), new Map(), NONE))).toBe(false);
    const on = row({ checked: true });
    expect(isChecked(on, factsOf(on, loaded, measuredAs(doubtful), new Map(), NONE))).toBe(true);
  });

  it("takes language and name typed in the episode, else in the list, else the track's own", () => {
    const facts = (p: Pair, shared: Partial<Shared>) =>
      factsOf(p, loaded, () => undefined, new Map(), { ...NONE, ...shared });
    expect(facts(row(), NONE)).toMatchObject({ language: "de", name: "Deutsch" });
    expect(facts(row(), { language: "en", name: " " })).toMatchObject({ language: "en", name: "Deutsch" });
    const typed = row({ fields: { key: JSON.stringify(["/a.mka", 1]), language: "", name: "Mine" } });
    expect(facts(typed, { language: "en", name: "All" })).toMatchObject({ language: "", name: "Mine" });
  });

  it("leaves out rows not measured, written, not replaceable or not ready, with the reason", () => {
    const blocker = (p: Pair, jobs: (id: number | null) => Job_Serialize | undefined, target: "newFile" | "replaceSource" = "newFile") =>
      batchBlocker(p, factsOf(p, loaded, jobs, new Map(), NONE), target, folder);
    expect(blocker(row(), measuredAs(sure))).toBeNull();
    expect(blocker(row(), measuredAs(doubtful))).toBeNull();
    expect(blocker(row(), measuredAs(unsure))).toBe("Measure first or type the offset");
    expect(blocker(pair(1, "/a.mkv", "/a.mka"), () => undefined)).toBe("Measure first or type the offset");
    const typed = row({ offset: { text: "120", edited: true } });
    expect(blocker(typed, measuredAs(unsure))).toBeNull();
    const written = row({ merge: { id: 4, target: "newFile" } });
    expect(blocker(written, measuredAs(sure, "succeeded"))).toBe("Already written; add it again in the episode");
    expect(blocker(written, measuredAs(sure, "running"))).toBe("The track is being added");
    const mp4 = row({}, "/a.mp4");
    expect(blocker(mp4, measuredAs(sure), "replaceSource")).toBe("Only an MKV file can be replaced; choose “New file”.");
    expect(blocker(mp4, measuredAs(sure), "newFile")).toBeNull();
    const half = pair(2, "/b.mkv", null);
    expect(blocker(half, () => undefined)).toBe("Choose the other release first");
    const noFolder = batchBlocker(row(), factsOf(row(), loaded, measuredAs(sure), new Map(), NONE), "newFile", null);
    expect(noFolder).toBe("Choose the folder for the new file");
  });

  it("shows why a ticked row is left out, unless something runs or ran", () => {
    const facts = factsOf(row(), loaded, measuredAs(unsure), new Map(), NONE);
    expect(shownStatus(row(), facts, "Measure first or type the offset")).toEqual({
      text: "Measure first or type the offset",
      tone: "warning",
    });
    expect(shownStatus(row(), facts, null)).toEqual({ text: "Measured", tone: "muted" });
    const running = factsOf(row(), loaded, (id) => (id === 3 ? job(3, "running") : undefined), new Map(), NONE);
    expect(shownStatus(row(), running, "Measure first or type the offset").tone).toBe("muted");
  });

  it("counts the ticked rows and writes only the ready ones, in the order of the list", () => {
    const first = { ...row(), id: 1 };
    const second = { ...row({ checked: true }), id: 2 };
    const third = { ...row({ checked: false }), id: 3 };
    const rows = [first, second, third].map((p, i) => ({
      pair: p,
      facts: factsOf(p, loaded, i === 1 ? measuredAs(unsure) : measuredAs(sure), new Map(), NONE),
    }));
    const { ticked, ready } = batchOf(rows, "newFile", folder);
    expect(ticked.map((r) => r.pair.id)).toEqual([1, 2]);
    expect(ready.map((r) => r.pair.id)).toEqual([1]);
  });
});

describe("the track used for measuring and adding (D152)", () => {
  const german = (id: number, extra: Partial<Track_Serialize> = {}): Track_Serialize => ({ ...audio(id), ...extra });
  const english = (id: number) => german(id, { language: "eng", languageIetf: "en", codec: "DTS" });
  const flagged = (track: Track_Serialize): Track_Serialize => ({ ...track, flags: { ...track.flags, default: true } });
  const names = new Map([
    ["de", "German"],
    ["en", "English"],
  ]);

  it("counts language, codec, channels and flags as the kind, not the name", () => {
    expect(trackKind(german(1, { name: "Deutsch" }))).toBe(trackKind(german(7, { name: "German DD" })));
    expect(trackKind(german(1))).not.toBe(trackKind(german(1, { codec: "DTS" })));
    expect(trackKind(german(1))).not.toBe(trackKind(german(1, { channels: 2 })));
    const commentary = german(1);
    commentary.flags = { ...commentary.flags, commentary: true };
    expect(trackKind(german(1))).not.toBe(trackKind(commentary));
    expect(kindLabel(commentary, names)).toBe("German · AC-3 · 5.1 · commentary");
  });

  it("lists the kinds of one side, the most common first, each file counted once", () => {
    const kinds = kindsOf([[german(1), english(2)], [german(1), german(3)], [english(1)], null], names);
    expect(kinds.map((k) => [k.label, k.files])).toEqual([
      ["English · DTS · 5.1", 2],
      ["German · AC-3 · 5.1", 2],
    ]);
  });

  it("takes the track chosen in the episode, else the kind chosen for all, else the default", () => {
    const tracks = [german(0, { kind: "video" }), flagged(english(1)), german(2)];
    const kind = trackKind(german(9));
    expect(trackUse(tracks, null, "/a.mkv", null)).toEqual({ id: 1, own: false, kindMissing: false });
    expect(trackUse(tracks, null, "/a.mkv", kind)).toEqual({ id: 2, own: false, kindMissing: false });
    expect(trackUse(tracks, { path: "/a.mkv", id: 1 }, "/a.mkv", kind)).toEqual({ id: 1, own: true, kindMissing: false });
    // A choice for another file, or a track the file no longer has (or no audio track), does not count.
    expect(trackUse(tracks, { path: "/b.mkv", id: 2 }, "/a.mkv", null).id).toBe(1);
    expect(trackUse(tracks, { path: "/a.mkv", id: 5 }, "/a.mkv", null).id).toBe(1);
    expect(trackUse(tracks, { path: "/a.mkv", id: 0 }, "/a.mkv", null).id).toBe(1);
    expect(trackUse(null, { path: "/a.mkv", id: 2 }, "/a.mkv", kind)).toEqual({ id: null, own: false, kindMissing: false });
  });

  it("falls back to the default track where the kind is missing, and does not add that track", () => {
    const missing = trackKind(german(1, { codec: "FLAC" }));
    expect(trackUse([german(1), german(2)], null, "/a.mka", missing)).toEqual({ id: 1, own: false, kindMissing: true });
    const p = { ...pair(1, "/a.mkv", "/a.mka"), state: { ...FRESH_STATE, offset: { text: "120", edited: true } } };
    const facts = factsOf(p, loaded, () => undefined, new Map(), { ...NONE, otherKind: missing });
    expect(facts.otherUse.kindMissing).toBe(true);
    expect(batchBlocker(p, facts, "newFile", { kind: "outputFolder" })).toBe(
      "No track of the kind chosen for all; choose one for this episode",
    );
    // A track chosen for the episode counts again.
    const own = { ...p, state: { ...p.state, otherChoice: { path: "/a.mka", id: 1 } } };
    const ownFacts = factsOf(own, loaded, () => undefined, new Map(), { ...NONE, otherKind: missing });
    expect(batchBlocker(own, ownFacts, "newFile", { kind: "outputFolder" })).toBeNull();
  });
});

describe("measuring with one track and adding another (D156)", () => {
  const german = (id: number, extra: Partial<Track_Serialize> = {}): Track_Serialize => ({ ...audio(id), ...extra });
  const norwegian = (id: number) => german(id, { language: "nor", languageIetf: "no", name: "Norsk" });
  const tracks = [german(1), norwegian(2)];
  const noKind = trackKind(norwegian(9));

  it("adds the measured track unless another is chosen for the episode or all", () => {
    expect(addUse(tracks, null, "/a.mkv", null, 1)).toEqual({ id: 1, own: false, kindMissing: false });
    expect(addUse(tracks, null, "/a.mkv", noKind, 1)).toEqual({ id: 2, own: false, kindMissing: false });
    expect(addUse(tracks, { path: "/a.mkv", id: 2 }, "/a.mkv", null, 1)).toEqual({ id: 2, own: true, kindMissing: false });
    // "As measured" chosen in the episode wins over the kind chosen for all.
    expect(addUse(tracks, { path: "/a.mkv", id: "measured" }, "/a.mkv", noKind, 1)).toEqual({
      id: 1,
      own: true,
      kindMissing: false,
    });
    // A choice for another file, or a track the file does not have, does not count.
    expect(addUse(tracks, { path: "/b.mkv", id: 2 }, "/a.mkv", null, 1).id).toBe(1);
    expect(addUse(tracks, { path: "/a.mkv", id: 7 }, "/a.mkv", null, 1).id).toBe(1);
    expect(addUse(null, null, "/a.mkv", null, 1)).toEqual({ id: null, own: false, kindMissing: false });
    expect(addUse(tracks, null, "/a.mkv", null, null).id).toBeNull();
  });

  it("falls back to the measured track where the kind to add is missing, and does not add it", () => {
    expect(addUse([german(1)], null, "/a.mkv", noKind, 1)).toEqual({ id: 1, own: false, kindMissing: true });
    const lacking: (path: string | null) => TrackLoad = (path) =>
      path === null ? { loading: false, tracks: null, error: null } : { loading: false, tracks: [german(1)], error: null };
    const p = { ...pair(1, "/a.mkv", "/b.mkv"), state: { ...FRESH_STATE, offset: { text: "120", edited: true } } };
    const facts = factsOf(p, lacking, () => undefined, new Map(), { ...NONE, addKind: noKind });
    expect(batchBlocker(p, facts, "newFile", { kind: "outputFolder" })).toBe(
      "No track of the kind chosen to add; choose one in the episode",
    );
  });

  it("measures with the measured track and adds the other, with its own language and name", () => {
    const both: (path: string | null) => TrackLoad = (path) =>
      path === null ? { loading: false, tracks: null, error: null } : { loading: false, tracks, error: null };
    const p = {
      ...pair(1, "/a.mkv", "/b.mkv"),
      state: { ...FRESH_STATE, offset: { text: "120", edited: true }, addChoice: { path: "/b.mkv", id: 2 } },
    };
    const facts = factsOf(p, both, () => undefined, new Map(), NONE);
    expect(facts.otherTrack).toBe(1);
    expect(facts.alignKey).toBe(JSON.stringify(["/a.mkv", 1, "/b.mkv", 1]));
    expect(facts.addTrack).toBe(2);
    expect([facts.language, facts.name]).toEqual(["no", "Norsk"]);
    expect(facts.otherKey).toBe(JSON.stringify(["/b.mkv", 2]));
    expect(batchBlocker(p, facts, "newFile", { kind: "outputFolder" })).toBeNull();
  });
});
