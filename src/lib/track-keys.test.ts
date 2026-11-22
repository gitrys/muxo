import { describe, expect, it } from "vitest";
import { ROW_SHORTCUTS, rowAction } from "./track-keys";

const key = (k: string, mods: Partial<{ altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }> = {}) => ({
  key: k,
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...mods,
});

describe("rowAction", () => {
  it("moves between rows and to the ends", () => {
    expect(rowAction(key("ArrowUp"))).toBe("previous");
    expect(rowAction(key("ArrowDown"))).toBe("next");
    expect(rowAction(key("Home"))).toBe("first");
    expect(rowAction(key("End"))).toBe("last");
  });

  it("keeps, renames, edits the language and opens why", () => {
    expect(rowAction(key(" "))).toBe("toggleKeep");
    expect(rowAction(key("F2"))).toBe("rename");
    expect(rowAction(key("l", { ctrlKey: true }))).toBe("language");
    expect(rowAction(key("L", { metaKey: true }))).toBe("language");
    expect(rowAction(key("Enter"))).toBe("toggleWhy");
  });

  it("moves the track with Alt", () => {
    expect(rowAction(key("ArrowUp", { altKey: true }))).toBe("moveUp");
    expect(rowAction(key("ArrowDown", { altKey: true }))).toBe("moveDown");
  });

  it("leaves other combinations alone", () => {
    expect(rowAction(key("ArrowUp", { shiftKey: true }))).toBeNull();
    expect(rowAction(key(" ", { ctrlKey: true }))).toBeNull();
    expect(rowAction(key("ArrowUp", { altKey: true, ctrlKey: true }))).toBeNull();
    expect(rowAction(key("l"))).toBeNull();
    expect(rowAction(key("Delete"))).toBeNull();
  });
});

describe("ROW_SHORTCUTS", () => {
  it("names the keys of the list for screen readers, as before the list", () => {
    expect(ROW_SHORTCUTS).toBe("ArrowUp ArrowDown Home End Space F2 Control+L Alt+ArrowUp Alt+ArrowDown Enter");
  });
});
