import { describe, expect, it } from "vitest";
import {
  AUDIO_SYNC_LEGEND,
  AUDIO_SYNC_LINES,
  AUDIO_SYNC_SHORTCUTS,
  FILE_LIST_SHORTCUTS,
  SHORTCUT_OVERVIEW,
  actionOf,
  ariaShortcuts,
  shownKeys,
  type KeyLike,
} from "./shortcuts";

const key = (k: string, mods: Partial<Omit<KeyLike, "key">> = {}): KeyLike => ({
  key: k,
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...mods,
});

describe("file list keys", () => {
  it("moves, extends, selects all, clears and removes", () => {
    expect(actionOf(FILE_LIST_SHORTCUTS, key("ArrowUp"))).toBe("previous");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("ArrowDown"))).toBe("next");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("ArrowUp", { shiftKey: true }))).toBe("extendUp");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("ArrowDown", { shiftKey: true }))).toBe("extendDown");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("a", { ctrlKey: true }))).toBe("selectAll");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("A", { metaKey: true }))).toBe("selectAll");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("Escape"))).toBe("clearSelection");
    expect(actionOf(FILE_LIST_SHORTCUTS, key("Delete"))).toBe("remove");
  });

  it("leaves other keys to the browser", () => {
    expect(actionOf(FILE_LIST_SHORTCUTS, key("a"))).toBeNull();
    expect(actionOf(FILE_LIST_SHORTCUTS, key("Delete", { shiftKey: true }))).toBeNull();
  });

  it("names its keys for screen readers and the overview", () => {
    expect(ariaShortcuts(FILE_LIST_SHORTCUTS)).toBe(
      "ArrowUp ArrowDown Shift+ArrowUp Shift+ArrowDown Control+A Escape Delete",
    );
    expect(shownKeys({ key: "a", ctrl: true })).toEqual(["Ctrl", "A"]);
    expect(shownKeys({ key: "ArrowUp", alt: true })).toEqual(["Alt", "↑"]);
  });
});

describe("overview", () => {
  it("lists every key of the file list, and the track table has no row keys (D47)", () => {
    const areas = SHORTCUT_OVERVIEW.map((group) => group.area);
    expect(areas).toContain("File list");
    expect(areas.filter((area) => area.startsWith("Track table"))).toEqual([]);
    const fileList = SHORTCUT_OVERVIEW.find((group) => group.area === "File list");
    expect(fileList?.lines.length).toBe(FILE_LIST_SHORTCUTS.length + 2);
  });
});

describe("audio sync keys (D147)", () => {
  const act = (k: string, mods: Partial<Omit<KeyLike, "key">> = {}) => actionOf(AUDIO_SYNC_SHORTCUTS, key(k, mods));

  it("knows the keys of the test script by the character typed", () => {
    expect(act(" ")).toBe("play");
    expect(act("ArrowLeft")).toBe("back");
    expect(act("ArrowUp")).toBe("farAhead");
    expect(act("1")).toBe("hearReference");
    expect(act("3")).toBe("hearBoth");
    expect(act("l")).toBe("loop");
    expect(act("L", { shiftKey: true })).toBe("loop");
    expect(act(",")).toBe("minus10");
    expect(act(".")).toBe("plus10");
    // German keyboard: ; and : are Shift+, and Shift+., [ and ] are AltGr+8 and AltGr+9.
    expect(act(";", { shiftKey: true })).toBe("minus1");
    expect(act(":", { shiftKey: true })).toBe("plus1");
    expect(act("[", { ctrlKey: true, altKey: true })).toBe("minus100");
    expect(act("]", { ctrlKey: true, altKey: true })).toBe("plus100");
  });

  it("leaves Ctrl or Alt alone, and other keys, to others", () => {
    expect(act(".", { ctrlKey: true })).toBeNull();
    expect(act("1", { altKey: true })).toBeNull();
    expect(act("ArrowLeft", { shiftKey: true })).toBeNull();
    expect(act(" ", { ctrlKey: true })).toBeNull();
    expect(act("4")).toBeNull();
  });

  it("shows every key once in the legend and in the overview", () => {
    const listed = AUDIO_SYNC_LEGEND.flatMap((line) => line.actions);
    expect([...listed].sort()).toEqual(AUDIO_SYNC_SHORTCUTS.map((s) => s.action).sort());
    expect(AUDIO_SYNC_LINES[0].keys).toEqual([["Space"]]);
    expect(AUDIO_SYNC_LINES.find((line) => line.description.includes("1 ms"))?.keys).toEqual([[";"], [":"]]);
    expect(SHORTCUT_OVERVIEW.some((group) => group.area.startsWith("Audio sync") && group.lines === AUDIO_SYNC_LINES)).toBe(
      true,
    );
  });
});
