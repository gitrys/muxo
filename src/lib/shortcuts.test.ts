import { describe, expect, it } from "vitest";
import { FILE_LIST_SHORTCUTS, SHORTCUT_OVERVIEW, actionOf, ariaShortcuts, shownKeys, type KeyLike } from "./shortcuts";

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
