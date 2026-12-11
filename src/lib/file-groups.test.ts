import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize, SeriesInfo_Serialize } from "@/bindings";
import {
  episodeRowName,
  collapseSeasons,
  episodeCode,
  expandSeries,
  groupFiles,
  keptCollapsed,
  matchesQuery,
  revealed,
  seasonLabel,
  seriesOf,
  visibleOrder,
} from "./file-groups";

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
    facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [] },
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

  it("expands a series with all its seasons and leaves other sections alone", () => {
    const show = groups.series[1]!;
    const other = groups.series[0]!;
    const before = new Set(["movies", show.id, show.seasons[0]!.id, show.seasons[2]!.id, other.seasons[0]!.id]);
    const after = expandSeries(before, show);
    expect([...after].sort()).toEqual(["movies", other.seasons[0]!.id].sort());
    expect(before.has(show.id)).toBe(true);
  });

  it("collapses all seasons of a series and keeps the series open", () => {
    const show = groups.series[1]!;
    const after = collapseSeasons(new Set([show.id, "movies"]), show);
    expect([...after].sort()).toEqual(["movies", ...show.seasons.map((s) => s.id)].sort());
    expect(visibleOrder(groups, after)).toEqual(["/media/Another 1x01.mkv"]);
  });

  it("finds the series of a series or season heading", () => {
    const show = groups.series[1]!;
    expect(seriesOf(groups, show.id)).toBe(show);
    expect(seriesOf(groups, show.seasons[1]!.id)).toBe(show);
    expect(seriesOf(groups, "movies")).toBeUndefined();
  });
});

describe("keptCollapsed", () => {
  const all = groupFiles([
    file("Movie.mkv"),
    episode("Show S01E01.mkv", "Show", 1, 1),
    episode("Show S02E01.mkv", "Show", 2, 1),
    episode("Another 1x01.mkv", "Another", 1, 1),
  ]);

  it("keeps the movies and the series and seasons that exist", () => {
    const collapsed = new Set(["movies", "series:show", "season:show:2", "series:another"]);
    expect(keptCollapsed(collapsed, all)).toEqual(["movies", "series:show", "season:show:2", "series:another"]);
  });

  it("keeps the extra sections of a list, and only those (the Subtitles tab, UI audit P9)", () => {
    const collapsed = new Set(["no-video", "other", "series:show"]);
    expect(keptCollapsed(collapsed, all, ["no-video"])).toEqual(["no-video", "series:show"]);
    expect(keptCollapsed(collapsed, all)).toEqual(["series:show"]);
  });

  it("drops series and seasons that are gone, and keeps the movies without movies", () => {
    const collapsed = new Set(["movies", "series:gone", "season:gone:1", "season:show:3", "season:show:1"]);
    expect(keptCollapsed(collapsed, groupFiles([episode("Show S01E01.mkv", "Show", 1, 1)]))).toEqual([
      "movies",
      "season:show:1",
    ]);
  });

  it("keeps sections hidden by a search or filter, since all files are passed", () => {
    // Only "Another" is shown, but "Show" is still in the list.
    const shown = groupFiles([episode("Another 1x01.mkv", "Another", 1, 1)]);
    const collapsed = new Set(["season:show:2", "series:another"]);
    expect(keptCollapsed(collapsed, shown)).toEqual(["series:another"]);
    expect(keptCollapsed(collapsed, all)).toEqual(["season:show:2", "series:another"]);
  });
});

describe("revealed", () => {
  const all = groupFiles([
    file("Movie.mkv"),
    episode("Show S01E01.mkv", "Show", 1, 1),
    episode("Show S02E01.mkv", "Show", 2, 1),
  ]);

  it("opens the series and season of an episode, and leaves the rest as it is", () => {
    const collapsed = new Set(["movies", "series:show", "season:show:2", "season:show:1"]);
    expect([...revealed(collapsed, all, "/media/Show S02E01.mkv")]).toEqual(["movies", "season:show:1"]);
  });

  it("opens the movies for a movie", () => {
    expect([...revealed(new Set(["movies", "series:show"]), all, "/media/Movie.mkv")]).toEqual(["series:show"]);
  });

  it("returns the same set when all is open or the file is not listed", () => {
    const collapsed = new Set(["season:show:2"]);
    expect(revealed(collapsed, all, "/media/Show S01E01.mkv")).toBe(collapsed);
    expect(revealed(collapsed, all, "/media/Gone.mkv")).toBe(collapsed);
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

describe("episodeRowName (G11, D206)", () => {
  it("keeps what follows the episode code", () => {
    expect(episodeRowName("Another.Show.S01E02.Pilot.1080p.mkv")).toBe("Pilot.1080p.mkv");
    expect(episodeRowName("Another Show - S01E02-E03 - Two Parts.mkv")).toBe("Two Parts.mkv");
    expect(episodeRowName("another.show.s1e2.title.mkv")).toBe("title.mkv");
  });

  it("keeps the whole name without a code or without anything after it", () => {
    expect(episodeRowName("Some Movie (2020).mkv")).toBe("Some Movie (2020).mkv");
    expect(episodeRowName("Another.Show.S01E02.mkv")).toBe("Another.Show.S01E02.mkv");
  });
});
