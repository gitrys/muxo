import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize, type LooseRow_Serialize } from "@/bindings";
import {
  batchCounts,
  batchRows,
  blockedReason,
  canGoWithoutVideo,
  columnState,
  groupByVideo,
  keysBetween,
  latestJobs,
  neighbour,
  NO_INTENT,
  NO_VIDEO,
  NO_VIDEO_SYNC,
  processSummary,
  processTargets,
  rowAudio,
  rowKey,
  rowStatus,
  withoutVideo,
} from "./subtitle-batch";

function added(id: number, path: string, fileName: string, missing = false) {
  return { id, kind: "subtitles", language: "eng", cues: 30, external: { path, fileName, missing } };
}

type Added = ReturnType<typeof added>;

/** What the backend says about each added subtitle (D85; decided in `facts.rs`). */
function checkOf(track: Added) {
  const srt = track.external.path.endsWith(".srt");
  const processBlocked = track.external.missing
    ? `Muxo's copy of ${track.external.fileName} is missing; add the subtitle again.`
    : srt
      ? null
      : "Remove HI and sync work on SRT subtitles only.";
  return { track: track.id, srt, processBlocked, saveBlocked: "An added subtitle is a file already." };
}

function file(path: string, name: string, tracks: Added[], ready = true): LibraryFile_Serialize {
  return {
    path,
    name,
    status: ready
      ? {
          status: "ready",
          tracks: [
            { id: 0, kind: "video", external: null },
            { id: 1, kind: "audio", language: "eng", codec: "AAC", external: null },
            ...tracks,
          ],
          proposal: {
            tracks: [
              { id: 0, keep: true, codec: "AVC", channels: null, language: { value: null } },
              { id: 1, keep: true, codec: "AAC", channels: "2.0", language: { value: "en" } },
            ],
          },
        }
      : { status: "pending" },
    facts: { syncAudio: ready ? 1 : null, subtitles: tracks.map(checkOf) },
  } as unknown as LibraryFile_Serialize;
}

function job(id: number, state: Job_Serialize["state"], fields: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind: JOB_KINDS.subtitleProcess,
    title: "Process",
    subject: "/a.mkv",
    track: 1000,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: 0,
    updatedAt: 0,
    ...fields,
  };
}

/** A subtitle without a video (D116) as the backend lists it. */
function loose(path: string, fileName: string, savedTo: string | null = null): LooseRow_Serialize {
  const track = added(1000, `/data/loose/${fileName}`, fileName);
  return { path, track, check: checkOf(track), savedTo } as unknown as LooseRow_Serialize;
}

const files = [
  file("/a.mkv", "A.mkv", [added(1000, "/data/a.en.srt", "A.en.srt"), added(1001, "/data/a.de.ass", "A.de.ass")]),
  file("/pending.mkv", "Pending.mkv", [], false),
  file("/b.mkv", "B.mkv", [added(1000, "/data/b.srt", "B.srt", true)]),
];

describe("subtitle batch rows", () => {
  it("lists every added subtitle of the analysed files in list order", () => {
    const rows = batchRows(files);
    expect(rows.map((r) => [r.key, r.fileName, r.srt, r.missing])).toEqual([
      [rowKey("/a.mkv", 1000), "A.en.srt", true, false],
      [rowKey("/a.mkv", 1001), "A.de.ass", false, false],
      [rowKey("/b.mkv", 1000), "B.srt", true, true],
    ]);
    expect(rows[0]?.videoName).toBe("A.mkv");
  });

  it("names why a row cannot be processed", () => {
    const [srt, ass, missing] = batchRows(files);
    expect(blockedReason(srt!, { ...NO_INTENT, hi: true }, null)).toBeNull();
    expect(blockedReason(srt!, { ...NO_INTENT, sync: true }, null)).toContain("no audio track");
    expect(blockedReason(srt!, { ...NO_INTENT, sync: true }, 1)).toBeNull();
    expect(blockedReason(ass!, { ...NO_INTENT, hi: true }, 1)).toContain("SRT");
    expect(blockedReason(missing!, { ...NO_INTENT, hi: true }, 1)).toContain("missing");
  });

  it("syncs to the chosen audio track, else the backend's default (D85)", () => {
    expect(rowAudio(files[0], NO_INTENT)).toBe(1);
    expect(rowAudio(files[0], { ...NO_INTENT, audio: 7 })).toBe(7);
    expect(rowAudio(undefined, NO_INTENT)).toBeNull();
  });

  it("processes the selected rows, else all, with something ticked", () => {
    const rows = batchRows(files);
    const [first, second, third] = rows.map((r) => r.key);
    const ticks = new Map([
      [first!, { ...NO_INTENT, hi: true }],
      [third!, { ...NO_INTENT, sync: true }],
    ]);
    const intentOf = (key: string) => ticks.get(key) ?? NO_INTENT;
    expect(processTargets(rows, new Set(), intentOf).map((r) => r.key)).toEqual([first, third]);
    expect(processTargets(rows, new Set([second!, third!]), intentOf).map((r) => r.key)).toEqual([third]);
  });

  it("takes Shift ranges in row order, both ways", () => {
    const rows = batchRows(files);
    const keys = rows.map((r) => r.key);
    expect(keysBetween(rows, keys[2]!, keys[0]!)).toEqual(keys);
    expect(keysBetween(rows, keys[1]!, keys[1]!)).toEqual([keys[1]]);
    expect(keysBetween(rows, "gone", keys[1]!)).toEqual([keys[1]]);
  });

  it("finds the subtitle before and after for the editor, none past either end or for a row that went", () => {
    const rows = batchRows(files);
    const keys = rows.map((r) => r.key);
    expect(neighbour(rows, keys[1]!, -1)).toBe(keys[0]);
    expect(neighbour(rows, keys[1]!, 1)).toBe(keys[2]);
    expect(neighbour(rows, keys[0]!, -1)).toBeNull();
    expect(neighbour(rows, keys[keys.length - 1]!, 1)).toBeNull();
    expect(neighbour(rows, "gone", 1)).toBeNull();
  });

  it("shows a column header as all, none or some", () => {
    const rows = batchRows(files);
    expect(columnState(rows, () => true)).toBe(true);
    expect(columnState(rows, () => false)).toBe(false);
    expect(columnState(rows, (key) => key === rows[0]!.key)).toBe("indeterminate");
    expect(columnState([], () => true)).toBe(false);
  });

  it("groups the dialog's choice by video and leaves unassigned subtitles out", () => {
    expect(groupByVideo(["/s/1.srt", "/s/2.srt", "/s/3.srt"], ["/a.mkv", null, "/a.mkv"])).toEqual([
      { path: "/a.mkv", files: ["/s/1.srt", "/s/3.srt"] },
    ]);
  });
});

describe("subtitle batch status", () => {
  it("takes the newest processing or sync job of each row", () => {
    const latest = latestJobs([
      job(9, "running", { kind: JOB_KINDS.subtitleSync }),
      job(8, "failed"),
      job(7, "succeeded", { track: 1001 }),
      job(6, "succeeded", { kind: JOB_KINDS.remux, track: null }),
      job(5, "succeeded", { track: null }),
    ]);
    expect(latest.get(rowKey("/a.mkv", 1000))?.id).toBe(9);
    expect(latest.get(rowKey("/a.mkv", 1001))?.id).toBe(7);
    expect(latest.size).toBe(2);
  });

  it("says waiting, running, done, not applied, failed", () => {
    expect(rowStatus(undefined)).toMatchObject({ tone: "muted", text: "—", job: null });
    expect(rowStatus(job(1, "queued"))).toMatchObject({ tone: "running", text: "Waiting…" });
    expect(rowStatus(job(1, "running", { progress: 0.4, message: "Syncing with alass… 40 %" }))).toMatchObject({
      tone: "running",
      progress: 0.4,
      text: "Syncing with alass… 40 %",
    });
    expect(rowStatus(job(1, "succeeded", { message: "Removed HI from a.srt: 3 of 30 cues changed." })).tone).toBe("ok");
    const refused = { kind: "syncEnded", applied: false } as const;
    expect(
      rowStatus(job(1, "succeeded", { message: "Removed HI … Not applied: alass moved the cues unevenly.", outcome: refused }))
        .tone,
    ).toBe("warn");
    expect(rowStatus(job(1, "succeeded", { outcome: { kind: "syncEnded", applied: true } })).tone).toBe("ok");
    // D82: the outcome decides, not the words; a message alone no longer counts as refused.
    expect(rowStatus(job(1, "succeeded", { message: "Not applied: …" })).tone).toBe("ok");
    expect(rowStatus(job(1, "failed", { error: "alass could not sync" }))).toMatchObject({
      tone: "error",
      text: "alass could not sync",
    });
  });

  it("counts processed, waiting and failed rows", () => {
    const rows = batchRows(files);
    const statuses = new Map([
      [rows[0]!.key, rowStatus(job(1, "succeeded"))],
      [rows[1]!.key, rowStatus(job(2, "queued"))],
      [rows[2]!.key, rowStatus(job(3, "failed"))],
    ]);
    expect(batchCounts(rows, (key) => statuses.get(key) ?? rowStatus(undefined))).toEqual({
      subtitles: 3,
      processed: 1,
      errors: 1,
      active: 1,
    });
  });

  it("sums up a finished run", () => {
    expect(processSummary([job(1, "succeeded"), job(2, "succeeded")])).toEqual({
      text: "Subtitles processed (2 subtitles): 2 done. Details in the Subtitles tab.",
      warning: false,
    });
    const mixed = processSummary([
      job(1, "succeeded"),
      job(2, "succeeded", { message: "Not applied: …", outcome: { kind: "syncEnded", applied: false } }),
      job(3, "failed"),
      job(4, "cancelled"),
    ]);
    expect(mixed.text).toBe(
      "Subtitles processed (4 subtitles): 1 done · 1 sync not applied · 1 failed · 1 stopped. Details in the Subtitles tab.",
    );
    expect(mixed.warning).toBe(true);
  });
});

describe("subtitles without a video (D116)", () => {
  const looseRows = [loose("/subs/C.en.srt", "C.en.srt", "/subs/C.en.no-hi.srt")];

  it("come after the subtitles of the videos, keyed by their own file", () => {
    const rows = batchRows(files, looseRows);
    const last = rows[rows.length - 1];
    expect(rows).toHaveLength(4);
    expect(last).toMatchObject({
      key: rowKey("/subs/C.en.srt", 1000),
      path: "/subs/C.en.srt",
      videoName: null,
      fileName: "C.en.srt",
      srt: true,
      savedTo: "/subs/C.en.no-hi.srt",
    });
    expect(rows[0]?.savedTo).toBeNull();
  });

  it("remove HI but are never synced", () => {
    const row = batchRows([], looseRows)[0]!;
    expect(blockedReason(row, { ...NO_INTENT, hi: true }, null)).toBeNull();
    expect(blockedReason(row, { ...NO_INTENT, sync: true }, 1)).toBe(NO_VIDEO_SYNC);
  });

  it("are split from the subtitles for videos in the dialog's choice", () => {
    const subtitles = ["/s/1.srt", "/s/2.srt", "/s/3.srt"];
    const choice = ["/a.mkv", NO_VIDEO, null];
    expect(groupByVideo(subtitles, choice)).toEqual([{ path: "/a.mkv", files: ["/s/1.srt"] }]);
    expect(withoutVideo(subtitles, choice)).toEqual(["/s/2.srt"]);
  });

  it("are SRT only", () => {
    expect(canGoWithoutVideo("/s/a.EN.SRT")).toBe(true);
    expect(canGoWithoutVideo("/s/a.ass")).toBe(false);
  });
});
