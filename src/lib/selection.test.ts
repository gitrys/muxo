import { describe, expect, it } from "vitest";
import { EMPTY_SELECTION, forgetRemoved, keyboardTargets, nextSelection, pruneSelection, pointerTargets, removedPaths, successorAfterRemoval } from "./selection";

const order = ["a", "b", "c", "d"];
const none = { ctrl: false, shift: false };
const ctrl = { ctrl: true, shift: false };
const shift = { ctrl: false, shift: true };

describe("nextSelection", () => {
  it("a plain click clears the selection and sets the anchor", () => {
    expect(nextSelection({ ids: new Set(["a", "b"]), anchor: "a" }, "a", "c", none, order)).toEqual({
      ids: new Set(),
      anchor: "c",
    });
  });

  it("Ctrl adds the current file first, then toggles", () => {
    const one = nextSelection(EMPTY_SELECTION, "a", "c", ctrl, order);
    expect([...one.ids].sort()).toEqual(["a", "c"]);
    const two = nextSelection(one, "a", "a", ctrl, order);
    expect([...two.ids]).toEqual(["c"]);
  });

  it("Shift selects the range from the anchor in screen order, both ways", () => {
    const anchored = nextSelection(EMPTY_SELECTION, null, "b", none, order);
    expect([...nextSelection(anchored, "b", "d", shift, order).ids]).toEqual(["b", "c", "d"]);
    expect([...nextSelection(anchored, "b", "a", shift, order).ids]).toEqual(["a", "b"]);
  });

  it("Shift on a file that is not visible selects only that file", () => {
    expect([...nextSelection(EMPTY_SELECTION, "a", "x", shift, order).ids]).toEqual(["x"]);
  });
});

describe("pointerTargets, keyboardTargets and pruneSelection", () => {
  const selection = { ids: new Set(["a", "c"]), anchor: "c" };

  it("an action on a selected file applies to the whole selection", () => {
    expect(pointerTargets(selection, "a").sort()).toEqual(["a", "c"]);
    expect(pointerTargets(selection, "b")).toEqual(["b"]);
    expect(pointerTargets({ ids: new Set(["a"]), anchor: "a" }, "a")).toEqual(["a"]);
  });

  it("a key acts on the selected rows, not on the row just taken out of the selection", () => {
    // Ctrl+click on "b" took it out; the keyboard stays on it.
    expect(keyboardTargets(selection, "b", order)).toEqual(["a", "c"]);
    expect(keyboardTargets({ ids: new Set(["a"]), anchor: "b" }, "b", order)).toEqual(["a"]);
    expect(keyboardTargets(EMPTY_SELECTION, "b", order)).toEqual(["b"]);
  });

  it("a key leaves out selected rows that are not shown", () => {
    expect(keyboardTargets(selection, "a", ["a", "b"])).toEqual(["a"]);
    expect(keyboardTargets(selection, "b", ["b", "d"])).toEqual(["b"]);
  });

  it("removed files leave the selection", () => {
    const pruned = pruneSelection(selection, new Set(["a", "b"]));
    expect([...pruned.ids]).toEqual(["a"]);
    expect(pruned.anchor).toBeNull();
    expect(pruneSelection(selection, new Set(order))).toBe(selection);
  });
});

describe("forgetRemoved", () => {
  const all = ["a", "b", "c"];
  const files = (paths: string[]) => paths.map((path) => ({ path }));

  it("forgets files that left, so they do not come back selected when added again", () => {
    const selected = { ids: new Set(all), anchor: "a" };
    const afterRemove = forgetRemoved("b", selected, removedPaths(files(all), []));
    expect(afterRemove.current).toBeNull();
    expect(afterRemove.selection.ids.size).toBe(0);
    expect(afterRemove.selection.anchor).toBeNull();
    // The same files are added again: nothing is selected, so the first new one gets shown.
    const again = forgetRemoved(afterRemove.current, afterRemove.selection, removedPaths([], files(all)));
    expect(again.current).toBeNull();
    expect(again.selection.ids.size).toBe(0);
  });

  it("keeps what is still listed", () => {
    const selected = { ids: new Set(all), anchor: "c" };
    const kept = forgetRemoved("a", selected, removedPaths(files(all), files(["a", "c"])));
    expect(kept.current).toBe("a");
    expect([...kept.selection.ids]).toEqual(["a", "c"]);
    expect(kept.selection.anchor).toBe("c");
  });

  it("keeps a file just added that the list does not show yet", () => {
    // An older list arrives after the new file was chosen: it was never listed, so it stays.
    const kept = forgetRemoved("new", { ids: new Set(), anchor: "new" }, removedPaths(files(all), files(all)));
    expect(kept.current).toBe("new");
    expect(kept.selection.anchor).toBe("new");
  });

  it("changes nothing while no file left", () => {
    const selected = { ids: new Set(["a"]), anchor: "a" };
    expect(forgetRemoved("a", selected, new Set()).selection).toBe(selected);
  });
});

describe("successorAfterRemoval", () => {
  const order = ["a", "b", "c", "d"];
  it("takes the first row after the removed ones", () => {
    expect(successorAfterRemoval(order, ["b"])).toBe("c");
    expect(successorAfterRemoval(order, ["b", "c"])).toBe("d");
  });
  it("falls back to the row before when nothing follows", () => {
    expect(successorAfterRemoval(order, ["d"])).toBe("c");
    expect(successorAfterRemoval(order, ["c", "d"])).toBe("b");
  });
  it("is null when no row stays or nothing was shown", () => {
    expect(successorAfterRemoval(order, order)).toBeNull();
    expect(successorAfterRemoval(order, ["x"])).toBeNull();
  });
});
