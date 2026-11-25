import { describe, expect, it } from "vitest";
import { JOB_KINDS, type Job_Serialize, type JobState, type LibraryFile_Serialize } from "@/bindings";
import {
  outputDirDialogStart,
  describeQuickEditStarted,
  describeRemuxFinished,
  describeRemuxStarted,
  isDone,
  isRemuxing,
  latestRemuxJobs,
  needsReview,
  quickEditable,
  remuxBatch,
  remuxOf,
  writingJobs,
} from "./remux-jobs";

function job(id: number, subject: string, state: JobState, extra: Partial<Job_Serialize> = {}): Job_Serialize {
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

function file(path: string, remuxed: LibraryFile_Serialize["remuxed"] = null): LibraryFile_Serialize {
  return {
    path,
    name: path,
    status: { status: "pending" },
    series: null,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
  };
}

const done = { output: "out/a.mkv", atMs: 1, warnings: null, inPlace: false };

describe("remux state of a file", () => {
  it("takes the newest remux job of each file", () => {
    // Newest first, as the backend sends them.
    const jobs = [job(3, "a", "running"), job(2, "b", "failed"), job(1, "a", "succeeded")];
    jobs.push({ ...job(0, "a", "running"), kind: "analyze-files" });
    const latest = latestRemuxJobs(jobs);
    expect(latest.get("a")?.id).toBe(3);
    expect(latest.get("b")?.id).toBe(2);
    expect(latest.size).toBe(2);
  });

  it("puts an active job first, then the record, then a failure", () => {
    expect(remuxOf(file("a", done), job(1, "a", "queued"))?.kind).toBe("waiting");
    expect(remuxOf(file("a", done), job(1, "a", "running"))?.kind).toBe("running");
    expect(remuxOf(file("a", done), job(1, "a", "succeeded"))?.kind).toBe("done");
    expect(remuxOf(file("a"), job(1, "a", "failed"))?.kind).toBe("failed");
    expect(remuxOf(file("a"), job(1, "a", "interrupted"))?.kind).toBe("failed");
    expect(remuxOf(file("a"), job(1, "a", "cancelled"))).toBeNull();
    // Remuxed, then changed by hand: the record is gone and the old job no longer counts.
    expect(remuxOf(file("a"), job(1, "a", "succeeded"))).toBeNull();
    expect(isRemuxing(remuxOf(file("a"), job(1, "a", "queued")))).toBe(true);
    expect(isRemuxing(remuxOf(file("a", done), undefined))).toBe(false);
  });
});

describe("remux batch", () => {
  it("counts the jobs since the oldest active one", () => {
    const jobs = [
      job(5, "c", "queued"),
      job(4, "b", "running", { progress: 0.5 }),
      job(3, "a", "succeeded"),
      job(1, "old", "succeeded"),
    ];
    // Job 3 ended inside the batch only if it was added after the oldest active job (4).
    const batch = remuxBatch(jobs);
    expect(batch?.total).toBe(2);
    expect(batch?.ended).toBe(0);
    expect(batch?.progress).toBe(0.25);
    expect(batch?.running?.id).toBe(4);
    expect(batch?.active).toEqual([5, 4]);
    expect(batch?.ids).toEqual([5, 4]);

    const later = remuxBatch([job(6, "d", "running", { progress: 0 }), job(5, "c", "succeeded", { createdAt: 6 })]);
    expect(later?.total).toBe(2);
    expect(later?.ended).toBe(1);
    expect(remuxBatch([job(1, "a", "succeeded")])).toBeNull();
  });
});

describe("remux start message", () => {
  it("says what was queued and what was skipped", () => {
    expect(describeRemuxStarted({ queued: 2, skipped: [] })).toBe("Remuxing 2 files.");
    expect(describeRemuxStarted({ queued: 1, skipped: [{ name: "b.mkv", reason: "not analysed yet" }] })).toBe(
      "Remuxing 1 file. 1 skipped: b.mkv (not analysed yet).",
    );
    expect(describeRemuxStarted({ queued: 0, skipped: [] })).toBe("No file is ready to remux.");
  });
});

function ready(
  path: string,
  unknownLanguages: number[],
  blocker: "removed" | "moved" | "nothing" | null = "nothing",
): LibraryFile_Serialize {
  return {
    ...file(path),
    status: {
      status: "ready",
      tracks: [],
      proposal: {
        profile: null,
        profileIndex: null,
        profileReason: "",
        originalLanguage: null,
        originalLanguageReason: "",
        editCount: 0,
        warnings: [],
        unknownLanguages,
        quickEdit: { changed: blocker === null ? 1 : 0, blocker },
        tracks: [],
      },
    },
  };
}

describe("done and review", () => {
  it("counts a file as done only while it is not in a remux again", () => {
    expect(isDone(file("a", done), job(1, "a", "succeeded"))).toBe(true);
    expect(isDone(file("a", done), undefined)).toBe(true);
    expect(isDone(file("a", done), job(2, "a", "running"))).toBe(false);
    expect(isDone(file("a"), job(1, "a", "succeeded"))).toBe(false);
  });

  it("asks for a review when a kept track has no language", () => {
    expect(needsReview(ready("a", [3]))).toBe(true);
    expect(needsReview(ready("a", []))).toBe(false);
    expect(needsReview(file("a"))).toBe(false);
  });

  it("asks for a review of an uncertain TMDB match, unless chosen by hand", () => {
    const found = (uncertain: boolean, byHand: boolean) => ({
      found: { id: 1, type: "movie" as const, title: "The Intern", year: 2015, originalLanguage: "en", uncertain },
      atMs: 0,
      byHand,
    });
    expect(needsReview({ ...ready("a", []), tmdb: found(true, false) })).toBe(true);
    expect(needsReview({ ...ready("a", []), tmdb: found(false, false) })).toBe(false);
    expect(needsReview({ ...ready("a", []), tmdb: found(true, true) })).toBe(false);
    // An episode goes by its series' match.
    const episode = { ...ready("e", []), series: { name: "Dark", key: "dark", season: 1, episode: 1, lastEpisode: null } };
    expect(needsReview({ ...episode, tmdb: found(true, false) })).toBe(false);
    expect(needsReview({ ...episode, seriesTmdb: found(true, false) })).toBe(true);
  });
});

describe("remux end message", () => {
  const files = [file("D:/m/a.mkv", done), file("D:/m/b.mkv", { ...done, warnings: "cut at 1:00" }), file("D:/m/c.mkv")];

  it("says where all files went", () => {
    const ended = [job(1, "D:/m/a.mkv", "succeeded"), job(2, "D:/m/c.mkv", "succeeded")];
    expect(describeRemuxFinished(ended, files, "D:/out")).toEqual({
      text: "Remuxed 2 files to D:/out.",
      warning: false,
      wrote: true,
    });
  });

  it("names failures with the reason, warnings and cancelled files", () => {
    const ended = [
      job(1, "D:/m/a.mkv", "succeeded"),
      job(2, "D:/m/b.mkv", "succeeded"),
      job(3, "D:/m/c.mkv", "failed", { error: "disk full" }),
      job(4, "D:/m/d.mkv", "cancelled"),
    ];
    expect(describeRemuxFinished(ended, files, "D:/out")).toEqual({
      text: "Remuxed 2 of 4 files to D:/out. Failed: D:/m/c.mkv (disk full). With warnings: D:/m/b.mkv. Cancelled: 1.",
      warning: true,
      wrote: true,
    });
  });

  it("says when everything was cancelled", () => {
    expect(describeRemuxFinished([job(1, "D:/m/a.mkv", "cancelled")], files, "D:/out")).toEqual({
      text: "Remux cancelled.",
      warning: false,
      wrote: false,
    });
  });
});

describe("quick edit", () => {
  it("counts Quick-Edit jobs as the file's newest write", () => {
    const jobs = [{ ...job(2, "a", "running"), kind: "quick-edit-file" }, job(1, "a", "succeeded")];
    expect(latestRemuxJobs(jobs).get("a")?.kind).toBe("quick-edit-file");
  });

  it("offers only analysed, possible files that are not busy", () => {
    const files = [ready("a", [], null), ready("b", [], "removed"), ready("c", [], null), file("d")];
    const busy = new Map([["c", { ...job(3, "c", "queued"), kind: "quick-edit-file" }]]);
    expect(quickEditable(files, busy).map((f) => f.path)).toEqual(["a"]);
  });

  it("says what was queued and what was skipped", () => {
    expect(describeQuickEditStarted({ queued: 1, skipped: [] })).toBe("Editing 1 file in place.");
    expect(
      describeQuickEditStarted({ queued: 0, skipped: [{ name: "b.mkv", reason: "tracks are removed, which needs a remux" }] }),
    ).toBe("1 skipped: b.mkv (tracks are removed, which needs a remux).");
  });
});

describe("writing jobs", () => {
  it("counts queued and running remux and Quick-Edit jobs, nothing else", () => {
    const jobs = [
      job(1, "/a.mkv", "running"),
      job(2, "/b.mkv", "queued", { kind: JOB_KINDS.quickEdit }),
      job(3, "/c.mkv", "succeeded"),
      job(4, "/d.mkv", "running", { kind: JOB_KINDS.analysis }),
    ];
    expect(writingJobs(jobs)).toBe(2);
    expect(writingJobs([])).toBe(0);
  });
});

describe("output folder dialog", () => {
  it("starts in the output folder, else next to the file", () => {
    expect(outputDirDialogStart("E:\\out", "D:\\films\\a.mkv")).toBe("E:\\out");
    expect(outputDirDialogStart(null, "D:\\films\\a.mkv")).toBe("D:\\films");
    expect(outputDirDialogStart(null, "D:\\a.mkv")).toBe("D:\\");
    expect(outputDirDialogStart(null, "/home/me/films/a.mkv")).toBe("/home/me/films");
    expect(outputDirDialogStart(null, "a.mkv")).toBeUndefined();
    expect(outputDirDialogStart(null, null)).toBeUndefined();
  });
});
