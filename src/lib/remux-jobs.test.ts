import { describe, expect, it } from "vitest";
import type { Job_Serialize, JobState, LibraryFile_Serialize } from "@/bindings";
import {
  outputDirDialogStart,
  describeQuickEditStarted,
  describeRemuxFinished,
  describeRemuxStarted,
  needsReview,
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
  it("says what was queued and what was skipped", () => {
    expect(describeQuickEditStarted({ queued: 1, skipped: [] })).toBe("Editing 1 file in place.");
    expect(
      describeQuickEditStarted({ queued: 0, skipped: [{ name: "b.mkv", reason: "tracks are removed, which needs a remux" }] }),
    ).toBe("1 skipped: b.mkv (tracks are removed, which needs a remux).");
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
