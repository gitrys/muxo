import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, Track_Serialize } from "@/bindings";
import { languageSource, sharedSetting } from "./original-language";

function file(path: string, tracks: Track_Serialize[] | null, originalLanguage: string | null = null): LibraryFile_Serialize {
  return {
    path,
    name: path,
    status:
      tracks === null
        ? { status: "pending" }
        : {
            status: "ready",
            tracks,
            proposal: {
              profile: null,
              profileIndex: null,
              profileReason: "",
              originalLanguage: null,
              originalLanguageReason: "",
              editCount: 0,
              warnings: [],
              unknownLanguages: [],
              quickEdit: { changed: 0, blocker: "nothing" },
              tracks: [],
            },
          },
    series: null,
    originalLanguage,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
  };
}

describe("sharedSetting", () => {
  it("returns the common value, null for all automatic, undefined when they differ", () => {
    expect(sharedSetting([file("a", null, "en"), file("b", null, "en")])).toBe("en");
    expect(sharedSetting([file("a", null), file("b", null)])).toBeNull();
    expect(sharedSetting([file("a", null, "en"), file("b", null)])).toBeUndefined();
  });
});

describe("languageSource", () => {
  const ready = (code: string | null, reason: string): LibraryFile_Serialize => {
    const f = file("a", []);
    if (f.status.status !== "ready") throw new Error("not ready");
    return { ...f, status: { ...f.status, proposal: { ...f.status.proposal, originalLanguage: code, originalLanguageReason: reason } } };
  };
  const tmdb = (uncertain: boolean, byHand = false) => ({
    found: { id: 1, type: "movie" as const, title: "Inception", year: 2010, originalLanguage: "en", uncertain },
    atMs: 0,
    byHand,
  });

  it("takes what the proposal uses and why, once the file is analysed", () => {
    expect(languageSource(ready("en", "TMDB: Inception (2010)"))).toEqual({
      code: "en",
      source: "TMDB: Inception (2010)",
      uncertain: false,
    });
  });

  it("marks an uncertain TMDB match that was not chosen by hand", () => {
    expect(languageSource({ ...ready("en", "x"), tmdb: tmdb(true) }).uncertain).toBe(true);
    expect(languageSource({ ...ready("en", "x"), tmdb: tmdb(true, true) }).uncertain).toBe(false);
  });

  it("before the analysis: by hand, then the series, then TMDB, else not known", () => {
    expect(languageSource(file("a", null, "ja"))).toEqual({ code: "ja", source: "set by you", uncertain: false });
    expect(languageSource({ ...file("a", null), seriesLanguage: "de" }).source).toBe("set by you for the series");
    expect(languageSource({ ...file("a", null), tmdb: tmdb(false) })).toEqual({
      code: "en",
      source: "TMDB: Inception (2010) · Movie",
      uncertain: false,
    });
    expect(languageSource(file("a", null))).toEqual({ code: null, source: "not known yet", uncertain: false });
  });
});
