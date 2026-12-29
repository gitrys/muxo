import { describe, expect, it } from "vitest";
import type {
  SubdlFile_Serialize,
  SubdlLanguageGroup_Serialize,
  SubdlResult_Serialize,
  SubdlSubtitle_Serialize,
} from "@/bindings";
import {
  listedForSearch,
  sevenZipUsable,
  namesOf,
  wantsJapanese,
  EMPTY_FORM,
  episodeLabel,
  filterCounts,
  filterGroups,
  formOf,
  hintSourceText,
  languageCode,
  missingLabel,
  missingTitle,
  mergeResults,
  noResultsNote,
  parseSearchText,
  queryOf,
  actionsBlocked,
  bestCandidates,
  coverText,
  downloadBlocked,
  downloadsText,
  episodeChoices,
  initialFlags,
  quotaBlocked,
  quotaLevel,
  quotaText,
  resultColumns,
  openSubtitlesDownloads,
  openSubtitlesQuotaText,
  sourceName,
  packSummary,
  packTakes,
  savedText,
  seasonSearch,
  targetFile,
  titleLine,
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
      listed: false,
      fps: false,
      note: false,
      actions: false,
      source: false,
    });
    const columns = resultColumns(
      [group([subtitle({ season: 1, episode: 2 })]), group([subtitle({ fps: "23.976", comment: "Synced" })])],
      true,
    );
    expect(columns).toEqual({ fit: true, episode: true, listed: false, fps: true, note: true, actions: true, source: false });
  });

  it("shows the service of each result only in a list from both (D190)", () => {
    const os = subtitle({ url: "opensubtitles:7", source: "openSubtitles" });
    expect(resultColumns([group([subtitle(), os])], true).source).toBe(true);
    expect(resultColumns([group([os])], true).source).toBe(false);
  });

  it("takes a blank note for no note", () => {
    expect(resultColumns([group([subtitle({ comment: "  " })])], true).note).toBe(false);
  });

  it("keeps the columns of all results when a filter hides the rows that have the values", () => {
    const groups = [group([subtitle({ comment: "HI", hearingImpaired: true, suggested: HI }), subtitle({ url: "/subtitle/2.zip" })])];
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

const HI = { forced: false, hearingImpaired: true } as const;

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
    suggested: { forced: false, hearingImpaired: false },
    fits: false,
    covers: [],
    fitsPaths: [],
    source: "subdl",
    fileId: null,
    foreignPartsOnly: false,
    moviehashMatch: false,
    machineTranslated: false,
    downloadCount: null,
    ...over,
  };
}

describe("OpenSubtitles results (D187)", () => {
  it("names the service and where a hint comes from", () => {
    expect(sourceName("subdl")).toBe("SubDL");
    expect(sourceName("openSubtitles")).toBe("OpenSubtitles");
    expect(hintSourceText("file")).toBe("SubDL’s archive name");
    expect(hintSourceText("file", "openSubtitles")).toBe("the file name on OpenSubtitles");
    expect(hintSourceText("note", "openSubtitles")).toBe("the uploader’s note");
  });

  it("names the service whose key is missing", () => {
    expect(downloadBlocked(null, false, null, "OpenSubtitles")).toBe("Add your OpenSubtitles API key in Settings first");
    expect(actionsBlocked(null, false, ["a", "b"], "OpenSubtitles").add).toBe(
      "Add your OpenSubtitles API key in Settings first",
    );
  });

  it("says the downloads left, with or without an account", () => {
    const quota = { remaining: 17, allowed: 20, resetAt: null, username: "me", vip: false };
    expect(openSubtitlesQuotaText(quota)).toEqual({ text: "Downloads left today 17 / 20 · account me", warn: false });
    expect(openSubtitlesQuotaText({ ...quota, remaining: 1 }).warn).toBe(true);
    expect(openSubtitlesQuotaText({ ...quota, remaining: 0, allowed: null, username: null })).toEqual({
      text: "Downloads left today 0 · without an account",
      warn: true,
    });
    expect(openSubtitlesQuotaText({ ...quota, remaining: null, vip: true }).text).toBe("account me (VIP)");
    expect(openSubtitlesDownloads(quota)).toEqual({ today: 3, limit: 20, remaining: 17 });
    expect(openSubtitlesDownloads({ ...quota, allowed: null })).toEqual({ today: 0, limit: 17, remaining: 17 });
    expect(openSubtitlesDownloads({ ...quota, remaining: null })).toBeNull();
    expect(openSubtitlesDownloads(null)).toBeNull();
  });
});

describe("one list from both services (D190)", () => {
  const lang = (code: string, name: string, subtitles: SubdlSubtitle_Serialize[]): SubdlLanguageGroup_Serialize => ({
    code,
    name,
    subtitles,
  });
  const answer = (over: Partial<SubdlResult_Serialize>): SubdlResult_Serialize => ({
    source: "subdl",
    titles: [],
    groups: [],
    count: 0,
    totalPages: 1,
    pagesLoaded: 1,
    partial: null,
    cachedAtMs: null,
    note: null,
    requestsUsed: 0,
    account: null,
    ...over,
  });

  it("names the searched languages without a result (D225)", () => {
    const names: Record<string, string> = { DE: "German", FR: "French", ES: "Spanish" };
    const note = (over: Partial<SubdlResult_Serialize>, languages: string[]) =>
      noResultsNote(answer({ groups: [lang("EN", "English", []), lang("PT-BR", "Portuguese (BR)", [])], count: 2, ...over }), languages, (c) => names[c] ?? c);
    expect(note({}, ["EN", "DE"])).toBe("No results in German.");
    expect(note({}, ["DE", "EN", "FR", "ES"])).toBe("No results in German, French or Spanish.");
    expect(note({ pagesLoaded: 3, totalPages: 7 }, ["DE"])).toBe("No results in German so far: 3 of 7 pages are loaded.");
    // OpenSubtitles answers PT-BR for PT; any language; nothing found at all.
    expect([note({}, ["EN", "PT"]), note({}, []), note({ groups: [], count: 0 }, ["DE"])]).toEqual([null, null, null]);
  });

  it("puts each language together in the chosen order, results that fit first", () => {
    const subdlEn = subtitle({ url: "/s/en.zip" });
    const subdlFr = subtitle({ url: "/s/fr.zip", language: "FR" });
    const osEn = subtitle({ url: "opensubtitles:1", source: "openSubtitles", fits: true });
    const osPt = subtitle({ url: "opensubtitles:2", source: "openSubtitles", language: "PT-BR" });
    const merged = mergeResults(
      [
        answer({ groups: [lang("EN", "English", [subdlEn]), lang("FR", "French", [subdlFr])], count: 2, requestsUsed: 1 }),
        answer({
          source: "openSubtitles",
          groups: [lang("PT-BR", "Portuguese (BR)", [osPt]), lang("EN", "English", [osEn])],
          count: 2,
          totalPages: 3,
        }),
      ],
      ["en", "pt"],
    );
    expect(merged.groups.map((g) => g.code)).toEqual(["EN", "PT-BR", "FR"]);
    expect(merged.groups[0].subtitles.map((s) => s.url)).toEqual(["opensubtitles:1", "/s/en.zip"]);
    expect(merged.count).toBe(4);
    expect(merged.totalPages).toBe(4);
    expect(merged.pagesLoaded).toBe(2);
    expect(merged.requestsUsed).toBe(1);
  });

  it("names the service of a note and counts as cached only when both were", () => {
    const merged = mergeResults(
      [
        answer({ note: "Searched by name", cachedAtMs: 2000 }),
        answer({ source: "openSubtitles", partial: "Page 2 failed", cachedAtMs: null }),
      ],
      [],
    );
    expect(merged.note).toBe("SubDL: Searched by name");
    expect(merged.partial).toBe("OpenSubtitles: Page 2 failed");
    expect(merged.cachedAtMs).toBeNull();
    expect(mergeResults([answer({ cachedAtMs: 2000 }), answer({ source: "openSubtitles", cachedAtMs: 1000 })], []).cachedAtMs).toBe(
      1000,
    );
  });
});

describe("several services in one list (D196, D199)", () => {
  it("names the services in menu order", () => {
    expect(namesOf(["jimaku"])).toBe("Jimaku");
    expect(namesOf(["openSubtitles", "subdl"])).toBe("SubDL and OpenSubtitles");
    expect(namesOf(["jimaku", "subdl", "subSource"])).toBe("SubDL, SubSource and Jimaku");
  });

  it("asks Jimaku only for Japanese or any language", () => {
    expect(wantsJapanese(["EN", "ja"])).toBe(true);
    expect(wantsJapanese([])).toBe(true);
    expect(wantsJapanese(["DE", "EN"])).toBe(false);
  });
});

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
        subtitle({ url: "b", hearingImpaired: true, suggested: HI }),
        subtitle({ url: "c", hints: { forced: null, hearingImpaired: "release", noHi: null }, suggested: HI }),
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
      { code: "EN", name: "English", onlyForced: false, sdh: false },
      { code: "DE", name: "German", onlyForced: true, sdh: false },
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

  // How flags and hints combine is the backend's rule (D89, tested in subdl/hints.rs).
  it("starts forced and HI as the backend suggests", () => {
    expect(initialFlags(subtitle())).toEqual({ forced: false, hearingImpaired: false });
    expect(initialFlags(subtitle({ suggested: { forced: true, hearingImpaired: true } }))).toEqual({
      forced: true,
      hearingImpaired: true,
    });
  });

  it("says why it cannot start", () => {
    expect(downloadBlocked(null, false)).toMatch(/API key/);
    expect(downloadBlocked(null, true)).toMatch(/Choose the file/);
  });

  describe("in a search for a season (D169)", () => {
    const episode = (n: number): SubdlFile_Serialize => ({
      path: `/tv/S01E0${n}.mkv`,
      name: `Show.S01E0${n}.mkv`,
      label: `Show · S01E0${n}`,
      query: {
        title: null,
        sdId: null,
        tmdbId: 1399,
        imdbId: null,
        type: "tv",
        year: null,
        season: 1,
        episode: n,
        languages: n === 1 ? ["DE"] : ["DE", "EN"],
      },
      searchText: "tmdb:1399",
      tmdbLabel: null,
      subtitleLanguages: [],
      missing: [],
    });
    const files = new Map([1, 2].map((n) => [episode(n).path, episode(n)]));

    it("searches the whole season with the languages of all its episodes", () => {
      const search = seasonSearch([episode(1), episode(2)]);
      expect(search?.form).toEqual({ text: "tmdb:1399", type: "tv", year: "", season: "1", episode: "" });
      expect(search?.query).toMatchObject({ tmdbId: 1399, season: 1, episode: null, languages: ["DE", "EN"] });
      expect(seasonSearch([])).toBeNull();
    });

    it("adds a result to the one listed episode it covers, and says why not otherwise", () => {
      const one = subtitle({ covers: ["/tv/S01E02.mkv"] });
      const pack = subtitle({ covers: ["/tv/S01E01.mkv", "/tv/S01E02.mkv"] });
      const none = subtitle();
      expect(targetFile(one, null, true, files)?.name).toBe("Show.S01E02.mkv");
      expect(targetFile(pack, null, true, files)).toBeNull();
      expect(targetFile(one, episode(1), false, files)?.name).toBe("Show.S01E01.mkv");
      expect(downloadBlocked(targetFile(one, null, true, files), true, one.covers)).toBeNull();
      expect(downloadBlocked(null, true, pack.covers)).toMatch(/covers 2 listed episodes/);
      // A pack is added to its episodes through the dialog; exporting it waits for one episode.
      expect(actionsBlocked(null, true, pack.covers).add).toBeNull();
      expect(actionsBlocked(null, true, pack.covers).export).toMatch(/covers 2 listed episodes/);
      expect(actionsBlocked(null, false, pack.covers).add).toMatch(/API key/);
      expect(actionsBlocked(null, true, none.covers).add).toMatch(/none of the listed episodes/);
      const single = actionsBlocked(targetFile(one, null, true, files), true, one.covers);
      expect(single).toEqual({ add: null, export: null });
      expect(downloadBlocked(null, true, none.covers)).toMatch(/none of the listed episodes/);
      expect(downloadBlocked(null, false, pack.covers)).toMatch(/API key/);
      expect([coverText(one), coverText(pack), coverText(none)]).toEqual(["1 listed", "2 listed", "not listed"]);
    });

    it("takes a pack's subtitles per episode as the dialog assigned them", () => {
      expect(
        packTakes([
          { path: "/tv/S01E01.mkv", files: ["a/E01.srt", "a/E01.sdh.srt"] },
          { path: "/tv/S01E02.mkv", files: ["a/E02.srt"] },
        ]),
      ).toEqual([
        { path: "/tv/S01E01.mkv", entry: "a/E01.srt" },
        { path: "/tv/S01E01.mkv", entry: "a/E01.sdh.srt" },
        { path: "/tv/S01E02.mkv", entry: "a/E02.srt" },
      ]);
    });

    it("tells in one toast what the pack gave, what was left out and where it stopped", () => {
      const title = "Show · Season 1";
      expect(packSummary(title, ["/1", "/1", "/2"], [], null)).toEqual({
        text: "Added 3 subtitles to 2 episodes of Show · Season 1.",
        tone: "info",
      });
      expect(packSummary(title, ["/1"], [{ episode: "S01E02", message: "It is being remuxed." }], null)).toEqual({
        text: "Added 1 subtitle to 1 episode of Show · Season 1. Left out: S01E02 (It is being remuxed).",
        tone: "warning",
      });
      expect(packSummary(title, [], [], { done: 0, total: 4 })).toEqual({
        text: "No subtitle was added to Show · Season 1. Stopped after 0 of 4.",
        tone: "warning",
      });
    });

    it("groups the episodes left out for the same reason and names those that wait for a choice", () => {
      const limit = "SubDL's download limit is reached. Try again tomorrow.";
      const summary = packSummary(
        "Show · Season 1",
        ["/1"],
        [
          { episode: "S01E05", message: limit },
          { episode: "S01E06", message: limit },
          { episode: "S01E03", message: "It is being remuxed." },
        ],
        null,
        ["S01E04"],
      );
      expect(summary.text).toBe(
        "Added 1 subtitle to 1 episode of Show · Season 1. Left out: S01E05, S01E06 (SubDL's download limit is reached. Try again tomorrow); S01E03 (It is being remuxed). Choose the subtitle in the details for S01E04.",
      );
      expect(summary.tone).toBe("warning");
      expect(packSummary("T", ["/1"], [], null, ["S01E02"]).tone).toBe("warning");
    });

    describe("the best result per episode", () => {
      const e1 = "/tv/S01E01.mkv";
      const plain = subtitle({ url: "/plain.zip", covers: [e1] });
      const hi = subtitle({ url: "/hi.zip", covers: [e1], suggested: { forced: false, hearingImpaired: true } });
      const forced = subtitle({ url: "/forced.zip", covers: [e1], suggested: { forced: true, hearingImpaired: false } });
      const same = subtitle({ url: "/same.zip", covers: [e1], fitsPaths: [e1], suggested: HI });
      const other = subtitle({ url: "/e2.zip", covers: ["/tv/S01E02.mkv"] });
      const pack = subtitle({ url: "/pack.zip", covers: [e1, "/tv/S01E02.mkv"] });
      const all = [forced, hi, plain, other, pack, same];
      const urls = (list: SubdlSubtitle_Serialize[]) => list.map((s) => s.url);

      it("takes the same release first, a forced one last, HI as the rules want", () => {
        expect(urls(bestCandidates(all, e1, false))).toEqual(["/same.zip", "/plain.zip", "/hi.zip", "/forced.zip"]);
        expect(urls(bestCandidates(all, e1, true))).toEqual(["/same.zip", "/hi.zip", "/plain.zip", "/forced.zip"]);
        expect(bestCandidates([pack, other], e1, false)).toEqual([]);
      });

      it("presets only episodes that lack the language and are free", () => {
        const file = (path: string, missing: SubdlFile_Serialize["missing"]): SubdlFile_Serialize => ({
          ...episode(1),
          path,
          missing,
        });
        const en = { code: "EN", name: "English", onlyForced: false, sdh: true };
        const files = new Map([
          [e1, file(e1, [en])],
          ["/tv/S01E02.mkv", file("/tv/S01E02.mkv", [])],
          ["/tv/S01E03.mkv", file("/tv/S01E03.mkv", [en])],
        ]);
        const choices = episodeChoices(
          [
            { path: e1, label: "S01E01", locked: false },
            { path: "/tv/S01E02.mkv", label: "S01E02", locked: false },
            { path: "/tv/S01E03.mkv", label: "S01E03", locked: true },
          ],
          files,
          { code: "EN", name: "English", subtitles: [plain, hi, other] },
        );
        expect(choices.map((c) => [c.missing, c.chosen, c.candidates.length])).toEqual([
          [true, "/hi.zip", 2],
          [false, null, 1],
          [true, null, 0],
        ]);
      });

      it("counts the downloads against the quota", () => {
        const quota = { today: 48, limit: 50, remaining: 2 };
        expect(downloadsText(3, quota)).toBe("3 downloads · 2 left today");
        expect(downloadsText(1, null)).toBe("1 download");
        expect(quotaBlocked(3, quota)).toBe("Only 2 downloads left today: leave some episodes out");
        expect(quotaBlocked(2, quota)).toBeNull();
        expect(quotaBlocked(9, null)).toBeNull();
      });
    });

    it("shows Fit, Episode and the buttons", () => {
      expect(resultColumns([{ code: "EN", name: "English", subtitles: [subtitle()] }], false, true)).toMatchObject({
        fit: true,
        episode: true,
        listed: true,
        actions: true,
      });
    });
  });

  it("tells what was saved and what the archive's name changed", () => {
    expect(savedText(saved, false, "Film.mkv")).toBe("Exported Film.de.forced.srt.");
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
  });
});

describe("sevenZipUsable (D204)", () => {
  const found = { kind: "found", path: "7z", source: "setting", version: "26.06" } as const;
  it("takes a found 7-Zip that is recent enough", () => {
    expect(sevenZipUsable({ state: found, tooOld: false })).toBe(true);
  });
  it("refuses one that is too old or missing, and knows nothing before the tools", () => {
    expect(sevenZipUsable({ state: found, tooOld: true })).toBe(false);
    expect(sevenZipUsable({ state: { kind: "missing" }, tooOld: false })).toBe(false);
    expect(sevenZipUsable(null)).toBeNull();
  });
});

describe("listedForSearch (W5, D208)", () => {
  const files = [
    { path: "a", missing: [] },
    { path: "b", missing: ["en"] },
    { path: "c", missing: [] },
  ];
  it("keeps the files missing a subtitle, and the one being searched", () => {
    expect(listedForSearch(files, true, new Set()).map((f) => f.path)).toEqual(["b"]);
    expect(listedForSearch(files, true, new Set(["c"])).map((f) => f.path)).toEqual(["b", "c"]);
    expect(listedForSearch(files, false, new Set()).map((f) => f.path)).toEqual(["a", "b", "c"]);
  });
});
