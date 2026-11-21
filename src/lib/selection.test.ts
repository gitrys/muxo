import { describe, expect, it } from "vitest";
import { EMPTY_SELECTION, nextSelection, pruneSelection, targetsFor } from "./selection";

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

describe("targetsFor and pruneSelection", () => {
  const selection = { ids: new Set(["a", "c"]), anchor: "c" };

  it("an action on a selected file applies to the whole selection", () => {
    expect(targetsFor(selection, "a").sort()).toEqual(["a", "c"]);
    expect(targetsFor(selection, "b")).toEqual(["b"]);
    expect(targetsFor({ ids: new Set(["a"]), anchor: "a" }, "a")).toEqual(["a"]);
  });

  it("removed files leave the selection", () => {
    const pruned = pruneSelection(selection, new Set(["a", "b"]));
    expect([...pruned.ids]).toEqual(["a"]);
    expect(pruned.anchor).toBeNull();
    expect(pruneSelection(selection, new Set(order))).toBe(selection);
  });
});
