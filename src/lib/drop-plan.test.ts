import { describe, expect, it } from "vitest";
import type { DragItem, DragKind } from "./app-drag";
import { acceptsDrop, describeDrag, dropPlan } from "./drop-plan";

const item = (name: string, kind: DragKind): DragItem => ({ path: `/media/${name}`, name, kind });
const video = item("Film.mkv", "video");
const folder = item("Season 1", "directory");
const subtitle = item("Film.de.srt", "subtitle");
const file = { kind: "file" as const, path: "/media/Open.mkv", locked: false };

describe("dropPlan", () => {
  it("adds videos and folders dropped on the list", () => {
    const plan = dropPlan([video, folder], { kind: "list" });
    expect(plan).toEqual({
      addPaths: ["/media/Film.mkv", "/media/Season 1"],
      subtitlesTo: null,
      subtitles: [],
      toSeason: null,
    });
    expect(acceptsDrop(plan)).toBe(true);
  });

  it("does not take subtitles on the list as such", () => {
    const plan = dropPlan([subtitle], { kind: "list" });
    expect(plan.subtitlesTo).toBeNull();
    expect(acceptsDrop(plan)).toBe(false);
  });

  it("gives subtitles to the file they land on", () => {
    expect(dropPlan([subtitle], file)).toEqual({
      addPaths: [],
      subtitlesTo: "/media/Open.mkv",
      subtitles: ["/media/Film.de.srt"],
      toSeason: null,
    });
  });

  it("splits a mixed drop: subtitles to the file, videos and folders into the list", () => {
    const plan = dropPlan([video, subtitle, folder], file);
    expect(plan.addPaths).toEqual(["/media/Film.mkv", "/media/Season 1"]);
    expect(plan.subtitles).toEqual(["/media/Film.de.srt"]);
    expect(plan.subtitlesTo).toBe("/media/Open.mkv");
  });

  it("gives no subtitles to a file in a remux, but still adds videos", () => {
    const locked = { ...file, locked: true };
    expect(acceptsDrop(dropPlan([subtitle], locked))).toBe(false);
    const plan = dropPlan([subtitle, video], locked);
    expect(plan.subtitlesTo).toBeNull();
    expect(plan.addPaths).toEqual(["/media/Film.mkv"]);
    expect(acceptsDrop(plan)).toBe(true);
  });
});

describe("describeDrag", () => {
  it("names one entry, else counts them by kind", () => {
    expect(describeDrag([subtitle])).toBe("Film.de.srt");
    expect(describeDrag([subtitle, subtitle])).toBe("2 subtitles");
    expect(describeDrag([video, video, video])).toBe("3 videos");
    expect(describeDrag([folder, folder])).toBe("2 folders");
    expect(describeDrag([video, subtitle])).toBe("2 items");
  });
});

describe("dropPlan on a season heading (D60)", () => {
  it("sends subtitles to the season's dialog and the rest to the list", () => {
    const plan = dropPlan(
      [
        { path: "D:/subs/Show.S02E01.srt", name: "Show.S02E01.srt", kind: "subtitle" },
        { path: "D:/films/Film.mkv", name: "Film.mkv", kind: "video" },
      ],
      { kind: "season", id: "season:show:2" },
    );
    expect(plan.toSeason).toEqual({ id: "season:show:2", subtitles: ["D:/subs/Show.S02E01.srt"] });
    expect(plan.subtitlesTo).toBeNull();
    expect(plan.addPaths).toEqual(["D:/films/Film.mkv"]);
    expect(acceptsDrop(plan)).toBe(true);
  });
});
