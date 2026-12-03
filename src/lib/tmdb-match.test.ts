import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { describeMatch, matchTone, percentOf, posterUrl, tmdbOfFile, yearOf } from "./tmdb-match";

const answer = (id: number) => ({
  found: {
    id,
    type: "movie" as const,
    title: "T",
    year: null,
    originalLanguage: "en",
    uncertain: false,
    originalTitle: null,
    localTitle: null,
  },
  atMs: 0,
  byHand: false,
});

function file(series: boolean): LibraryFile_Serialize {
  return {
    path: "a",
    name: "a",
    status: { status: "pending" },
    series: series ? { name: "Dark", key: "dark", season: 1, episode: 1, lastEpisode: null } : null,
    originalLanguage: null,
    seriesLanguage: null,
    notice: null,
    remuxed: null,
    tmdb: answer(1),
    seriesTmdb: answer(2),
    title: { title: "", year: null },
    size: null,
    facts: { needsReview: false, tmdbUncertain: false, original: null, subtitles: [] },
  };
}

describe("TMDB match display", () => {
  it("takes the series' answer for an episode, the file's for a film", () => {
    expect(tmdbOfFile(file(false))).toEqual({ answer: answer(1), series: null });
    expect(tmdbOfFile(file(true))).toEqual({ answer: answer(2), series: "Dark" });
  });

  it("describes a match and its language", () => {
    expect(describeMatch({ title: "Inception", year: 2010, type: "movie" })).toBe("Inception (2010) · Movie");
    expect(describeMatch({ title: "Dark", year: null, type: "tv" })).toBe("Dark · Series");
  });

  it("grades the similarity like the old app", () => {
    expect(matchTone(0.8)).toBe("good");
    expect(matchTone(0.6)).toBe("fair");
    expect(matchTone(0.59)).toBe("poor");
    expect(percentOf(0.923)).toBe(92);
    expect(percentOf(1.2)).toBe(100);
    expect(matchTone(null)).toBe("poor");
    expect(percentOf(null)).toBe(0);
  });

  it("reads a typed year", () => {
    expect(yearOf(" 2010 ")).toBe(2010);
    expect(yearOf("")).toBeNull();
    expect(yearOf("10")).toBeNull();
  });
});

describe("posterUrl", () => {
  it("puts TMDB's image server and the size in front of a checked path (D40)", () => {
    expect(posterUrl("/abc.jpg", "w92")).toBe("https://image.tmdb.org/t/p/w92/abc.jpg");
    expect(posterUrl("/abc.jpg", "w342")).toBe("https://image.tmdb.org/t/p/w342/abc.jpg");
  });

  it("gives nothing without a poster", () => {
    expect(posterUrl(null, "w92")).toBeNull();
    expect(posterUrl(undefined, "w92")).toBeNull();
    expect(posterUrl("", "w92")).toBeNull();
  });
});
