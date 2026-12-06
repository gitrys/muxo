import { describe, expect, it, vi } from "vitest";
import type { Activity_Serialize, FileWork_Serialize, Job_Serialize, WorkView_Serialize } from "@/bindings";
import {
  type FileNames,
  type LastWrite,
  activities,
  analysisStoppedNotice,
  footerView,
  tmdbStoppedNotice,
  trackLastWrite,
} from "./activity";
import { EMPTY_WORK_VIEW } from "./work";

// What runs and what stopped is the backend's (D83, D84, `work.rs` tests); here only the words.
function view(extra: Partial<WorkView_Serialize> = {}): WorkView_Serialize {
  return { ...EMPTY_WORK_VIEW, ...extra };
}

function activity(kind: Activity_Serialize["kind"], extra: Partial<Activity_Serialize> = {}): Activity_Serialize {
  return { kind, count: 1, job: 1, queued: false, title: kind, message: null, progress: null, cancel: [1], ...extra };
}

describe("activities", () => {
  it("is empty while nothing runs", () => {
    expect(activities(view())).toEqual([]);
  });

  it("lists the backend's activities in its order; the remux batch has its own rows (D125)", () => {
    const batch = { ended: 0, total: 2, progress: 0.25, running: 6, runningMessage: "Muxing", active: [7, 6], ids: [7, 6] };
    const shown = activities(
      view({
        batch,
        activities: [
          activity("analysis", { job: 8, progress: 0.25, message: "Analysed 1 of 4 files", cancel: [8] }),
          activity("tmdb", { job: 9, queued: true, cancel: [9] }),
        ],
      }),
    );
    expect(shown.map((a) => a.key)).toEqual(["analysis", "tmdb"]);
    expect(shown[0]).toMatchObject({ label: "Analysis", detail: "Analysed 1 of 4 files", progress: 0.25, cancel: [8] });
    expect(shown[1]).toMatchObject({ label: "TMDB lookup", detail: "Waiting…", progress: null, cancel: [9] });
  });

  it("names saved subtitles and syncs by count, shown by the running one (D65, D68)", () => {
    const [saving, syncing] = activities(
      view({
        activities: [
          activity("subtitles", { count: 2, title: "Save subtitle track 3 of a.mkv", cancel: [5, 4] }),
          activity("sync", { count: 1, title: "Sync a.srt", message: "Syncing with alass… 40 %", progress: 0.4 }),
        ],
      }),
    );
    expect(saving).toEqual({
      key: "subtitles",
      label: "Saving 2 subtitles",
      detail: "Save subtitle track 3 of a.mkv",
      progress: null,
      cancel: [5, 4],
    });
    expect(syncing).toMatchObject({ label: "Syncing a subtitle", detail: "Syncing with alass… 40 %", progress: 0.4 });
  });

  it("shows silero being set up, also while it waits (D70)", () => {
    const [silero] = activities(view({ activities: [activity("silero", { queued: true })] }));
    expect(silero).toMatchObject({ key: "silero", label: "Setting up silero", detail: "Waiting…" });
  });

  it("names lining up and adding audio by count (D141)", () => {
    const [align, merge] = activities(
      view({
        activities: [
          activity("audioAlign", { title: "Line up dub.mkv with film.mkv", message: "Decoding the other track… 40 %", progress: 0.56 }),
          activity("audioMerge", { count: 2, title: "Add audio to film.mkv", queued: true, cancel: [3, 2] }),
        ],
      }),
    );
    expect(align).toMatchObject({ key: "audioAlign", label: "Lining up audio", detail: "Decoding the other track… 40 %", progress: 0.56 });
    expect(merge).toMatchObject({ key: "audioMerge", label: "Adding 2 audio tracks", detail: "Waiting…", cancel: [3, 2] });
  });

  it("names processing in the Subtitles tab and preparing sound in Audio sync (UI audit C1)", () => {
    const [processing, sound] = activities(
      view({
        activities: [
          activity("subtitleProcess", { count: 3, title: "Process a.srt", message: "Removing HI…", progress: 0, cancel: [7, 6, 5] }),
          activity("audioSound", { title: "Prepare the sound of film.mkv", queued: true }),
        ],
      }),
    );
    expect(processing).toEqual({
      key: "subtitleProcess",
      label: "Processing 3 subtitles",
      detail: "Removing HI…",
      progress: 0,
      cancel: [7, 6, 5],
    });
    expect(sound).toMatchObject({ key: "audioSound", label: "Preparing audio to hear", detail: "Waiting…" });
  });
});

describe("notices of stopped work", () => {
  it("tells about a stopped analysis that left files, with Retry for that job", () => {
    const retry = vi.fn();
    const stopped = view({
      analysisStopped: { job: 3, state: "failed", error: "mkvmerge is missing." },
      pending: 2,
    });
    const notice = analysisStoppedNotice(stopped, retry);
    expect(notice?.text).toBe("Analysis stopped: 2 files are not analysed. mkvmerge is missing.");
    notice?.action?.run();
    expect(retry).toHaveBeenCalledWith(3);
    expect(analysisStoppedNotice(view(), retry)).toBeNull();
  });

  it("gives each stopped job its own key, so a new failure shows again", () => {
    const of = (job: number) =>
      analysisStoppedNotice(view({ analysisStopped: { job, state: "cancelled", error: null }, pending: 1 }), () => {});
    expect(of(3)?.key).not.toBe(of(5)?.key);
  });

  it("tells about a stopped TMDB lookup with its reason", () => {
    const failed = tmdbStoppedNotice(
      view({ tmdbStopped: { job: 2, state: "failed", error: "The key was rejected." } }),
      () => {},
    );
    expect(failed?.text).toContain("The key was rejected.");
    expect(tmdbStoppedNotice(view(), () => {})).toBeNull();
  });
});

// The bottom bar's two rows (D125): which work they show, and what stays once it ended.
function job(id: number, subject: string, state: Job_Serialize["state"], extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id,
    kind: "remux-file",
    title: `Remux ${subject}`,
    subject,
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: id,
    updatedAt: id,
    ...extra,
  };
}

const FILES: FileNames = [
  { path: "D:/a.mkv", name: "a.mkv", remuxed: null },
  { path: "D:/b.mkv", name: "b.mkv", remuxed: { output: "E:/b.mkv", atMs: 1, warnings: null, differences: [], inPlace: false } },
  { path: "D:/c.mkv", name: "c.mkv", remuxed: null },
];

function working(path: string, work: FileWork_Serialize) {
  return { path, work };
}

describe("footerView", () => {
  it("says nothing runs when there is no work and no earlier result", () => {
    const shown = footerView(view(), [], FILES, null);
    expect(shown.job).toMatchObject({ text: "Nothing running", tone: "idle", value: 0, actions: [] });
    expect(shown.batch).toMatchObject({ text: "", tone: "idle", value: 0 });
    expect(shown.more).toEqual([]);
  });

  it("shows the running file in Job and the whole batch in Batch, with a failure counted", () => {
    const batch = { ended: 2, total: 5, progress: 0.52, running: 3, runningMessage: null, active: [5, 4, 3], ids: [5, 4, 3, 2, 1] };
    const shown = footerView(
      view({ batch, files: [working("D:/c.mkv", { state: "running", job: 3, kind: "remux", progress: 0.6, message: null })] }),
      [job(1, "D:/a.mkv", "succeeded"), job(2, "D:/b.mkv", "failed", { error: "disk full" }), job(3, "D:/c.mkv", "running")],
      FILES,
      null,
    );
    expect(shown.job).toEqual({
      value: 0.6,
      tone: "running",
      text: "Remuxing c.mkv",
      actions: [{ kind: "cancel", jobs: [3], label: "Cancel this file" }],
    });
    expect(shown.batch).toEqual({
      value: 0.52,
      tone: "running",
      text: "3 of 5 files · 1 failed",
      actions: [{ kind: "cancel", jobs: [5, 4, 3], label: "Cancel all" }],
    });
  });

  it("waits with an empty Job bar until the batch's first file runs", () => {
    const batch = { ended: 0, total: 2, progress: 0, running: null, runningMessage: null, active: [2, 1], ids: [2, 1] };
    const shown = footerView(view({ batch }), [job(1, "D:/a.mkv", "queued"), job(2, "D:/b.mkv", "queued")], FILES, null);
    expect(shown.job).toMatchObject({ text: "Waiting…", value: 0, actions: [] });
    expect(shown.batch.text).toBe("1 of 2 files");
  });

  it("keeps the other work behind +N while a remux runs", () => {
    const batch = { ended: 0, total: 1, progress: 0, running: null, runningMessage: null, active: [1], ids: [1] };
    const shown = footerView(view({ batch, activities: [activity("analysis", { job: 8, cancel: [8] })] }), [], FILES, null);
    expect(shown.more.map((a) => a.key)).toEqual(["analysis"]);
  });

  it("shows a running Quick-Edit without Cancel, a waiting one with it (D28)", () => {
    const running = footerView(
      view({ files: [working("D:/a.mkv", { state: "running", job: 4, kind: "quickEdit", progress: null, message: null })] }),
      [],
      FILES,
      null,
    );
    expect(running.job).toEqual({ value: null, tone: "running", text: "Editing a.mkv in place", actions: [] });
    const waiting = footerView(view({ files: [working("D:/a.mkv", { state: "waiting", job: 4, kind: "quickEdit" })] }), [], FILES, null);
    expect(waiting.job.actions).toEqual([{ kind: "cancel", jobs: [4], label: "Cancel this file" }]);
    expect(waiting.batch.text).toBe("");
  });

  it("gives other work the rows when nothing writes, with the rest behind +N", () => {
    const shown = footerView(
      view({
        activities: [
          activity("sync", { count: 3, job: 7, cancel: [9, 8, 7], message: "Syncing with alass… 40 %", progress: 0.4 }),
          activity("tmdb", { job: 10, cancel: [10] }),
        ],
      }),
      [],
      FILES,
      null,
    );
    expect(shown.job).toEqual({
      value: 0.4,
      tone: "running",
      text: "Syncing 3 subtitles · Syncing with alass… 40 %",
      actions: [{ kind: "cancel", jobs: [7], label: "Cancel Syncing 3 subtitles" }],
    });
    // The backend knows no total for these: the Batch bar stays empty instead of guessing.
    expect(shown.batch).toEqual({
      value: 0,
      tone: "idle",
      text: "3 jobs left",
      actions: [{ kind: "cancel", jobs: [9, 8, 7], label: "Cancel all" }],
    });
    expect(shown.more.map((a) => a.key)).toEqual(["tmdb"]);
  });

  it("keeps a finished batch's result: the target and Show in folder", () => {
    const last: LastWrite = { kind: "remux", ids: [2, 1], active: false };
    const shown = footerView(view(), [job(1, "D:/a.mkv", "succeeded"), job(2, "D:/b.mkv", "succeeded")], FILES, last);
    expect(shown.job).toEqual({
      value: 1,
      tone: "done",
      text: "Done · b.mkv → E:/b.mkv",
      actions: [{ kind: "reveal", path: "D:/b.mkv" }],
    });
    expect(shown.batch).toMatchObject({ value: 1, tone: "done", text: "2 of 2 files done" });
  });

  it("keeps the failure of a finished batch with Copy and Retry, and counts the rest", () => {
    const last: LastWrite = { kind: "remux", ids: [3, 2, 1], active: false };
    const shown = footerView(
      view(),
      [
        job(1, "D:/a.mkv", "succeeded"),
        job(2, "D:/b.mkv", "failed", { error: "There is not enough space on the disk.", progress: 0.63 }),
        job(3, "D:/c.mkv", "cancelled"),
      ],
      FILES,
      last,
    );
    expect(shown.job).toEqual({
      value: 0.63,
      tone: "failed",
      text: "Failed · b.mkv: There is not enough space on the disk.",
      actions: [
        { kind: "copy", text: "There is not enough space on the disk." },
        { kind: "retry", job: 2 },
      ],
    });
    expect(shown.batch).toMatchObject({ tone: "failed", text: "1 of 3 files done · 1 failed · 1 cancelled" });
  });

  it("shows a file that differs from the plan in amber, with the differences to copy (D131)", () => {
    const differences = ["Track 2 (audio): language should be de, the file has none.", "The file has 3 tracks, the plan 4."];
    const files: FileNames = [
      { path: "D:/a.mkv", name: "a.mkv", remuxed: { output: "E:/a.mkv", atMs: 1, warnings: null, differences, inPlace: false } },
      FILES[1],
    ];
    const last: LastWrite = { kind: "remux", ids: [2, 1], active: false };
    // b.mkv ended last and is as planned, but the one that differs is shown.
    const shown = footerView(view(), [job(1, "D:/a.mkv", "succeeded"), job(2, "D:/b.mkv", "succeeded")], files, last);
    expect(shown.job).toEqual({
      value: 1,
      tone: "warning",
      text: `Differs from the plan · a.mkv: ${differences.join(" ")}`,
      actions: [
        { kind: "copy", text: differences.join("\n") },
        { kind: "reveal", path: "D:/a.mkv" },
      ],
    });
    expect(shown.batch).toMatchObject({ tone: "warning", text: "2 of 2 files done · 1 differs from the plan" });
  });

  it("names an interrupted file as interrupted", () => {
    const last: LastWrite = { kind: "remux", ids: [1], active: false };
    const shown = footerView(view(), [job(1, "D:/a.mkv", "interrupted")], FILES, last);
    expect(shown.job.text).toBe("Interrupted · a.mkv: no reason given");
  });

  it("says a cancelled batch was cancelled, and an edit in place what it did", () => {
    const cancelled = footerView(view(), [job(1, "D:/a.mkv", "cancelled")], FILES, { kind: "remux", ids: [1], active: false });
    expect(cancelled.job).toMatchObject({ text: "Remux cancelled", tone: "idle" });
    expect(cancelled.batch).toMatchObject({ tone: "idle", value: 0 });
    const edited = footerView(view(), [job(4, "D:/a.mkv", "succeeded")], FILES, { kind: "quickEdit", ids: [4], active: false });
    expect(edited.job).toMatchObject({ text: "Done · a.mkv edited in place", actions: [{ kind: "reveal", path: "D:/a.mkv" }] });
  });

  it("lets running work take the rows from a kept result", () => {
    const last: LastWrite = { kind: "remux", ids: [1], active: false };
    const shown = footerView(view({ activities: [activity("analysis")] }), [job(1, "D:/a.mkv", "succeeded")], FILES, last);
    expect(shown.job.text).toBe("Analysis · Starting…");
  });

  it("shows nothing for a result whose jobs are gone", () => {
    const shown = footerView(view(), [], FILES, { kind: "remux", ids: [1], active: false });
    expect(shown.job.text).toBe("Nothing running");
  });
});

describe("trackLastWrite", () => {
  const batch = { ended: 0, total: 2, progress: 0, running: null, runningMessage: null, active: [2, 1], ids: [2, 1] };

  it("takes a running batch and keeps it, marked as ended, once the backend drops it", () => {
    const running = trackLastWrite(null, view({ batch }));
    expect(running).toEqual({ kind: "remux", ids: [2, 1], active: true });
    const ended = trackLastWrite(running, view());
    expect(ended).toEqual({ kind: "remux", ids: [2, 1], active: false });
    expect(trackLastWrite(ended, view())).toBe(ended);
  });

  it("returns the same object while nothing changes, so no render follows", () => {
    const running = trackLastWrite(null, view({ batch }));
    expect(trackLastWrite(running, view({ batch: { ...batch, progress: 0.5 } }))).toBe(running);
    expect(trackLastWrite(null, view())).toBeNull();
  });

  it("gathers Quick-Edits that overlap, and starts afresh after they ended", () => {
    const quick = (job: number) => working(`D:/${job}.mkv`, { state: "running", job, kind: "quickEdit", progress: null, message: null });
    const first = trackLastWrite(null, view({ files: [quick(4)] }));
    const both = trackLastWrite(first, view({ files: [quick(5)] }));
    expect(both).toEqual({ kind: "quickEdit", ids: [5, 4], active: true });
    const ended = trackLastWrite(both, view());
    expect(trackLastWrite(ended, view({ files: [quick(6)] }))).toEqual({ kind: "quickEdit", ids: [6], active: true });
  });

  it("does not count a remux of a file as a Quick-Edit", () => {
    const remux = working("D:/a.mkv", { state: "waiting", job: 3, kind: "remux" });
    expect(trackLastWrite(null, view({ files: [remux] }))).toBeNull();
  });
});
