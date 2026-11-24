import { describe, expect, it } from "vitest";
import { describeStepped, historyKeyAction } from "./history";

const key = (k: string, mods: { ctrl?: boolean; shift?: boolean; alt?: boolean } = {}) => ({
  key: k,
  ctrlKey: mods.ctrl ?? false,
  metaKey: false,
  shiftKey: mods.shift ?? false,
  altKey: mods.alt ?? false,
  defaultPrevented: false,
});

describe("historyKeyAction", () => {
  const button = { tagName: "BUTTON" };

  it("undoes with Ctrl+Z and redoes with Ctrl+Y or Ctrl+Shift+Z", () => {
    expect(historyKeyAction(key("z", { ctrl: true }), button, false)).toBe("undo");
    expect(historyKeyAction(key("Z", { ctrl: true, shift: true }), button, false)).toBe("redo");
    expect(historyKeyAction(key("y", { ctrl: true }), button, false)).toBe("redo");
    expect(historyKeyAction(key("z"), button, false)).toBeNull();
    expect(historyKeyAction(key("z", { ctrl: true, alt: true }), button, false)).toBeNull();
  });

  it("leaves Ctrl+Z to text fields, open dialogs and menus, and handlers before it", () => {
    expect(historyKeyAction(key("z", { ctrl: true }), { tagName: "INPUT", type: "text" }, false)).toBeNull();
    expect(historyKeyAction(key("z", { ctrl: true }), { tagName: "TEXTAREA" }, false)).toBeNull();
    expect(historyKeyAction(key("z", { ctrl: true }), { tagName: "INPUT", type: "checkbox" }, false)).toBe("undo");
    expect(historyKeyAction(key("z", { ctrl: true }), button, true)).toBeNull();
    expect(historyKeyAction({ ...key("z", { ctrl: true }), defaultPrevented: true }, button, false)).toBeNull();
    expect(historyKeyAction(key("z", { ctrl: true }), null, false)).toBe("undo");
  });
});

describe("describeStepped", () => {
  it("names the change and the files left out", () => {
    expect(describeStepped({ label: "Change audio track 2 · a.mkv", paths: ["/a.mkv"], skipped: [] }, "undo")).toBe(
      "Undone: Change audio track 2 · a.mkv",
    );
    expect(
      describeStepped(
        { label: "Apply 2 changes to 3 files", paths: [], skipped: [{ path: "D:\\b.mkv", reason: "No longer in the list" }] },
        "redo",
      ),
    ).toBe("Redone: Apply 2 changes to 3 files. Left out: b.mkv (No longer in the list)");
  });
});
