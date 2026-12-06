import { describe, expect, it } from "vitest";
import {
  EMPTY_HISTORY,
  HISTORY_LIMIT,
  jumped,
  lastPlace,
  placeForTrack,
  placeHere,
  placeName,
  wentBack,
  wentForward,
  type Place,
} from "./navigation";

const file: Place = {
  tab: "main",
  view: "files",
  path: "/a.mkv",
  track: { trackId: 3, openRow: true },
  dialog: null,
  group: null,
};
const tools: Place = { tab: "main", view: "tools", anchor: null };
const tmdb: Place = { tab: "settings", page: "tmdb", anchor: "tmdb-key" };

describe("jumps", () => {
  it("goes back to where a link was followed, and forward to where it went", () => {
    const history = jumped(EMPTY_HISTORY, file);
    const back = wentBack(history, tmdb);
    expect(back?.to).toEqual(file);
    const forward = back && wentForward(back.history, file);
    expect(forward?.to).toEqual(tmdb);
    expect(forward && wentBack(forward.history, tmdb)?.to).toEqual(file);
  });

  it("goes back step by step through several links", () => {
    const history = jumped(jumped(EMPTY_HISTORY, file), tools);
    const first = wentBack(history, tmdb);
    expect(first?.to).toEqual(tools);
    expect(first && wentBack(first.history, tools)?.to).toEqual(file);
  });

  it("drops the way forward when a new link is followed after going back", () => {
    const back = wentBack(jumped(EMPTY_HISTORY, file), tmdb);
    expect(back && jumped(back.history, file).forward).toEqual([]);
  });

  it("has nowhere to go without links followed", () => {
    expect(wentBack(EMPTY_HISTORY, file)).toBeNull();
    expect(wentForward(EMPTY_HISTORY, file)).toBeNull();
  });

  it("keeps only the newest places", () => {
    let history = EMPTY_HISTORY;
    for (let i = 0; i < HISTORY_LIMIT + 5; i++) history = jumped(history, { ...file, track: { trackId: i, openRow: true } });
    expect(history.back).toHaveLength(HISTORY_LIMIT);
    expect(lastPlace(history.back)).toEqual({ ...file, track: { trackId: HISTORY_LIMIT + 4, openRow: true } });
  });
});

describe("names of places", () => {
  const names = (path: string) => (path === "/a.mkv" ? "Alien" : null);

  it("names a file by its title, Main when it is gone or none was open", () => {
    expect(placeName(file, names)).toBe("Alien");
    expect(placeName({ ...file, path: "/gone.mkv" }, names)).toBe("Main");
    expect(placeName({ ...file, path: null }, names)).toBe("Main");
    const groups = (id: string) => (id === "season:show:9" ? "Show · Season 09" : null);
    expect(placeName({ ...file, group: "season:show:9" }, names, groups)).toBe("Show · Season 09");
    expect(placeName({ ...file, group: "season:gone:1" }, names, groups)).toBe("Alien");
  });

  it("names the tools and the settings", () => {
    expect(placeName(tools, names)).toBe("Tools");
    expect(placeName(tmdb, names)).toBe("Settings");
  });

  it("names the Subtitles and Online subtitles tabs", () => {
    expect(placeName({ tab: "subtitles" }, names)).toBe("Subtitles");
    expect(placeName({ tab: "online" }, names)).toBe("Online subtitles");
    expect(placeName({ tab: "audio" }, names)).toBe("Audio sync");
  });
});

describe("where the user is", () => {
  it("is the tab, not the view Main keeps meanwhile", () => {
    // Main showed the tools before the user went to another tab.
    expect(placeHere("subtitles", "tools", "profiles", "/a.mkv")).toEqual({ tab: "subtitles" });
    expect(placeHere("online", "tools", "profiles", "/a.mkv")).toEqual({ tab: "online" });
    expect(placeHere("audio", "tools", "profiles", "/a.mkv")).toEqual({ tab: "audio" });
    expect(placeHere("settings", "tools", "tmdb", "/a.mkv")).toEqual({ tab: "settings", page: "tmdb", anchor: null });
  });

  it("is the tools or the open file in Main", () => {
    expect(placeHere("main", "tools", "profiles", "/a.mkv")).toEqual(tools);
    expect(placeHere("main", "files", "profiles", "/a.mkv")).toEqual({ ...file, track: null });
  });

  it("keeps the series or season shown instead of a file (D126)", () => {
    expect(placeHere("main", "files", "profiles", null, "season:show:9")).toEqual({
      ...file,
      path: null,
      track: null,
      group: "season:show:9",
    });
  });

  it("leads back to a tab a link was followed from", () => {
    const history = jumped(EMPTY_HISTORY, { tab: "subtitles" });
    expect(wentBack(history, file)?.to).toEqual({ tab: "subtitles" });
  });
});

describe("Show in Main (UI audit P8)", () => {
  const track = { trackId: 4, openRow: false };
  const season = { id: "season:show:1", paths: ["/a.mkv", "/b.mkv"] };

  it("stays in the season Main shows when the file is one of it", () => {
    expect(placeForTrack("/b.mkv", track, season)).toEqual({
      tab: "main",
      view: "files",
      path: "/b.mkv",
      track,
      dialog: null,
      group: "season:show:1",
    });
  });

  it("shows the file alone when it is not in the shown group, or none is shown", () => {
    expect(placeForTrack("/c.mkv", track, season).group).toBeNull();
    expect(placeForTrack("/a.mkv", track, null).group).toBeNull();
  });
});
