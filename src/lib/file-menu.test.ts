import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, QuickEditBlocker } from "@/bindings";
import { countSuffix, fileMenu, rowMenuTargets } from "./file-menu";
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
        quickEdit: { changed: blocker === null ? 1 : 0, blocker },
        tracks: [],
      },
    },
  };
}

/** The backend's view (D83): `running` files are in a remux, `quick` ones can be edited in place. */
function work(running: string[] = [], quick: string[] = []): Work {
  return workFrom({
    ...EMPTY_WORK_VIEW,
    files: running.map((path) => ({
      path,
      work: { state: "running", job: 1, kind: "remux", progress: 0.5, message: null },
    })),
    quickEditable: quick,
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
  it("offers each entry for the files it can act on", () => {
    const files = [ready("/a", 2, null), ready("/b", 0, "removed"), pending("/c")];
    const menu = fileMenu(files, work([], ["/a"]));
    expect(menu.single).toBeNull();
    expect(menu.count).toBe(3);
    expect(menu.remux).toEqual(["/a", "/b"]);
    expect(menu.quickEdit).toEqual(["/a"]);
    expect(menu.quickEditWhy).toBeNull();
    expect(menu.reanalyze).toEqual(["/a", "/b"]);
    expect(menu.revert).toEqual(["/a"]);
    expect(menu.addSubtitle).toBe(false);
    expect(menu.reveal).toBe(false);
  });

  it("leaves out a file in a remux and says why it cannot be edited in place", () => {
    const menu = fileMenu([ready("/a", 1, null)], work(["/a"]));
    expect(menu.single?.path).toBe("/a");
    expect(menu.remux).toEqual([]);
    expect(menu.revert).toEqual([]);
    expect(menu.addSubtitle).toBe(false);
    expect(menu.reveal).toBe(true);
    expect(menu.quickEditWhy).toBe("The file is being remuxed or edited.");
    expect(fileMenu([ready("/b", 0, "moved")], work()).quickEditWhy).toBe(
      "Tracks are reordered, which needs a remux.",
    );
  });
});

describe("countSuffix", () => {
  it("adds the count only for several files", () => {
    expect(countSuffix(1)).toBe("");
    expect(countSuffix(3)).toBe(" (3)");
  });
});
