import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, TrackProposal_Serialize } from "@/bindings";
import {
  type BulkTrack,
  bulkColumns,
  bulkSections,
  bulkTracks,
  bulkView,
  cacheBulkLayout,
  cachedBulkLayout,
  flagEdits,
  flagEditsText,
  holdOf,
  keepEdits,
  keepEditsText,
  languageEdits,
  languageEditsText,
  noHiBlocked,
  noHiLabel,
  noHiNote,
  noHiPlan,
  noHiText,
  rowTitle,
} from "./bulk-tracks";
import { findGroup, type ShownGroup } from "./group-view";

function episode(season: number, ep: number): LibraryFile_Serialize {
  const name = `Show S${String(season).padStart(2, "0")}E${String(ep).padStart(2, "0")}.mkv`;
  return {
    path: `/tv/${name}`,
    name,
    status: { status: "pending" },
    series: { name: "Show", key: "show", season, episode: ep, lastEpisode: null },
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

function track(id: number, kind: BulkTrack["kind"], language: string | null, rest: Partial<BulkTrack> = {}): BulkTrack {
  const sort = kind === "subtitles" ? "full" : null;
  const flags = {
    default: { on: false, manual: false },
    original: { on: false, manual: false },
  };
  return { id, kind, language, sort, codec: "X", frameRate: null, name: null, keep: true, manual: false, flags, ...rest };
}

const VIDEO = track(0, "video", null, { codec: "HEVC" });
const EN = track(1, "audio", "en", { codec: "E-AC-3" });
const COMMENTARY = track(2, "audio", "en", { sort: "commentary" });
const SDH_GB = (id: number, rest: Partial<BulkTrack> = {}) =>
  track(id, "subtitles", "en-GB", { sort: "sdh", codec: "PGS", name: "English SDH", ...rest });
const EN_US = (id: number) => track(id, "subtitles", "en-US", { codec: "SubRip/SRT", name: "English" });
const FORCED = (id: number) => track(id, "subtitles", "de", { sort: "forced", name: "Deutsch Forced" });

/** Season 9 with four episodes, season 8 with two; E03 is not analysed yet. */
const FILES = [episode(9, 1), episode(9, 2), episode(9, 3), episode(9, 4), episode(8, 1), episode(8, 2)];
const TRACKS: Record<string, BulkTrack[] | null> = {
  "/tv/Show S09E01.mkv": [VIDEO, EN, COMMENTARY, EN_US(3), SDH_GB(4), FORCED(5)],
  "/tv/Show S09E02.mkv": [VIDEO, EN, EN_US(2), SDH_GB(3)],
  "/tv/Show S09E03.mkv": null,
  "/tv/Show S09E04.mkv": [VIDEO, EN, SDH_GB(2), SDH_GB(3, { name: "SDH 2", keep: false, manual: true }), FORCED(4)],
  "/tv/Show S08E01.mkv": [VIDEO, EN, EN_US(2), SDH_GB(3)],
  "/tv/Show S08E02.mkv": [VIDEO, EN, EN_US(2)],
};
const tracksOf = (file: LibraryFile_Serialize) => TRACKS[file.path] ?? null;

function group(id: string): ShownGroup {
  const found = findGroup(FILES, id);
  if (found === null) throw new Error(`no group ${id}`);
  return found;
}

const season = () => bulkView(bulkColumns(group("season:show:9")), tracksOf);
const series = () => bulkView(bulkColumns(group("series:show")), tracksOf);
const row = (view: ReturnType<typeof bulkView>, title: string) => {
  const found = view.rows.find((r) => rowTitle(r) === title);
  if (found === undefined) throw new Error(`no row ${title}`);
  return found;
};

describe("bulkColumns", () => {
  it("has one column per episode of a season", () => {
    expect(bulkColumns(group("season:show:9")).map((c) => c.label)).toEqual(["E01", "E02", "E03", "E04"]);
  });

  it("has one column per season of a series", () => {
    const columns = bulkColumns(group("series:show"));
    expect(columns.map((c) => [c.label, c.title, c.files.length])).toEqual([
      ["S08", "Season 08", 2],
      ["S09", "Season 09", 4],
    ]);
  });
});

describe("bulkView", () => {
  it("groups the tracks by kind, language with region and subtitle kind, video first", () => {
    expect(season().rows.map(rowTitle)).toEqual([
      "Video · UND",
      "Audio · EN",
      "Audio · EN · Commentary",
      "Subtitles · EN-US · Full",
      "Subtitles · EN-GB · SDH",
      "Subtitles · DE · Forced",
    ]);
  });

  it("shows where a track is missing and which episodes are not analysed", () => {
    const view = season();
    expect(view.episodes).toBe(4);
    expect(view.unknown).toBe(1);
    const commentary = row(view, "Audio · EN · Commentary");
    expect(commentary.episodes).toBe(1);
    expect(commentary.cells.map((c) => c.tracks)).toEqual([1, 0, 0, 0]);
    expect(commentary.cells.map((c) => c.unknown)).toEqual([0, 0, 1, 0]);
    expect(row(view, "Subtitles · DE · Forced").cells.map((c) => c.tracks)).toEqual([1, 0, 0, 1]);
  });

  it("counts two tracks of the same kind in one episode in one cell", () => {
    const sdh = row(season(), "Subtitles · EN-GB · SDH");
    expect(sdh.cells[3]).toMatchObject({ tracks: 2, kept: 1, episodes: 1, manual: true });
    expect(sdh.episodes).toBe(3);
    expect(sdh.tracks).toBe(4);
    expect(sdh.names).toEqual(["English SDH", "SDH 2"]);
    expect(sdh.codecs).toEqual(["PGS"]);
    expect(sdh.frameRates).toEqual([]);
  });

  it("lists the frame rates of a video row across the episodes, first seen first (D163)", () => {
    const rated = (rate: string | null) => track(0, "video", null, { codec: "HEVC", frameRate: rate });
    const tracks: Record<string, BulkTrack[] | null> = {
      "/tv/Show S09E01.mkv": [rated("23.976 fps")],
      "/tv/Show S09E02.mkv": [rated(null)],
      "/tv/Show S09E04.mkv": [rated("25 fps")],
    };
    const view = bulkView(bulkColumns(group("season:show:9")), (file) => tracks[file.path] ?? null);
    expect(row(view, "Video · UND").frameRates).toEqual(["23.976 fps", "25 fps"]);
  });

  it("counts the episodes of each season in the series view", () => {
    const sdh = row(series(), "Subtitles · EN-GB · SDH");
    expect(sdh.cells.map((c) => [c.episodes, c.size])).toEqual([
      [1, 2],
      [3, 4],
    ]);
    const video = row(series(), "Video · UND");
    expect([video.fixed, video.opens]).toEqual([true, true]);
  });
});

describe("bulkSections", () => {
  /** Season 9 with every track `removed` picks taken out. */
  const removing = (removed: (t: BulkTrack) => boolean) =>
    bulkView(bulkColumns(group("season:show:9")), (file) =>
      tracksOf(file)?.map((t) => (removed(t) ? { ...t, keep: false } : t)) ?? null,
    );
  const titles = (sections: ReturnType<typeof bulkSections>) => ({
    kept: sections.kept.map(rowTitle),
    removed: sections.removed.map(rowTitle),
  });

  it("moves rows removed in every episode below the others, partly removed rows stay", () => {
    const view = removing((t) => t.sort === "commentary" || t.language === "en-US");
    expect(titles(bulkSections(view.rows))).toEqual({
      kept: ["Video · UND", "Audio · EN", "Subtitles · EN-GB · SDH", "Subtitles · DE · Forced"],
      removed: ["Audio · EN · Commentary", "Subtitles · EN-US · Full"],
    });
  });

  it("holds every row in its place while the order is held", () => {
    const hold = holdOf(bulkSections(season().rows));
    const view = removing((t) => t.language === "en-US");
    expect(titles(bulkSections(view.rows, hold)).kept).toEqual(season().rows.map(rowTitle));
    expect(titles(bulkSections(view.rows, hold)).removed).toEqual([]);
    expect(titles(bulkSections(view.rows)).removed).toEqual(["Subtitles · EN-US · Full"]);
  });

  it("puts rows the hold does not name at the end of their part and drops rows that are gone", () => {
    const keys = season().rows.map((r) => r.key);
    const hold = { kept: ["gone", ...keys.slice(0, 2), ...keys.slice(3, 5)], removed: [] };
    const view = removing((t) => t.sort === "commentary");
    expect(titles(bulkSections(view.rows, hold))).toEqual({
      kept: ["Video · UND", "Audio · EN", "Subtitles · EN-US · Full", "Subtitles · EN-GB · SDH", "Subtitles · DE · Forced"],
      removed: ["Audio · EN · Commentary"],
    });
  });
});

describe("keepEdits", () => {
  it("removes a row everywhere while any of its tracks is kept, sending only what changes", () => {
    const sdh = row(season(), "Subtitles · EN-GB · SDH");
    const edits = keepEdits(sdh);
    expect(edits).toEqual([
      { path: "/tv/Show S09E01.mkv", trackId: 4, keep: false },
      { path: "/tv/Show S09E02.mkv", trackId: 3, keep: false },
      { path: "/tv/Show S09E04.mkv", trackId: 2, keep: false },
    ]);
    expect(keepEditsText(sdh, edits)).toBe("Remove Subtitles · EN-GB · SDH in 3 episodes");
  });

  it("keeps a row again once all its tracks are removed", () => {
    const removed = bulkView(bulkColumns(group("season:show:9")), (file) =>
      (tracksOf(file) ?? []).map((t) => (t.sort === "sdh" ? { ...t, keep: false } : t)),
    );
    const edits = keepEdits(row(removed, "Subtitles · EN-GB · SDH"));
    expect(edits.every((e) => e.keep)).toBe(true);
    expect(edits).toHaveLength(4);
  });

  it("changes one cell: an episode, or every episode of a season", () => {
    const view = season();
    const sdh = row(view, "Subtitles · EN-GB · SDH");
    expect(keepEdits(sdh, view.columns[1])).toEqual([{ path: "/tv/Show S09E02.mkv", trackId: 3, keep: false }]);
    const whole = series();
    const s08 = keepEdits(row(whole, "Subtitles · EN-US · Full"), whole.columns[0]);
    expect(s08.map((e) => e.path)).toEqual(["/tv/Show S08E01.mkv", "/tv/Show S08E02.mkv"]);
  });

  it("changes nothing for video or an empty cell", () => {
    const view = season();
    expect(keepEdits(row(view, "Video · UND"))).toEqual([]);
    expect(keepEdits(row(view, "Audio · EN · Commentary"), view.columns[1])).toEqual([]);
  });
});

describe("flagEdits", () => {
  const on = (manual = false) => ({ on: true, manual });
  const off = { on: false, manual: false };
  const flags = (dflt: { on: boolean; manual: boolean }, original = off) => ({
    default: dflt,
    original,
  });
  const ENGLISH = track(1, "audio", "en", { flags: flags(on()) });
  const GERMAN = (id: number, rest: Partial<BulkTrack> = {}) => track(id, "audio", "de", rest);
  /** German audio: off in E01 and E04 (which has two), set by the user in E02; E03 not analysed. */
  const GERMAN_TRACKS: Record<string, BulkTrack[] | null> = {
    "/tv/Show S09E01.mkv": [VIDEO, ENGLISH, GERMAN(9)],
    "/tv/Show S09E02.mkv": [VIDEO, track(1, "audio", "en"), GERMAN(9, { flags: flags(on(true)) })],
    "/tv/Show S09E03.mkv": null,
    "/tv/Show S09E04.mkv": [VIDEO, ENGLISH, GERMAN(9), GERMAN(10)],
  };
  const german = (change: (t: BulkTrack) => BulkTrack = (t) => t) =>
    bulkView(bulkColumns(group("season:show:9")), (file) => {
      const tracks = GERMAN_TRACKS[file.path];
      return tracks === null || tracks === undefined ? null : tracks.map(change);
    });

  it("shows Default per episode and Original per track under a row, none under video; no Enabled (D206)", () => {
    const view = german();
    const de = row(view, "Audio · DE");
    expect(de.flags.map((f) => f.flag)).toEqual(["default", "original"]);
    const dflt = de.flags[0];
    expect([dflt.places, dflt.on, dflt.onEpisodes]).toEqual([3, 1, 1]);
    expect(dflt.cells.map((c) => [c.places, c.on, c.manual, c.unknown])).toEqual([
      [1, 0, false, 0],
      [1, 1, true, 0],
      [0, 0, false, 1],
      [1, 0, false, 0],
    ]);
    expect(de.flags[1].places).toBe(4);
    expect(row(view, "Video · UND").flags).toEqual([]);
  });

  it("sets Default where it is off, on the first of an episode's tracks only", () => {
    const de = row(german(), "Audio · DE");
    const edits = flagEdits(de, "default");
    expect(edits).toEqual([
      { path: "/tv/Show S09E01.mkv", trackId: 9, flag: "default", value: true },
      { path: "/tv/Show S09E04.mkv", trackId: 9, flag: "default", value: true },
    ]);
    expect(flagEditsText(de, edits)).toBe("Set Default on Audio · DE in 2 episodes");
  });

  it("clears a flag everywhere once it is on everywhere", () => {
    const all = german((t) => (t.language === "de" ? { ...t, flags: flags(off, on()) } : t));
    const de = row(all, "Audio · DE");
    const edits = flagEdits(de, "original");
    expect(edits.map((e) => [e.path.slice(-10), e.trackId, e.value])).toEqual([
      ["S09E01.mkv", 9, false],
      ["S09E02.mkv", 9, false],
      ["S09E04.mkv", 9, false],
      ["S09E04.mkv", 10, false],
    ]);
    expect(flagEditsText(de, edits)).toBe("Clear Original on Audio · DE in 3 episodes");
    // Default counts the episode: one default track of two is enough.
    const one = german((t) => (t.id === 9 ? { ...t, flags: flags(on()) } : t));
    expect(flagEdits(row(one, "Audio · DE"), "default").map((e) => [e.trackId, e.value])).toEqual([
      [9, false],
      [9, false],
      [9, false],
    ]);
  });


  it("changes one cell only, and nothing for video", () => {
    const view = german();
    expect(flagEdits(row(view, "Audio · DE"), "default", view.columns[3])).toEqual([
      { path: "/tv/Show S09E04.mkv", trackId: 9, flag: "default", value: true },
    ]);
    expect(flagEdits(row(view, "Audio · DE"), "default", view.columns[2])).toEqual([]);
    expect(flagEdits(row(view, "Video · UND"), "default")).toEqual([]);
  });
});

describe("languageEdits (D157)", () => {
  const NB = (id: number) => track(id, "audio", "nb");
  const tracks: Record<string, BulkTrack[] | null> = {
    "/tv/Show S09E01.mkv": [VIDEO, track(1, "audio", "no")],
    "/tv/Show S09E02.mkv": [VIDEO, NB(1)],
    "/tv/Show S09E03.mkv": null,
    "/tv/Show S09E04.mkv": [VIDEO, NB(1), NB(2)],
  };
  const view = () =>
    bulkView(bulkColumns(group("season:show:9")), (file) => tracks[file.path] ?? null);

  it("sets the code typed on every track of the row", () => {
    const nb = row(view(), "Audio · NB");
    const edits = languageEdits(nb, " no ");
    expect(edits).toEqual([
      { path: "/tv/Show S09E02.mkv", trackId: 1, language: "no" },
      { path: "/tv/Show S09E04.mkv", trackId: 1, language: "no" },
      { path: "/tv/Show S09E04.mkv", trackId: 2, language: "no" },
    ]);
    expect(languageEditsText(nb, edits)).toBe("Set the language of Audio · NB to no in 2 episodes");
  });

  it("returns every track to its file's language when the field is empty", () => {
    const nb = row(view(), "Audio · NB");
    const edits = languageEdits(nb, "  ");
    expect(edits.map((e) => [e.trackId, e.language])).toEqual([
      [1, null],
      [1, null],
      [2, null],
    ]);
    expect(languageEditsText(nb, edits)).toBe("Return the language of Audio · NB to the file's in 2 episodes");
    expect(languageEdits(row(view(), "Audio · NO"), "no")).toEqual([]);
  });

  it("sets the language of video too, splits video by language and skips other tracks", () => {
    const own: Record<string, BulkTrack[] | null> = {
      "/tv/Show S09E01.mkv": [track(0, "video", "de"), track(1, "other", null)],
      "/tv/Show S09E02.mkv": [VIDEO],
      "/tv/Show S09E03.mkv": null,
      "/tv/Show S09E04.mkv": [VIDEO, track(1, "video", null)],
    };
    const shown = bulkView(bulkColumns(group("season:show:9")), (file) => own[file.path] ?? null);
    expect(shown.rows.map(rowTitle)).toEqual(["Video · DE", "Video · UND", "Other"]);
    const und = row(shown, "Video · UND");
    const edits = languageEdits(und, "no");
    expect(edits.map((e) => [e.path, e.trackId])).toEqual([
      ["/tv/Show S09E02.mkv", 0],
      ["/tv/Show S09E04.mkv", 0],
      ["/tv/Show S09E04.mkv", 1],
    ]);
    expect(languageEditsText(und, edits)).toBe("Set the language of Video · UND to no in 2 episodes");
    // Kept or removed and the flags stay out of reach.
    expect([keepEdits(und), und.flags]).toEqual([[], []]);
    const other = row(shown, "Other");
    expect([other.opens, languageEdits(other, "no")]).toEqual([false, []]);
  });
});

describe("cachedBulkLayout", () => {
  it("remembers the layout and falls back to the matrix", () => {
    const saved = new Map<string, string>();
    const storage = { getItem: (k: string) => saved.get(k) ?? null, setItem: (k: string, v: string) => void saved.set(k, v) };
    expect(cachedBulkLayout(storage)).toBe("matrix");
    cacheBulkLayout("compact", storage);
    expect(cachedBulkLayout(storage)).toBe("compact");
  });

  it("shows the matrix when the storage throws or is missing", () => {
    const broken = {
      getItem: (): string | null => {
        throw new Error("no storage");
      },
      setItem: () => {
        throw new Error("no storage");
      },
    };
    expect(cachedBulkLayout(broken)).toBe("matrix");
    expect(() => cacheBulkLayout("compact", broken)).not.toThrow();
    expect(cachedBulkLayout(null)).toBe("matrix");
  });
});

describe("bulkView: rows in the profile's order (D217)", () => {
  const sub = (id: number, language: string, sort: "full" | "forced", rest: Partial<BulkTrack> = {}) =>
    track(id, "subtitles", language, { sort, ...rest });
  /** As the proposal of an English series orders them: EN before DE, Forced before Full. */
  const english = (forced: boolean, rest: Partial<BulkTrack> = {}) => [
    VIDEO,
    track(2, "audio", "en"),
    track(1, "audio", "de"),
    ...(forced ? [sub(5, "en", "forced"), sub(3, "de", "forced")] : []),
    sub(6, "en", "full", rest),
    sub(4, "de", "full"),
  ];
  const view = (tracks: Record<string, BulkTrack[] | null>, id = "season:show:9") =>
    bulkView(bulkColumns(group(id)), (file) => tracks[file.path] ?? null).rows.map(rowTitle);

  it("puts Forced first though the first episode has none", () => {
    const tracks = {
      "/tv/Show S09E01.mkv": english(false),
      "/tv/Show S09E02.mkv": english(true),
      "/tv/Show S09E03.mkv": null,
      "/tv/Show S09E04.mkv": english(false),
    };
    expect(view(tracks)).toEqual([
      "Video · UND",
      "Audio · EN",
      "Audio · DE",
      "Subtitles · EN · Forced",
      "Subtitles · DE · Forced",
      "Subtitles · EN · Full",
      "Subtitles · DE · Full",
    ]);
  });

  it("merges the seasons of a series the same way", () => {
    const tracks = {
      "/tv/Show S08E01.mkv": english(false),
      "/tv/Show S08E02.mkv": english(false),
      "/tv/Show S09E04.mkv": english(true),
    };
    expect(view(tracks, "series:show").slice(3, 5)).toEqual(["Subtitles · EN · Forced", "Subtitles · DE · Forced"]);
  });

  it("does not move a row that one episode removes", () => {
    // Removed tracks come last in a proposal; EN Full removed in E01 still stands before DE Full.
    const removed = english(true, { keep: false }).filter((t) => t.keep).concat(sub(6, "en", "full", { keep: false }));
    const tracks = { "/tv/Show S09E01.mkv": removed, "/tv/Show S09E02.mkv": english(true) };
    expect(view(tracks).slice(5)).toEqual(["Subtitles · EN · Full", "Subtitles · DE · Full"]);
  });

  it("takes the first seen when episodes disagree, and keeps the kinds in their blocks", () => {
    const de = track(1, "audio", "de");
    const en = track(2, "audio", "en");
    const tracks = {
      "/tv/Show S09E01.mkv": [VIDEO, de, en, sub(3, "de", "full")],
      "/tv/Show S09E02.mkv": [VIDEO, en, de, sub(3, "de", "full")],
    };
    expect(view(tracks)).toEqual(["Video · UND", "Audio · DE", "Audio · EN", "Subtitles · DE · Full"]);
  });
});

describe("bulkTracks", () => {
  const same = (value: boolean) => ({ value, reason: null, source: null, manual: false });
  function proposal(id: number, overrides: Partial<TrackProposal_Serialize> = {}): TrackProposal_Serialize {
    return {
      id,
      keep: true,
      keepReason: "Kept",
      keepSource: null,
      keepManual: false,
      positionManual: false,
      subtitleKind: null,
      subtitleKindReason: null,
      subtitleKindSource: null,
      default: same(false),
      forced: same(false),
      hearingImpaired: same(false),
      commentary: same(false),
      original: same(false),
      enabled: same(true),
      language: { value: "en", inFile: "en", reason: null, source: null, manual: false },
      name: { value: null, inFile: null, reason: null, source: null, manual: false },
      codec: "AC3",
      channels: null,
      changes: { removed: false, position: null, moved: false, language: false, name: false, flags: [] },
      movable: { up: false, down: false },
      ...overrides,
    };
  }

  it("lists the tracks in the proposed order, not the file's (D217)", () => {
    const tracks = bulkTracks(
      [
        { id: 1, kind: "audio", name: null },
        { id: 2, kind: "audio", name: null },
      ],
      [proposal(2), proposal(1, { language: { value: "de", inFile: "de", reason: null, source: null, manual: false } })],
    );
    expect(tracks.map((t) => [t.id, t.language])).toEqual([
      [2, "en"],
      [1, "de"],
    ]);
  });

  it("takes the proposed language, the subtitle kind, commentary and the flags from the proposal", () => {
    const tracks = bulkTracks(
      [
        { id: 1, kind: "audio", name: "Commentary" },
        { id: 2, kind: "subtitles", name: null },
        { id: 3, kind: "subtitles", name: null },
        { id: 4, kind: "audio", name: null },
        { id: 5, kind: "video", name: null, frameDurationNs: 41_708_333 },
      ],
      [
        proposal(1, { commentary: same(true), default: { ...same(true), manual: true } }),
        proposal(2, {
          subtitleKind: "sdh",
          keep: false,
          keepManual: true,
          language: { value: "de", inFile: "en-GB", reason: null, source: null, manual: true },
        }),
        proposal(3),
        proposal(5),
      ],
    );
    expect(tracks.map((t) => [t.id, t.language, t.sort, t.keep, t.manual, t.frameRate])).toEqual([
      [1, "en", "commentary", true, false, null],
      // The user set German: the track stands in the German row (D157), not with its file's en-GB.
      [2, "de", "sdh", false, true, null],
      [3, "en", "full", true, false, null],
      // The frame rate of a video track, formatted (D163).
      [5, "en", null, true, false, "23.976 fps"],
    ]);
    expect(tracks[0].flags).toEqual({
      default: { on: true, manual: true },
      original: { on: false, manual: false },
    });
  });
});

describe("Add as track without HI for a row (D164)", () => {
  const PGS = "HDMV PGS is an image subtitle; it cannot become text.";
  const ADDED = "An added subtitle is a file already.";
  /** Season 9 with the backend's reasons per subtitle track, by episode and track. */
  const withReasons = (reasons: Record<string, Record<number, string>>) => {
    const files = FILES.map((file) => ({
      ...file,
      facts: {
        ...file.facts,
        subtitles: Object.entries(reasons[file.path] ?? {}).map(([track, reason]) => ({
          track: Number(track),
          srt: false,
          processBlocked: null,
          saveBlocked: reason,
          cuesBlocked: null,
          restoreBlocked: null,
          syncAudio: null,
        })),
      },
    }));
    const found = findGroup(files, "season:show:9");
    if (found === null) throw new Error("no season 9");
    const columns = bulkColumns(found);
    return noHiPlan(row(bulkView(columns, tracksOf), "Subtitles · EN-GB · SDH"), columns);
  };

  it("takes every subtitle track of the row when the backend gives no reason against it", () => {
    const plan = withReasons({});
    expect(plan.title).toBe("Subtitles · EN-GB · SDH");
    expect(plan.targets).toEqual([
      { path: "/tv/Show S09E01.mkv", trackId: 4 },
      { path: "/tv/Show S09E02.mkv", trackId: 3 },
      // Two tracks of the kind in one episode: both, as one episode in the label.
      { path: "/tv/Show S09E04.mkv", trackId: 2 },
      { path: "/tv/Show S09E04.mkv", trackId: 3 },
    ]);
    expect(noHiLabel(plan)).toBe("Add as track without HI in 3 episodes");
    expect(noHiNote(plan)).toBeNull();
    expect(noHiBlocked(plan)).toBeNull();
  });

  it("leaves out the tracks the backend refuses, each reason once with its count", () => {
    const plan = withReasons({
      "/tv/Show S09E01.mkv": { 4: ADDED },
      "/tv/Show S09E04.mkv": { 2: PGS, 3: PGS },
    });
    expect(plan.targets).toEqual([{ path: "/tv/Show S09E02.mkv", trackId: 3 }]);
    expect(noHiLabel(plan)).toBe("Add as track without HI in 1 episode");
    expect(noHiNote(plan)).toBe(`3 left out: ${ADDED} (1×) ${PGS} (2×)`);
    expect(noHiBlocked(plan)).toBeNull();
  });

  it("is blocked with the reason when it takes no track", () => {
    const plan = withReasons({
      "/tv/Show S09E01.mkv": { 4: PGS },
      "/tv/Show S09E02.mkv": { 3: PGS },
      "/tv/Show S09E04.mkv": { 2: PGS, 3: PGS },
    });
    expect(plan.targets).toEqual([]);
    expect(noHiLabel(plan)).toBe("Add as track without HI");
    expect(noHiBlocked(plan)).toBe(PGS);
  });

  it("says in how many episodes the jobs run and what was left out, also by the backend", () => {
    const plan = withReasons({ "/tv/Show S09E01.mkv": { 4: PGS } });
    expect(noHiText(plan, [])).toEqual({
      text: `Adding Subtitles · EN-GB · SDH without HI in 2 episodes. 1 left out: ${PGS}`,
      warning: true,
    });
    const busy = "S09E02 is being remuxed.";
    expect(noHiText(plan, [{ target: { path: "/tv/Show S09E02.mkv", trackId: 3 }, reason: busy }])).toEqual({
      text: `Adding Subtitles · EN-GB · SDH without HI in 1 episode. 2 left out: ${PGS} (1×) ${busy} (1×)`,
      warning: true,
    });
    expect(noHiText(withReasons({}), [])).toEqual({
      text: "Adding Subtitles · EN-GB · SDH without HI in 3 episodes",
      warning: false,
    });
    const single = withReasons({ "/tv/Show S09E01.mkv": { 4: PGS }, "/tv/Show S09E04.mkv": { 2: PGS, 3: PGS } });
    expect(noHiText(single, [{ target: { path: "/tv/Show S09E02.mkv", trackId: 3 }, reason: busy }]).text).toBe(
      `Subtitles · EN-GB · SDH was not added without HI. 4 left out: ${PGS} (3×) ${busy} (1×)`,
    );
  });
});
