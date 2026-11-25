import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, SeriesInfo_Serialize } from "@/bindings";
import { episodeCode, groupFiles, matchesQuery, seasonLabel, visibleOrder } from "./file-groups";

function file(name: string, series: SeriesInfo_Serialize | null = null): LibraryFile_Serialize {
  return {
    path: `/media/${name}`,
    name,
    status: { status: "pending" },
    series,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
    facts: { needsReview: false, tmdbUncertain: false, original: null, syncAudio: null, subtitles: [] },
  };
}

function episode(
  name: string,
  show: string,
  season: number,
  ep: number | null,
  last: number | null = null,
): LibraryFile_Serialize {
  const key = show.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim();
  return file(name, { name: show, key, season, episode: ep, lastEpisode: last });
}

describe("groupFiles", () => {
  const files = [
    episode("show.s02e01.mkv", "show", 2, 1),
    file("Movie 10.mkv"),
    episode("Show S01E10.mkv", "Show", 1, 10),
    episode("Show S01E02.mkv", "Show", 1, 2),
    episode("Bonus.mkv", "Show", 1, null),
    file("Movie 2.mkv"),
    episode("Show S00E01.mkv", "Show", 0, 1),
    episode("Another 1x01.mkv", "Another", 1, 1),
  ];
  const groups = groupFiles(files);

  it("sorts movies naturally", () => {
    expect(groups.movies.map((f) => f.name)).toEqual(["Movie 2.mkv", "Movie 10.mkv"]);
  });

  it("groups series by key, seasons by number and episodes by number", () => {
    expect(groups.series.map((s) => s.name)).toEqual(["Another", "Show"]);
    const show = groups.series[1]!;
    expect(show.count).toBe(5);
    expect(show.seasons.map((s) => s.season)).toEqual([0, 1, 2]);
    expect(show.seasons[1]!.files.map((f) => f.name)).toEqual([
      "Show S01E02.mkv",
      "Show S01E10.mkv",
      "Bonus.mkv",
    ]);
  });

  it("keeps the spelling with capital letters as the shown name", () => {
    expect(groups.series[1]!.name).toBe("Show");
  });

  it("lists visible files in screen order and skips collapsed sections", () => {
    const all = visibleOrder(groups, new Set());
    expect(all[0]).toBe("/media/Movie 2.mkv");
    expect(all).toHaveLength(8);
    const show = groups.series[1]!;
    const collapsed = visibleOrder(groups, new Set(["movies", show.seasons[1]!.id]));
    expect(collapsed).toEqual([
      "/media/Another 1x01.mkv",
      "/media/Show S00E01.mkv",
      "/media/show.s02e01.mkv",
    ]);
  });
});

describe("labels and search", () => {
  it("names seasons and episode codes", () => {
    expect(seasonLabel(0)).toBe("Specials");
    expect(seasonLabel(2)).toBe("Season 02");
    const info = { name: "S", key: "s", season: 2, episode: 2, lastEpisode: 3 };
    expect(episodeCode(info)).toBe("S02E02-E03");
    expect(episodeCode({ ...info, lastEpisode: null })).toBe("S02E02");
    expect(episodeCode({ ...info, episode: null, lastEpisode: null })).toBeNull();
  });

  it("matches every word of the search in the file name, without case or order", () => {
    expect(matchesQuery(file("Test Show - S01E01.mkv"), "show s01")).toBe(true);
    expect(matchesQuery(file("Test Show - S01E01.mkv"), "S01 test")).toBe(true);
    expect(matchesQuery(file("Test Show - S01E01.mkv"), "show s02")).toBe(false);
    expect(matchesQuery(file("Test Show - S01E01.mkv"), "  ")).toBe(true);
    expect(matchesQuery(file("Movie.mkv"), "show")).toBe(false);
  });
});
