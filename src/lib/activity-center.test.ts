import { describe, expect, it } from "vitest";
import {
  JOB_KINDS,
  type AppUpdate_Serialize,
  type Job_Serialize,
  type LibraryFile_Serialize,
  type OpenSubtitlesQuota_Serialize,
  type ToolsStatus_Serialize,
  type WorkView_Serialize,
} from "@/bindings";
import {
  type CenterState,
  jobMarks,
  centerCounts,
  finishedTodayEntries,
  needsYouEntries,
  newFailures,
  runningEntries,
  startOfDay,
  systemStrip,
} from "./activity-center";
import { EMPTY_WORK_VIEW } from "./work";

const NOW = new Date(2026, 11, 11, 15, 0).getTime();
const TODAY = NOW - 60 * 60 * 1000;
const YESTERDAY = startOfDay(NOW) - 60 * 1000;

function job(id: number, extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind: JOB_KINDS.remux,
    title: `Remux /m/film${id}.mkv`,
    subject: `/m/film${id}.mkv`,
    track: null,
    state: "succeeded",
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: TODAY,
    updatedAt: TODAY,
    ...extra,
  };
}

function file(path: string, extra: Record<string, unknown> = {}): LibraryFile_Serialize {
  return {
    path,
    name: path.split("/").pop(),
    status: { status: "pending" },
    series: null,
    tmdb: null,
    seriesTmdb: null,
    remuxed: null,
    facts: { tmdbUncertain: false },
    ...extra,
  } as unknown as LibraryFile_Serialize;
}

function state(extra: Partial<CenterState> = {}): CenterState {
  return {
    jobs: [],
    view: EMPTY_WORK_VIEW,
    files: [],
    tools: null,
    toolUpdates: null,
    appUpdate: null,
    quota: null,
    ...extra,
  };
}

function quota(remaining: number, allowed: number): OpenSubtitlesQuota_Serialize {
  return { remaining, allowed, resetAt: "01:00", username: null, vip: false };
}

describe("runningEntries", () => {
  it("lists running jobs before waiting ones, each with Cancel", () => {
    const entries = runningEntries([
      job(3, { state: "queued" }),
      job(2, { state: "running", progress: 0.4, message: "Muxing" }),
      job(1),
    ]);
    expect(entries.map((e) => [e.key, e.tone, e.progress])).toEqual([
      ["run-2", "running", 0.4],
      ["run-3", "queued", null],
    ]);
    expect(entries[0].detail).toBe("Remux · Muxing");
    expect(entries[1].actions).toEqual([{ kind: "cancel", job: 3 }]);
  });

  it("offers no Cancel for a running edit in place (D28)", () => {
    const [entry] = runningEntries([job(1, { kind: JOB_KINDS.quickEdit, state: "running" })]);
    expect(entry.actions).toEqual([]);
  });
});

describe("needsYouEntries", () => {
  it("shows a failed job with Retry and the error to copy", () => {
    const [entry] = needsYouEntries(
      state({ jobs: [job(4, { state: "failed", title: "Remux", error: "not enough free space" })], files: [file("/m/film4.mkv")] }),
    );
    expect(entry).toMatchObject({ tag: "Job failed", tone: "failed", title: "Remux" });
    expect(entry.detail).toBe("film4.mkv: not enough free space");
    expect(entry.actions).toEqual([
      { kind: "retry", job: 4 },
      { kind: "copy", text: "not enough free space" },
    ]);
  });

  it("shows an interrupted job with Retry", () => {
    const [entry] = needsYouEntries(state({ jobs: [job(5, { state: "interrupted" })] }));
    expect(entry).toMatchObject({ tag: "Interrupted", tone: "failed", detail: expect.stringContaining("Muxo closed") });
    expect(entry.actions).toEqual([{ kind: "retry", job: 5 }]);
  });

  it("drops a failure once a newer job on the same file exists", () => {
    const failed = job(1, { state: "failed", subject: "/m/a.mkv" });
    const again = job(2, { state: "succeeded", subject: "/m/a.mkv" });
    // Newest first, as the backend sends them.
    expect(needsYouEntries(state({ jobs: [again, failed] }))).toEqual([]);
  });

  it("gives a retried job a new key, so a dismissed failure comes back after the next one", () => {
    const first = needsYouEntries(state({ jobs: [job(1, { state: "failed" })] }))[0].key;
    const second = needsYouEntries(state({ jobs: [job(1, { state: "failed", attempts: 2 })] }))[0].key;
    expect(second).not.toBe(first);
  });

  it("reports a stopped analysis from the work view, not the job (D38)", () => {
    const view: WorkView_Serialize = {
      ...EMPTY_WORK_VIEW,
      pending: 3,
      analysisStopped: { job: 9, state: "cancelled", error: null },
    };
    const entries = needsYouEntries(
      state({ view, jobs: [job(9, { kind: JOB_KINDS.analysis, state: "cancelled" }), job(8, { kind: JOB_KINDS.analysis, state: "failed" })] }),
    );
    expect(entries).toHaveLength(1);
    expect(entries[0]).toMatchObject({ title: "Analysis stopped", detail: "3 files are not analysed.", tone: "warning" });
    expect(entries[0].actions).toEqual([{ kind: "retry", job: 9 }]);
  });

  it("groups uncertain TMDB matches of a series and confirms them at once (D185)", () => {
    const series = { name: "Dark", key: "dark", season: 1, episode: 1 };
    const match = { found: { id: 70523, title: "Dark", year: 2017, uncertain: true }, atMs: 0, byHand: false };
    const files = [
      file("/s/Dark.S01E01.mkv", { series, seriesTmdb: match, facts: { tmdbUncertain: true } }),
      file("/s/Dark.S01E02.mkv", { series, seriesTmdb: match, facts: { tmdbUncertain: true } }),
      file("/m/sure.mkv"),
    ];
    const [entry] = needsYouEntries(state({ files }));
    expect(entry).toMatchObject({ tag: "Check match", title: "TMDB match uncertain: Dark (2017)", detail: "2 files" });
    expect(entry.actions[0]).toEqual({ kind: "confirmMatch", paths: ["/s/Dark.S01E01.mkv", "/s/Dark.S01E02.mkv"] });
  });

  it("names added subtitles whose copy is gone and leads to the first (D34)", () => {
    const status = {
      status: "ready",
      tracks: [
        { id: 0, external: null },
        { id: 3, external: { missing: true } },
        { id: 4, external: { missing: true } },
      ],
    };
    const [entry] = needsYouEntries(state({ files: [file("/m/a.mkv", { status })] }));
    expect(entry).toMatchObject({ tag: "Files gone", title: "2 added subtitles are missing", detail: "a.mkv" });
    expect(entry.actions).toEqual([{ kind: "showFile", path: "/m/a.mkv", trackId: 3 }]);
  });

  it("puts listed files that are gone into one entry", () => {
    const missing = { status: { status: "missing" } };
    const [entry] = needsYouEntries(state({ files: [file("/m/a.mkv", missing), file("/m/b.mkv", missing), file("/m/c.mkv")] }));
    expect(entry).toMatchObject({ title: "2 files are no longer found", detail: "a.mkv, b.mkv" });
  });

  it("warns from 80 % of the day's OpenSubtitles downloads", () => {
    expect(needsYouEntries(state({ quota: quota(5, 20) }))).toEqual([]);
    const [entry] = needsYouEntries(state({ quota: quota(4, 20) }));
    expect(entry).toMatchObject({ tag: "Quota", title: "OpenSubtitles: 16 of 20 downloads used today", detail: "Resets 01:00" });
  });

  it("offers a newer Muxo and tool updates", () => {
    const appUpdate: AppUpdate_Serialize = {
      state: { checkAtStart: true, checkedAt: 1, latest: "0.10.0", error: null },
      current: "0.9.0",
      newer: true,
      checkedNow: false,
    };
    const tools = { packages: [{ package: "mkvtoolnix", displayName: "MKVToolNix", ready: true, optional: false }] } as unknown as ToolsStatus_Serialize;
    const entries = needsYouEntries(
      state({
        appUpdate,
        tools,
        toolUpdates: [{ package: "mkvtoolnix", latest: "96.0", installed: "95.0", newer: true, error: null }],
      }),
    );
    expect(entries.map((e) => e.title)).toEqual(["Muxo 0.10.0 is available", "A tool update is available"]);
    expect(entries[0].actions).toEqual([{ kind: "releasePage" }]);
    expect(entries[1]).toMatchObject({ detail: "MKVToolNix 96.0", actions: [{ kind: "showTools" }] });
  });

  it("leaves out dismissed entries", () => {
    const all = needsYouEntries(state({ jobs: [job(1, { state: "failed" })], quota: quota(0, 20) }));
    expect(all).toHaveLength(2);
    expect(needsYouEntries(state({ jobs: [job(1, { state: "failed" })], quota: quota(0, 20) }), new Set([all[0].key]))).toEqual([
      all[1],
    ]);
  });
});

describe("finishedTodayEntries", () => {
  it("lists today's successes, not yesterday's or failed ones", () => {
    const entries = finishedTodayEntries(
      [job(3), job(2, { state: "failed" }), job(1, { updatedAt: YESTERDAY })],
      [file("/m/film3.mkv", { remuxed: { output: "/out/film3.mkv", differences: [], warnings: null } })],
      NOW,
    );
    expect(entries).toHaveLength(1);
    expect(entries[0]).toMatchObject({ title: "Remuxed film3.mkv", detail: "/out/film3.mkv", tone: "done" });
    expect(entries[0].actions).toEqual([{ kind: "openOutput" }]);
  });

  it("marks a sync whose result was not taken (D82)", () => {
    const refused = job(1, {
      kind: JOB_KINDS.subtitleSync,
      message: "Result implausible",
      outcome: { kind: "syncEnded", applied: false } as unknown as Job_Serialize["outcome"],
    });
    const [entry] = finishedTodayEntries([refused], [], NOW);
    expect(entry).toMatchObject({ title: "Sync not applied", tone: "warning", actions: [] });
  });
});

describe("systemStrip", () => {
  it("shows tools, keys, the quota, servers and a newer Muxo", () => {
    const tools = {
      packages: [{ package: "ffmpeg", displayName: "ffmpeg", ready: false, optional: false }],
    } as unknown as ToolsStatus_Serialize;
    const items = systemStrip(
      { tools, toolUpdates: null, appUpdate: null, quota: quota(2, 20) },
      { tmdb: "saved", subdl: "none", opensubtitles: "saved", subsource: "session", jimaku: "none" },
      [{ id: 1, name: "NAS", state: "online" }],
    );
    expect(items.map((i) => [i.label, i.value, i.tone])).toEqual([
      ["Tools", "missing ffmpeg", "warning"],
      ["TMDB", "ready", "ok"],
      ["SubDL", "no key", "off"],
      ["OpenSubtitles", "2 of 20 downloads left", "warning"],
      ["SubSource", "key for this session", "ok"],
      ["Jimaku", "no key", "off"],
      ["NAS", "online", "ok"],
    ]);
  });
});

describe("centerCounts", () => {
  it("counts failed ones among those that need the user", () => {
    const needs = needsYouEntries(state({ jobs: [job(1, { state: "failed" })], quota: quota(0, 20) }));
    expect(centerCounts([], needs, [])).toEqual({ active: 0, needsYou: 2, failed: 1, doneToday: 0 });
  });
});

// Failures also get a toast (D193 addendum); successes stay in the center only.
describe("newFailures", () => {
  it("gives a job that ran in this window and then failed, with Retry", () => {
    const before = jobMarks([job(1, { state: "running" }), job(2, { state: "succeeded" })]);
    const failures = newFailures(before, [job(1, { state: "failed", error: "Disk full." })], []);
    expect(failures).toHaveLength(1);
    expect(failures[0]?.detail).toBe("Disk full.");
    expect(failures[0]?.actions[0]).toEqual({ kind: "retry", job: 1 });
  });

  it("gives nothing for a success, an old failure or a stopped analysis", () => {
    const before = jobMarks([
      job(1, { state: "running" }),
      job(2, { state: "failed" }),
      job(3, { state: "running", kind: JOB_KINDS.analysis }),
    ]);
    const jobs = [
      job(1, { state: "succeeded" }),
      job(2, { state: "failed" }),
      job(3, { state: "failed", kind: JOB_KINDS.analysis }),
    ];
    expect(newFailures(before, jobs, [])).toEqual([]);
  });

  it("gives a job first seen failed, as bundled events can skip its running state (D203)", () => {
    expect(newFailures(jobMarks([]), [job(4, { state: "failed" })], [])).toHaveLength(1);
  });
});
