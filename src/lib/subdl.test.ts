import { describe, expect, it } from "vitest";
import type { SubdlFile_Serialize, SubdlLanguageGroup_Serialize, SubdlSubtitle_Serialize } from "@/bindings";
import {
  EMPTY_FORM,
  episodeLabel,
  filterCounts,
  filterGroups,
  formOf,
  isHearingImpaired,
  languageCode,
  missingLabel,
  missingTitle,
  parseSearchText,
  queryOf,
  downloadBlocked,
  initialFlags,
  quotaLevel,
  quotaText,
  resultColumns,
  savedText,
  titleLine,
  withRequests,
} from "./subdl";

describe("results table (D73)", () => {
  const group = (subtitles: SubdlSubtitle_Serialize[]): SubdlLanguageGroup_Serialize => ({
    code: "EN",
    name: "English",
    subtitles,
  });

  it("shows Episode, FPS and Note only when a result has a value", () => {
    expect(resultColumns([group([subtitle()])], false)).toEqual({
      fit: false,
      episode: false,
      fps: false,
      note: false,
      actions: false,
    });
    const columns = resultColumns(
      [group([subtitle({ season: 1, episode: 2 })]), group([subtitle({ fps: "23.976", comment: "Synced" })])],
      true,
    );
    expect(columns).toEqual({ fit: true, episode: true, fps: true, note: true, actions: true });
  });

  it("takes a blank note for no note", () => {
    expect(resultColumns([group([subtitle({ comment: "  " })])], true).note).toBe(false);
  });

  it("keeps the columns of all results when a filter hides the rows that have the values", () => {
    const groups = [group([subtitle({ comment: "HI", hearingImpaired: true }), subtitle({ url: "/subtitle/2.zip" })])];
    const shown = filterGroups(groups, "nohi");
    expect(resultColumns(shown, false).note).toBe(false);
    expect(resultColumns(groups, false).note).toBe(true);
  });

  it("names the type and the count next to the title", () => {
    expect(titleLine("movie", 41)).toBe("Movie · 41 subtitles");
    expect(titleLine("tv", 1)).toBe("Series · 1 subtitle");
    expect(titleLine(null, 0)).toBe("0 subtitles");
  });
});

function subtitle(over: Partial<SubdlSubtitle_Serialize> = {}): SubdlSubtitle_Serialize {
  return {
    releaseName: "Film.2015.1080p",
    archiveName: "",
    url: "/subtitle/1.zip",
    language: "EN",
    languageName: "english",
    hearingImpaired: false,
    fullSeason: false,
    season: null,
    episode: null,
    episodeFrom: null,
    episodeEnd: null,
    fps: null,
    author: null,
    releases: [],
    comment: null,
    hints: { forced: null, hearingImpaired: null, noHi: null },
    fits: false,
    ...over,
  };
}

describe("the search field", () => {
  it("reads tmdb:ID and IMDb tt… as ids, anything else as a name", () => {
    expect(parseSearchText("tmdb:257211")).toEqual({ tmdbId: 257211 });
    expect(parseSearchText(" TMDB: 42 ")).toEqual({ tmdbId: 42 });
    expect(parseSearchText("TT2361509")).toEqual({ imdbId: "tt2361509" });
    expect(parseSearchText("tmdb:0")).toEqual({ title: "tmdb:0" });
    expect(parseSearchText("  The Intern ")).toEqual({ title: "The Intern" });
  });

  it("builds the query: no year with an id, season and episode only for series", () => {
    const languages = ["DE", "EN"];
    expect(queryOf({ ...EMPTY_FORM, text: "  " }, languages)).toBeNull();
    expect(queryOf({ text: "Inception", type: "movie", year: "2010", season: "1", episode: "2" }, languages)).toEqual({
      title: "Inception",
      tmdbId: null,
      imdbId: null,
      sdId: null,
      type: "movie",
      year: 2010,
      season: null,
      episode: null,
      languages,
    });
    const byId = queryOf({ text: "tmdb:1399", type: "tv", year: "2011", season: "1", episode: "2" }, []);
    expect(byId).toMatchObject({ title: null, tmdbId: 1399, year: null, season: 1, episode: 2 });
    const tooMany = Array.from({ length: 12 }, (_, i) => String.fromCharCode(65 + i).repeat(2));
    expect(queryOf({ ...EMPTY_FORM, text: "A" }, tooMany)?.languages).toHaveLength(10);
  });

  it("starts a listed file with the search the backend proposes", () => {
    const file: SubdlFile_Serialize = {
      path: "p",
      name: "Show.S01E02.mkv",
      label: "Show · S01E02",
      query: {
        title: null,
        sdId: null,
        tmdbId: 1399,
        imdbId: null,
        type: "tv",
        year: null,
        season: 1,
        episode: 2,
        languages: ["DE"],
      },
      searchText: "tmdb:1399",
      tmdbLabel: "Show (2011)",
      subtitleLanguages: [],
      missing: [],
    };
    expect(formOf(file)).toEqual({ text: "tmdb:1399", type: "tv", year: "", season: "1", episode: "2" });
  });

  it("takes two-letter languages only", () => {
    expect(languageCode(" fr ")).toBe("FR");
    expect(languageCode("fra")).toBeNull();
    expect(languageCode("f1")).toBeNull();
  });
});

describe("results", () => {
  const groups: SubdlLanguageGroup_Serialize[] = [
    {
      code: "DE",
      name: "German",
      subtitles: [
        subtitle({ url: "a", fits: true }),
        subtitle({ url: "b", hearingImpaired: true }),
        subtitle({ url: "c", hints: { forced: null, hearingImpaired: "release", noHi: null } }),
      ],
    },
    {
      code: "EN",
      name: "English",
      // SubDL says HI, the note says it was removed: without HI.
      subtitles: [subtitle({ url: "d", hearingImpaired: true, hints: { forced: null, hearingImpaired: null, noHi: "note" } })],
    },
  ];

  it("counts and filters, dropping groups left empty", () => {
    expect(filterCounts(groups)).toEqual({ all: 4, fits: 1, hi: 2, nohi: 2 });
    expect(filterGroups(groups, "fits").map((g) => g.subtitles.map((s) => s.url))).toEqual([["a"]]);
    expect(filterGroups(groups, "hi").map((g) => g.code)).toEqual(["DE"]);
    expect(filterGroups(groups, "nohi").map((g) => g.subtitles.map((s) => s.url))).toEqual([["a"], ["d"]]);
    expect(filterGroups(groups, "all")).toEqual(groups);
  });

  it("a hint that HI was removed wins over SubDL's HI flag", () => {
    expect(isHearingImpaired(subtitle({ hearingImpaired: true }))).toBe(true);
    expect(
      isHearingImpaired(subtitle({ hearingImpaired: true, hints: { forced: null, hearingImpaired: null, noHi: "release" } })),
    ).toBe(false);
  });

  it("labels episodes, packs and seasons", () => {
    expect(episodeLabel(subtitle())).toBeNull();
    expect(episodeLabel(subtitle({ season: 0, episode: 0 }))).toBeNull();
    expect(episodeLabel(subtitle({ season: 1, episode: 2 }))).toBe("S01E02");
    expect(episodeLabel(subtitle({ season: 1, fullSeason: true, episodeFrom: 1, episodeEnd: 10 }))).toBe("S01 · E01–E10");
    expect(episodeLabel(subtitle({ season: 2, fullSeason: true }))).toBe("Season 2");
  });

  it("says which wanted languages are missing in one pill", () => {
    expect(missingLabel([])).toBeNull();
    const missing = [
      { code: "EN", name: "English", onlyForced: false },
      { code: "DE", name: "German", onlyForced: true },
    ];
    expect(missingLabel(missing)).toBe("Missing: EN · DE only forced");
    expect(missingTitle(missing)).toBe("English: no subtitle · German: only forced subtitles");
  });
});

describe("download (D72)", () => {
  const saved = {
    path: "D:/Film.de.forced.srt",
    fileName: "Film.de.forced.srt",
    language: "de",
    forced: true,
    hearingImpaired: false,
    byFileName: false,
  };

  it("starts forced and HI from the hints", () => {
    expect(initialFlags(subtitle())).toEqual({ forced: false, hearingImpaired: false });
    expect(
      initialFlags(subtitle({ hearingImpaired: true, hints: { forced: "release", hearingImpaired: null, noHi: null } })),
    ).toEqual({ forced: true, hearingImpaired: true });
    // "HI removed" in the note wins over SubDL's flag.
    expect(
      initialFlags(subtitle({ hearingImpaired: true, hints: { forced: null, hearingImpaired: null, noHi: "note" } })),
    ).toEqual({ forced: false, hearingImpaired: false });
  });

  it("says why it cannot start", () => {
    expect(downloadBlocked(null, false)).toMatch(/API key/);
    expect(downloadBlocked(null, true)).toMatch(/Choose the file/);
  });

  it("tells what was saved and what the archive's name changed", () => {
    expect(savedText(saved, false, "Film.mkv")).toBe("Saved Film.de.forced.srt.");
    expect(savedText(saved, true, "Film.mkv")).toBe("Added Film.de.forced.srt to Film.mkv.");
    expect(savedText({ ...saved, byFileName: true }, true, "Film.mkv")).toBe(
      "Added Film.de.forced.srt to Film.mkv. Taken as forced, as its name in the archive says.",
    );
    expect(savedText({ ...saved, forced: false, byFileName: true }, false, "Film.mkv")).toMatch(/without forced and HI/);
  });

  it("shows the quota and warns from 90 % used", () => {
    const account = {
      resetAt: null,
      requests: { today: 12, limit: 2000, remaining: 1988 },
      downloads: { today: 3, limit: 50, remaining: 47 },
    };
    expect(quotaText(account)).toEqual({ text: "Requests 12 / 2,000 · Downloads 3 / 50", warn: false });
    expect(quotaLevel({ today: 1799, limit: 2000, remaining: 201 })).toBe("ok");
    expect(quotaLevel({ today: 1800, limit: 2000, remaining: 200 })).toBe("low");
    expect(quotaLevel({ today: 50, limit: 50, remaining: 0 })).toBe("empty");
    expect(quotaText({ ...account, downloads: { today: 50, limit: 50, remaining: 0 } }).warn).toBe(true);
    expect(quotaText({ ...account, resetAt: "2026-11-25T00:00:00Z" }).text).toMatch(/· resets /);
    // A search counts up without asking SubDL again; from the cache nothing.
    expect(withRequests(account, 3).requests).toEqual({ today: 15, limit: 2000, remaining: 1985 });
    expect(withRequests(account, 0)).toBe(account);
  });
});
