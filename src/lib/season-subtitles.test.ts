import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { byEpisode, episodeCodeParts, findSeason, initialAssignment, isSeasonId, mergeAdded } from "./season-subtitles";

function episode(path: string, season: number, ep: number): LibraryFile_Serialize {
  return {
    path,
    name: path.split("/").pop() ?? path,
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
  } as LibraryFile_Serialize;
}

const files = [episode("/s/Show.S02E02.mkv", 2, 2), episode("/s/Show.S02E01.mkv", 2, 1), episode("/s/Show.S01E01.mkv", 1, 1)];

describe("findSeason", () => {
  it("offers the episodes of the season in order, with their codes, locked ones marked", () => {
    const season = findSeason(files, "season:show:2", (f) => f.path.endsWith("E02.mkv"));
    expect(season?.title).toBe("Show · Season 02");
    expect(season?.episodes).toEqual([
      { path: "/s/Show.S02E01.mkv", label: "S02E01 · Show.S02E01.mkv", locked: false },
      { path: "/s/Show.S02E02.mkv", label: "S02E02 · Show.S02E02.mkv", locked: true },
    ]);
    expect(findSeason(files, "season:show:9", () => false)).toBeNull();
    expect(isSeasonId("season:show:2")).toBe(true);
    expect(isSeasonId("series:show")).toBe(false);
  });
});

describe("assigning subtitles", () => {
  const episodes = [
    { path: "/e1", label: "S02E01", locked: false },
    { path: "/e2", label: "S02E02", locked: true },
    { path: "/e3", label: "S02E03", locked: false },
  ];

  it("takes the backend's match, but no locked episode", () => {
    expect(initialAssignment([0, 1, null, 2], episodes)).toEqual([0, null, null, 2]);
  });

  it("gives each episode its subtitles, several if so", () => {
    expect(byEpisode(["a.srt", "b.srt", "c.srt", "d.srt"], [2, null, 2, 0], episodes)).toEqual([
      { path: "/e1", files: ["d.srt"] },
      { path: "/e3", files: ["a.srt", "c.srt"] },
    ]);
  });

  it("marks the episode code where the backend found it (D86)", () => {
    expect(episodeCodeParts("Show.S02E03.de.srt", { start: 5, end: 11 })).toEqual([
      { text: "Show.", code: false },
      { text: "S02E03", code: true },
      { text: ".de.srt", code: false },
    ]);
    expect(episodeCodeParts("Show 2x03.srt", { start: 5, end: 9 }).filter((p) => p.code).map((p) => p.text)).toEqual(["2x03"]);
    expect(episodeCodeParts("German.srt", null)).toEqual([{ text: "German.srt", code: false }]);
    // A span that does not fit the name is not used.
    expect(episodeCodeParts("a.srt", { start: 2, end: 40 })).toEqual([{ text: "a.srt", code: false }]);
  });

  it("adds up the results of all episodes", () => {
    expect(
      mergeAdded([
        { added: 2, failed: [] },
        { added: 1, failed: [{ path: "x.srt", reason: "No subtitle" }] },
      ]),
    ).toEqual({ added: 3, failed: [{ path: "x.srt", reason: "No subtitle" }] });
  });
});
