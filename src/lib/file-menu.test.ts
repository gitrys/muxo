import { describe, expect, it } from "vitest";
import type { FileActions_Serialize, LibraryFile_Serialize, QuickEditBlocker } from "@/bindings";
import { countSuffix, fileMenu, removeFilesQuestion, rowMenuTargets } from "./file-menu";
import { EMPTY_WORK_VIEW, workFrom, type Work } from "./work";

function pending(path: string): LibraryFile_Serialize {
  return {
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
    facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [] },
  };
}

function ready(path: string, editCount: number, blocker: QuickEditBlocker | null): LibraryFile_Serialize {
  return {
    ...pending(path),
    status: {
      status: "ready",
      tracks: [],
      proposal: {
        profile: null,
        profileIndex: null,
        profileReason: "",
        originalLanguage: null,
        originalLanguageReason: "",
        editCount,
        warnings: [],
        unknownLanguages: [],
        maybeOriginal: [],
        quickEdit: { changed: blocker === null ? 1 : 0, blocker },
        tracks: [],
      },
    },
  };
}

/** What the backend allows each file (D84); `work.rs` tests decide which. */
function work(actions: Record<string, Partial<FileActions_Serialize>>): Work {
  const all: FileActions_Serialize = {
    remux: false,
    reanalyse: false,
    revert: false,
    addSubtitle: false,
    reveal: false,
    quickEdit: { reason: "notAnalysed" },
  };
  return workFrom({
    ...EMPTY_WORK_VIEW,
    actions: Object.entries(actions).map(([path, allowed]) => ({ path, actions: { ...all, ...allowed } })),
  });
}

describe("rowMenuTargets", () => {
  const selection = { ids: new Set(["/a", "/b"]), anchor: "/a" };

  it("acts on the selection when the row is part of it", () => {
    expect(rowMenuTargets(selection, "/b")).toEqual({ paths: ["/a", "/b"], select: false });
  });

  it("acts on the row alone and selects it otherwise", () => {
    expect(rowMenuTargets(selection, "/c")).toEqual({ paths: ["/c"], select: true });
    expect(rowMenuTargets({ ids: new Set(["/a"]), anchor: "/a" }, "/a")).toEqual({ paths: ["/a"], select: true });
  });
});

describe("fileMenu", () => {
  it("lists each entry with the files the backend allows it for", () => {
    const files = [ready("/a", 2, null), ready("/b", 0, "removed"), pending("/c")];
    const menu = fileMenu(
      files,
      work({
        "/a": { remux: true, reanalyse: true, revert: true, quickEdit: null },
        "/b": { remux: true, reanalyse: true, quickEdit: { reason: "blocked", blocker: "removed" } },
        "/c": { addSubtitle: true, reveal: true },
      }),
    );
    expect(menu.single).toBeNull();
    expect(menu.count).toBe(3);
    expect(menu.remux).toEqual(["/a", "/b"]);
    expect(menu.quickEdit).toEqual(["/a"]);
    expect(menu.quickEditWhy).toBeNull();
    expect(menu.reanalyze).toEqual(["/a", "/b"]);
    expect(menu.revert).toEqual(["/a"]);
    // Only for a single file.
    expect(menu.addSubtitle).toBe(false);
    expect(menu.reveal).toBe(false);
  });

  it("locks the original language while one of the files waits for or is in a remux (D27)", () => {
    const files = [ready("/a", 0, null), ready("/b", 0, null)];
    expect(fileMenu(files, work({})).originalLanguage).toBe(true);
    const busy = workFrom({
      ...EMPTY_WORK_VIEW,
      files: [{ path: "/b", work: { state: "waiting", job: 1, kind: "remux" } }],
    });
    expect(fileMenu(files, busy).originalLanguage).toBe(false);
    expect(fileMenu([ready("/a", 0, null)], busy).originalLanguage).toBe(true);
  });

  it("says why one file cannot be edited in place", () => {
    const why = (quickEdit: FileActions_Serialize["quickEdit"]) =>
      fileMenu([ready("/a", 0, null)], work({ "/a": { reveal: true, quickEdit } })).quickEditWhy;
    expect(why({ reason: "busy" })).toBe("The file is being remuxed, edited in place or given an audio track.");
    expect(why({ reason: "notAnalysed" })).toBe("The file is not analysed yet.");
    expect(why({ reason: "blocked", blocker: "moved" })).toBe("Tracks are reordered, which needs a remux.");
    const single = fileMenu([ready("/a", 0, null)], work({ "/a": { reveal: true, quickEdit: { reason: "busy" } } }));
    expect(single.reveal).toBe(true);
    expect(single.remux).toEqual([]);
    expect(fileMenu([ready("/a", 0, null), ready("/b", 0, null)], work({})).quickEditWhy).toBe(
      "None of these files can be edited in place.",
    );
  });
});

describe("countSuffix", () => {
  it("adds the count only for several files", () => {
    expect(countSuffix(1)).toBe("");
    expect(countSuffix(3)).toBe(" (3)");
  });
});

describe("removeFilesQuestion (D118)", () => {
  it("names one file, counts several, and says the files on disk stay", () => {
    const one = removeFilesQuestion(["Film.mkv"]);
    expect(one.title).toBe("Remove Film.mkv from the list?");
    expect(one.description).toContain("The file on disk stays");
    const many = removeFilesQuestion(["a.mkv", "b.mkv", "c.mkv"]);
    expect(many.title).toBe("Remove 3 files from the list?");
    expect(many.description).toContain("The files on disk stay");
  });
});
