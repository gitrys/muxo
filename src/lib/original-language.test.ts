import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, Track_Serialize } from "@/bindings";
import { choicesForFile, choicesForFiles, sharedSetting } from "./original-language";

function audio(id: number, languageIetf: string | null, language: string | null = null): Track_Serialize {
  return {
    id,
    kind: "audio",
    codec: "AC-3",
    language,
    languageIetf,
    name: null,
    channels: 2,
    flags: {
      default: false,
      forced: false,
      enabled: true,
      hearingImpaired: false,
      visualImpaired: false,
      commentary: false,
      original: false,
    },
    cues: null,
    cuesEstimated: false,
    number: null,
    external: null,
  };
}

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
    editNotice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
  };
}

describe("choicesForFile", () => {
  it("offers the audio languages first, then en and de, each once", () => {
    const f = file("a", [audio(1, "fr"), audio(2, "en"), audio(3, "fr"), audio(4, "und")]);
    expect(choicesForFile(f)).toEqual(["fr", "en", "de"]);
  });

  it("falls back to the legacy code and offers only the common ones before the analysis", () => {
    expect(choicesForFile(file("a", [audio(1, null, "jpn")]))).toEqual(["jpn", "en", "de"]);
    expect(choicesForFile(file("b", null))).toEqual(["en", "de"]);
  });
});

describe("choicesForFiles", () => {
  it("offers the audio languages every analysed file has", () => {
    const files = [
      file("a", [audio(1, "ja"), audio(2, "en")]),
      file("b", [audio(1, "JA"), audio(2, "fr")]),
      file("c", null),
    ];
    expect(choicesForFiles(files)).toEqual(["ja", "en", "de"]);
  });
});

describe("sharedSetting", () => {
  it("returns the common value, null for all automatic, undefined when they differ", () => {
    expect(sharedSetting([file("a", null, "en"), file("b", null, "en")])).toBe("en");
    expect(sharedSetting([file("a", null), file("b", null)])).toBeNull();
    expect(sharedSetting([file("a", null, "en"), file("b", null)])).toBeUndefined();
  });
});
