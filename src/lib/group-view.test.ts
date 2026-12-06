import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import {
  findGroup,
  groupCounts,
  groupFilesOf,
  groupSeasons,
  groupTitle,
  initiallyOpen,
  initiallyOpenSeasons,
  readyIn,
} from "./group-view";
import { EMPTY_WORK_VIEW, workFrom } from "./work";

function episode(show: string, season: number, ep: number, review = false): LibraryFile_Serialize {
  const name = `${show} S${String(season).padStart(2, "0")}E${String(ep).padStart(2, "0")}.mkv`;
  return {
    path: `/tv/${name}`,
    name,
    status: { status: "pending" },
    series: { name: show, key: show.toLowerCase(), season, episode: ep, lastEpisode: null },
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: null,
    seriesTmdb: null,
    title: { title: "", year: null },
    size: null,
    facts: { needsReview: review, tmdbUncertain: false, original: null, subtitles: [] },
  };
}

const FILES = [
  episode("Show", 9, 2),
  episode("Show", 9, 1, true),
  episode("Show", 8, 1),
  episode("Other", 1, 1),
];

describe("findGroup", () => {
  it("finds a season with its series, its episodes in order", () => {
    const group = findGroup(FILES, "season:show:9");
    expect(group?.kind).toBe("season");
    expect(group && groupFilesOf(group).map((f) => f.name)).toEqual(["Show S09E01.mkv", "Show S09E02.mkv"]);
    expect(group && groupTitle(group)).toBe("Show · Season 09");
  });

  it("finds a series with all its seasons", () => {
    const group = findGroup(FILES, "series:show");
    expect(group?.kind).toBe("series");
    expect(group && groupSeasons(group).map((s) => s.season)).toEqual([8, 9]);
    expect(group && groupFilesOf(group)).toHaveLength(3);
    expect(group && groupTitle(group)).toBe("Show");
  });

  it("is null once none of its files is listed", () => {
    expect(findGroup(FILES, "season:show:10")).toBeNull();
    expect(findGroup([], "series:show")).toBeNull();
  });
});

describe("group head and remux", () => {
  const done = FILES[0].path;
  const work = workFrom({
    ...EMPTY_WORK_VIEW,
    files: [{ path: done, work: { state: "done", inPlace: false, record: null } }],
  });

  it("counts episodes, those to review and those done", () => {
    expect(groupCounts(FILES.slice(0, 2), work)).toEqual({ episodes: 2, review: 1, done: 1 });
  });

  it("takes only the group's ready files, in the backend's order", () => {
    const group = findGroup(FILES, "season:show:9");
    const ready = [FILES[3].path, FILES[0].path, FILES[2].path, FILES[1].path];
    expect(group && readyIn(group, ready)).toEqual([FILES[0].path, FILES[1].path]);
  });

  it("opens the seasons of a series that hold an episode to review", () => {
    const group = findGroup(FILES, "series:show");
    expect(group && [...initiallyOpenSeasons(group, work)]).toEqual(["season:show:9"]);
  });

  it("opens the episode and season of a track shown from another tab (UI audit P8)", () => {
    const series = findGroup(FILES, "series:show");
    expect(series && [...initiallyOpenSeasons(series, work, FILES[2].path)].sort()).toEqual([
      "season:show:8",
      "season:show:9",
    ]);
    expect([...initiallyOpen(FILES, work, FILES[0].path)].sort()).toEqual([FILES[0].path, FILES[1].path].sort());
  });

  it("opens the episodes that need review and are not done", () => {
    const reviewDone = { ...episode("Show", 9, 3, true), path: done };
    expect([...initiallyOpen([...FILES, reviewDone], work)]).toEqual([FILES[1].path]);
  });
});
