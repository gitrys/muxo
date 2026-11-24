import { describe, expect, it } from "vitest";
import type { LibraryFile_Serialize } from "@/bindings";
import { applyChoices, describeApplied, selectable } from "./same-tracks";

function file(path: string, season: number | null, editCount = 0): LibraryFile_Serialize {
  return {
    path,
    name: path.split("/").pop() ?? path,
    status: editCount > 0 ? { status: "ready", tracks: [], proposal: { editCount } } : { status: "pending" },
    series: season === null ? null : { name: "Show", key: "show", season, episode: 1, lastEpisode: null },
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

const files = [
  file("/m/Film B.mkv", null),
  file("/m/Film A.mkv", null, 2),
  file("/s/Show.S02E01.mkv", 2),
  file("/s/Show.S01E01.mkv", 1),
  file("/m/Other.mkv", null),
];

describe("applyChoices", () => {
  const checks = [
    { path: "/m/Film B.mkv", difference: null },
    { path: "/m/Film A.mkv", difference: null },
    { path: "/s/Show.S02E01.mkv", difference: null },
    { path: "/s/Show.S01E01.mkv", difference: null },
    { path: "/m/Other.mkv", difference: "2 audio tracks instead of 3" },
    { path: "/gone.mkv", difference: null },
  ];
  const choices = applyChoices(files, checks, (f) => f.path === "/s/Show.S02E01.mkv");

  it("groups the fitting files as the file list does, with their own changes", () => {
    expect(choices.groups.map((g) => g.title)).toEqual(["Movies", "Show · Season 01", "Show · Season 02"]);
    expect(choices.groups[0]?.rows.map((r) => [r.name, r.ownChanges])).toEqual([
      ["Film A.mkv", 2],
      ["Film B.mkv", 0],
    ]);
    expect(choices.groups[2]?.rows[0]?.locked).toBe(true);
  });

  it("lists the others with the reason and leaves out files no longer listed", () => {
    expect(choices.different).toEqual([{ path: "/m/Other.mkv", name: "Other.mkv", reason: "2 audio tracks instead of 3" }]);
  });

  it("chooses every fitting file that is not locked", () => {
    expect(selectable(choices)).toEqual(["/m/Film A.mkv", "/m/Film B.mkv", "/s/Show.S01E01.mkv"]);
  });
});

describe("describeApplied", () => {
  it("says how many changes went to how many files and which were left out", () => {
    expect(describeApplied({ applied: 3, skipped: [] }, 2)).toBe("Applied 2 changes to 3 files.");
    expect(
      describeApplied({ applied: 1, skipped: [{ path: "/s/E02.mkv", reason: "Waits for or is in a remux" }] }, 1),
    ).toBe("Applied 1 change to 1 file. Left out: E02.mkv (Waits for or is in a remux)");
    expect(describeApplied({ applied: 0, skipped: [] }, 1)).toBe("No files changed.");
  });
});
