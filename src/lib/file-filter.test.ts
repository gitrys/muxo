import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, QuickEditBlocker } from "@/bindings";
import { filterCounts, matchesFilter } from "./file-filter";

type Options = {
  ready?: boolean;
  unknownLanguages?: number;
  blocker?: QuickEditBlocker | null;
  done?: boolean;
};

function file(path: string, { ready = true, unknownLanguages = 0, blocker = "moved", done = false }: Options = {}): LibraryFile_Serialize {
  return {
    path,
    name: path,
    status: ready
      ? {
          status: "ready",
          tracks: [],
          proposal: {
            profile: null,
            profileReason: "",
            originalLanguage: "en",
            originalLanguageReason: "",
            editCount: 0,
            warnings: [],
            unknownLanguages: Array.from({ length: unknownLanguages }, (_, i) => i),
            quickEdit: { changed: 1, blocker },
            tracks: [],
          },
        }
      : { status: "pending" },
    series: null,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: done ? { output: `${path}.out`, atMs: 1, warnings: null, inPlace: false } : null,
    tmdb: null,
    seriesTmdb: null,
  } as LibraryFile_Serialize;
}

const none = new Map();

describe("matchesFilter", () => {
  it("Review: a kept track without a language", () => {
    expect(matchesFilter(file("a", { unknownLanguages: 1 }), "review", none)).toBe(true);
    expect(matchesFilter(file("b"), "review", none)).toBe(false);
  });

  it("Ready: analysed, nothing to review, not done", () => {
    expect(matchesFilter(file("a"), "ready", none)).toBe(true);
    expect(matchesFilter(file("b", { unknownLanguages: 1 }), "ready", none)).toBe(false);
    expect(matchesFilter(file("c", { done: true }), "ready", none)).toBe(false);
    expect(matchesFilter(file("d", { ready: false }), "ready", none)).toBe(false);
  });

  it("In place: Quick-Edit can write the proposal", () => {
    expect(matchesFilter(file("a", { blocker: null }), "inplace", none)).toBe(true);
    expect(matchesFilter(file("b", { blocker: "removed" }), "inplace", none)).toBe(false);
    expect(matchesFilter(file("c", { blocker: "nothing" }), "inplace", none)).toBe(false);
  });

  it("All: every file", () => {
    expect(matchesFilter(file("a", { ready: false }), "all", none)).toBe(true);
  });
});

describe("filterCounts", () => {
  it("counts each chip before the chip applies", () => {
    const files = [
      file("a"),
      file("b", { unknownLanguages: 2 }),
      file("c", { blocker: null }),
      file("d", { ready: false }),
    ];
    expect(filterCounts(files, none)).toEqual({ all: 4, review: 1, ready: 2, inplace: 1 });
  });
});
