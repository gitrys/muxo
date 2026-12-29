import { describe, expect, it } from "vitest";
import type { FileWork_Serialize, LibraryFile_Serialize } from "@/bindings";
import { EMPTY_WORK_VIEW, workFrom } from "./work";
import {
  remuxButtonText,
  remuxButtonTitle,
  remuxChoice,
  outputDirDialogStart,
  describeQuickEditStarted,
  describeRemuxStarted,
} from "./remux-jobs";

describe("remux start message", () => {
  it("says what was queued and what was skipped", () => {
    expect(describeRemuxStarted({ queued: 2, skipped: [] })).toBe("Remuxing 2 files.");
    expect(describeRemuxStarted({ queued: 1, skipped: [{ name: "b.mkv", reason: "not analysed yet" }] })).toBe(
      "Remuxing 1 file. 1 skipped: b.mkv (not analysed yet).",
    );
    expect(describeRemuxStarted({ queued: 0, skipped: [] })).toBe("No file is ready to remux.");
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

describe("remux button", () => {
  it("names what it takes: selection, season, series, all or ready (D126)", () => {
    expect(remuxButtonText(3, "selected")).toBe("Remux 3 selected");
    expect(remuxButtonText(8, "season")).toBe("Remux 8 in season");
    expect(remuxButtonText(20, "series")).toBe("Remux 20 in series");
    expect(remuxButtonText(26, "all")).toBe("Remux all 26 ready");
    expect(remuxButtonText(26, "ready")).toBe("Remux 26 ready");
    expect(remuxButtonText(0, "season")).toBe("Nothing to remux");
  });

  it("says how many of its files need review, never \"ready\" beside them (D221)", () => {
    expect(remuxButtonText(11, "all", 10)).toBe("Remux all 11 (10 to review)");
    expect(remuxButtonText(11, "ready", 10)).toBe("Remux 11 (10 to review)");
    expect(remuxButtonText(2, "selected", 1)).toBe("Remux 2 selected (1 to review)");
    expect(remuxButtonText(8, "season", 3)).toBe("Remux 8 in season (3 to review)");
  });
});

describe("what the remux button takes (D221)", () => {
  const file = (path: string, needsReview = false): LibraryFile_Serialize => ({
    path,
    name: path,
    status: { status: "pending" },
    series: null,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
    facts: { needsReview, tmdbUncertain: false, original: null, subtitles: [] },
  });
  const done: FileWork_Serialize = { state: "done", inPlace: false, record: null };
  const work = workFrom({
    ...EMPTY_WORK_VIEW,
    ready: ["b", "a"],
    files: ["c", "d", "e"].map((path) => ({ path, work: done })),
  });

  it("leaves done files of a selection out, so a second click does not write them again", () => {
    const selected = [file("a", true), file("b"), file("c"), file("d"), file("e")];
    const choice = remuxChoice(selected, work);
    expect(choice).toEqual({ paths: ["b", "a"], review: 1, left: { done: 3, busy: 0, notAnalysed: 0 } });
    expect(remuxButtonText(choice.paths.length, "selected", choice.review)).toBe("Remux 2 selected (1 to review)");
    expect(remuxButtonTitle(choice)).toBe(
      "1 of 2 needs review: see “Review” above the file list. Left out: 3 done. To write a done file again, right-click it and choose Remux.",
    );
  });

  it("takes nothing when all are done", () => {
    expect(remuxChoice([file("c"), file("d")], work).paths).toEqual([]);
  });

  it("counts files being written and files without an analysis apart", () => {
    const busy = workFrom({
      ...EMPTY_WORK_VIEW,
      ready: ["a"],
      files: [{ path: "b", work: { state: "running", job: 1, kind: "remux", progress: null, message: null } }],
    });
    const choice = remuxChoice([file("a"), file("b"), file("x", true)], busy);
    expect(choice).toEqual({ paths: ["a"], review: 0, left: { done: 0, busy: 1, notAnalysed: 1 } });
    expect(remuxButtonTitle(choice)).toBe("Left out: 1 being written, 1 not analysed.");
  });

  it("has nothing to add when it takes every file", () => {
    expect(remuxButtonTitle(remuxChoice([file("a")], work))).toBeUndefined();
    expect(remuxButtonTitle(remuxChoice([], work))).toBe("No file is ready to remux.");
  });
});
