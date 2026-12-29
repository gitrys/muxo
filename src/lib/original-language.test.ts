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
              maybeOriginal: [],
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
    facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [] },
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
  // Where the language comes from is the backend's (D84, `facts.rs` tests); here only how it reads.
  const withOriginal = (original: LibraryFile_Serialize["facts"]["original"]): LibraryFile_Serialize => {
    const f = file("a", null);
    return { ...f, facts: { ...f.facts, original } };
  };

  it("shows what the backend says", () => {
    expect(languageSource(withOriginal({ code: "en", reason: "TMDB: Inception (2010)", uncertain: true }))).toEqual({
      code: "en",
      source: "TMDB: Inception (2010)",
      uncertain: true,
    });
  });

  it("says not known yet when nothing gives one", () => {
    expect(languageSource(withOriginal(null))).toEqual({ code: null, source: "not known yet", uncertain: false });
  });
});
