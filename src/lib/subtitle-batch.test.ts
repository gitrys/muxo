import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize, type LooseRow_Serialize } from "@/bindings";
import {
  comparePair,
  type BatchRow,
  NO_VIDEO_SECTION,
  addedKeys,
  batchCounts,
  batchRows,
  blockedReason,
  canGoWithoutVideo,
  columnState,
  groupByVideo,
  groupRows,
  keysBetween,
  listedSelection,
  latestJobs,
  menuTargets,
  multiMenu,
  neighbour,
  NO_INTENT,
  NO_VIDEO,
  NO_VIDEO_SYNC,
  processTargets,
  removable,
  removeBlocked,
  removeQuestion,
  restoreBlocked,
  restoreQuestion,
  retryableJob,
  rowAudio,
  revealedRows,
  rowKey,
  rowsInOrder,
  rowStatus,
  withoutVideo,
} from "./subtitle-batch";

function added(id: number, path: string, fileName: string, missing = false) {
  return { id, kind: "subtitles", language: "eng", cues: 30, external: { path, fileName, missing } };
}

type Added = ReturnType<typeof added>;

/** What the backend says about each added subtitle (D85; decided in `facts.rs`). */
function checkOf(track: Added, syncAudio: number | null = null) {
  const srt = track.external.path.endsWith(".srt");
  const processBlocked = track.external.missing
    ? `Muxo's copy of ${track.external.fileName} is missing; add the subtitle again.`
    : srt
      ? null
      : "Remove HI and sync work on SRT subtitles only.";
  return { track: track.id, srt, processBlocked, saveBlocked: "An added subtitle is a file already.", syncAudio };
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
    facts: { subtitles: tracks.map((t) => checkOf(t, ready ? 1 : null)) },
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

  it("syncs to the chosen audio track, else the backend's default for that subtitle (D85, D120)", () => {
    expect(rowAudio(files[0], 1000, NO_INTENT)).toBe(1);
    expect(rowAudio(files[0], 1000, { ...NO_INTENT, audio: 7 })).toBe(7);
    expect(rowAudio(undefined, 1000, NO_INTENT)).toBeNull();
    // Each subtitle has its own default, as the German audio for a German subtitle.
    const a = file("/a.mkv", "A.mkv", []);
    a.facts.subtitles = [
      checkOf(added(1000, "/data/a.en.srt", "A.en.srt"), 1),
      checkOf(added(1001, "/data/a.de.srt", "A.de.srt"), 2),
    ] as unknown as typeof a.facts.subtitles;
    expect(rowAudio(a, 1000, NO_INTENT)).toBe(1);
    expect(rowAudio(a, 1001, NO_INTENT)).toBe(2);
    expect(rowAudio(a, 1002, NO_INTENT)).toBeNull();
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

  it("counts only selected rows that are still listed (removed rows were counted and left Process 0)", () => {
    const rows = batchRows(files);
    const [first, second, third] = rows.map((r) => r.key);
    const ticks = new Map([
      [first!, { ...NO_INTENT, hi: true }],
      [third!, { ...NO_INTENT, sync: true }],
    ]);
    const intentOf = (key: string) => ticks.get(key) ?? NO_INTENT;
    // All selected rows were removed: nothing counts as selected, Process takes all ticked rows.
    const gone = listedSelection(rows, new Set(["gone-1", "gone-2", "gone-3"]));
    expect(gone.size).toBe(0);
    expect(processTargets(rows, gone, intentOf).map((r) => r.key)).toEqual([first, third]);
    // One of two selected rows was removed: only the listed one counts.
    const some = listedSelection(rows, new Set(["gone", third!]));
    expect([...some]).toEqual([third]);
    expect(processTargets(rows, some, intentOf).map((r) => r.key)).toEqual([third]);
    // Nothing removed: the same set, so nothing renders anew.
    const all = new Set([first!, second!]);
    expect(listedSelection(rows, all)).toBe(all);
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

describe("the menu of several subtitles (D117)", () => {
  const looseRows = [loose("/subs/C.en.srt", "C.en.srt")];
  // Restore is possible unless the backend says otherwise (D103).
  const rows = batchRows(files, looseRows).map((row) => ({ ...row, restoreBlocked: null }));
  const keys = rows.map((r) => r.key);

  it("acts on the selection when the row is part of it, else on the row alone", () => {
    const selected = new Set([keys[3]!, keys[0]!]);
    expect(menuTargets(rows, selected, keys[3]!).map((r) => r.key)).toEqual([keys[0], keys[3]]);
    expect(menuTargets(rows, selected, keys[1]!).map((r) => r.key)).toEqual([keys[1]]);
    expect(menuTargets(rows, new Set([keys[0]!]), keys[0]!).map((r) => r.key)).toEqual([keys[0]]);
    expect(menuTargets(rows, selected, "gone")).toEqual([]);
  });

  it("restores, retries and removes only the rows that can", () => {
    const latest = new Map([
      [keys[0]!, job(1, "running")],
      [keys[1]!, job(2, "failed")],
      [keys[2]!, job(3, "succeeded")],
      [keys[3]!, job(4, "interrupted")],
    ]);
    const locked = (path: string) => path === "/b.mkv";
    const menu = multiMenu(rows, latest, locked);
    expect(menu.restore.map((r) => r.key)).toEqual([keys[1], keys[3]]);
    expect(menu.retry).toEqual([2, 4]);
    expect(menu.remove.map((r) => r.key)).toEqual([keys[1], keys[3]]);
  });

  it("names why one row cannot be restored, as its own menu says", () => {
    const row = rows[0]!;
    expect(restoreBlocked(row, job(1, "queued"), false)).toContain("Wait for");
    expect(restoreBlocked(row, undefined, true)).toContain("remux");
    expect(restoreBlocked({ ...row, restoreBlocked: "Nothing to restore." }, undefined, false)).toBe("Nothing to restore.");
    expect(restoreBlocked(row, job(1, "succeeded"), false)).toBeNull();
    expect(retryableJob(job(1, "cancelled"))?.id).toBe(1);
    expect(retryableJob(job(1, "succeeded"))).toBeNull();
    expect(removable(job(1, "running"), false)).toBe(false);
    expect(removable(undefined, false)).toBe(true);
  });

  it("locks the trash in Main while a sync or HI removal of that subtitle waits or runs (D68 addendum)", () => {
    const latest = latestJobs([
      job(3, "running", { kind: JOB_KINDS.subtitleSync, subject: "/a.mkv", track: 1001 }),
      job(2, "queued", { subject: "/a.mkv", track: 1000 }),
      job(1, "succeeded", { subject: "/b.mkv", track: 1000 }),
    ]);
    expect(removeBlocked(latest, "/a.mkv", 1000)).toContain("Being synced or processed");
    expect(removeBlocked(latest, "/a.mkv", 1001)).toContain("Being synced or processed");
    // Another subtitle, a job that ended, a file without jobs: free.
    expect(removeBlocked(latest, "/a.mkv", 1002)).toBeNull();
    expect(removeBlocked(latest, "/b.mkv", 1000)).toBeNull();
    expect(removeBlocked(latestJobs([]), "/a.mkv", 1000)).toBeNull();
  });

  it("asks before removing one or several, with or without a video", () => {
    const [withVideo, , , withoutVideoRow] = rows;
    expect(removeQuestion([withVideo!]).title).toBe("Remove A.en.srt?");
    expect(removeQuestion([withVideo!]).description).toContain("no longer added to A.mkv");
    expect(removeQuestion([withoutVideoRow!]).description).toMatch(/^It leaves the list/);
    expect(removeQuestion([withVideo!, rows[1]!]).title).toBe("Remove 2 subtitles?");
    expect(removeQuestion([withVideo!, rows[1]!]).description).toMatch(/^They are no longer added/);
    expect(removeQuestion([withVideo!, withoutVideoRow!]).description).toMatch(/^Those added to a video/);
    expect(removeQuestion([withoutVideoRow!, withoutVideoRow!]).description).toMatch(/^They leave the list/);
  });

  it("asks before restoring several, naming what is undone (D118)", () => {
    const [first, second] = rows;
    expect(restoreQuestion([first!, second!]).title).toBe("Restore 2 subtitles?");
    expect(restoreQuestion([first!, second!]).description).toContain("HI removal, syncs and shifts");
    expect(restoreQuestion([first!, second!]).description).toContain("Your own files stay");
    expect(restoreQuestion([first!]).title).toBe("Restore A.en.srt?");
  });
});

describe("open added subtitles from Bulk edit (UI audit P8)", () => {
  const members = [
    { path: "E01.mkv", track: { id: 3 } },
    { path: "E02.mkv", track: { id: 3 } },
    { path: "E03.mkv", track: { id: 4 } },
  ];

  it("keeps the members whose added subtitle is a row of the Subtitles tab", () => {
    const rows = new Set([rowKey("E01.mkv", 3), rowKey("E03.mkv", 4), rowKey("E09.mkv", 3)]);
    expect(addedKeys(members, rows)).toEqual([rowKey("E01.mkv", 3), rowKey("E03.mkv", 4)]);
  });

  it("is empty when none is listed there, so the menu shows no entry", () => {
    expect(addedKeys(members, new Set([rowKey("E02.mkv", 4)]))).toEqual([]);
  });
});

describe("the Subtitles tab grouped like Main (UI audit P9)", () => {
  type Series = NonNullable<LibraryFile_Serialize["series"]>;
  const show = (season: number, episode: number): Series => ({ name: "Dark", key: "dark", season, episode, lastEpisode: null });
  const video = (path: string, series: Series | null, tracks: Added[]) => ({ ...file(path, path.slice(1), tracks), series });
  // Added in this order: the second episode before the first, a movie in between.
  const videos = [
    video("/dark2.mkv", show(1, 2), [added(1000, "/data/d2.srt", "D2.srt")]),
    video("/movie.mkv", null, [added(1000, "/data/m.srt", "M.srt")]),
    video("/dark1.mkv", show(1, 1), [added(1000, "/data/d1.en.srt", "D1.en.srt"), added(1001, "/data/d1.de.srt", "D1.de.srt")]),
    video("/dark-s2.mkv", show(2, 1), [added(1000, "/data/s2.srt", "S2.srt")]),
  ];
  const groups = groupRows(batchRows(videos, [loose("/own/x.srt", "x.srt")]), videos);
  const names = (rows: { fileName: string }[]) => rows.map((r) => r.fileName);

  it("puts movies first, then series by season and episode, then the subtitles without a video", () => {
    expect(names(rowsInOrder(groups))).toEqual(["M.srt", "D1.en.srt", "D1.de.srt", "D2.srt", "S2.srt", "x.srt"]);
    expect(groups.series.map((s) => [s.id, s.count, s.seasons.map((x) => x.id)])).toEqual([
      ["series:dark", 4, ["season:dark:1", "season:dark:2"]],
    ]);
  });

  it("leaves out the rows of collapsed sections from the shown ones", () => {
    expect(names(rowsInOrder(groups, new Set(["season:dark:1", NO_VIDEO_SECTION])))).toEqual(["M.srt", "S2.srt"]);
    expect(names(rowsInOrder(groups, new Set(["series:dark", "movies"])))).toEqual(["x.srt"]);
  });

  it("opens the sections holding rows chosen from elsewhere, and only those", () => {
    const collapsed = new Set(["series:dark", "season:dark:1", "season:dark:2", NO_VIDEO_SECTION]);
    const next = revealedRows(collapsed, groups, [rowKey("/dark1.mkv", 1001), rowKey("/own/x.srt", 1000)]);
    expect([...next]).toEqual(["season:dark:2"]);
    const open = new Set<string>();
    expect(revealedRows(open, groups, [rowKey("/dark1.mkv", 1000)])).toBe(open);
  });
});

describe("two subtitles to compare (W3, D209)", () => {
  const row = (key: string, path: string, more: Partial<BatchRow> = {}): BatchRow =>
    ({ key, path, videoName: "Film.mkv", trackId: Number(key), srt: true, missing: false, ...more }) as BatchRow;

  it("takes exactly two readable subtitles of one video", () => {
    expect(comparePair([row("3", "a"), row("4", "a")]).pair?.map((r) => r.trackId)).toEqual([3, 4]);
    expect(comparePair([row("3", "a")]).blocked).toMatch(/Select two/);
    expect(comparePair([row("3", "a"), row("4", "b")]).blocked).toMatch(/same video/);
    expect(comparePair([row("3", "a"), row("4", "a", { videoName: null })]).blocked).toMatch(/added to a video/);
    expect(comparePair([row("3", "a"), row("4", "a", { srt: false })]).blocked).toMatch(/SRT/);
  });
});
