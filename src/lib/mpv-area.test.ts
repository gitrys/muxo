import { describe, expect, it } from "vitest";
import { HIDDEN, overlaps, placeOf, type Box } from "./mpv-area";

const box = (left: number, top: number, width: number, height: number): Box => ({
  left,
  top,
  width,
  height,
  right: left + width,
  bottom: top + height,
});

const view = box(0, 100, 1000, 800);
const place = box(20, 120, 640, 360);

describe("placeOf", () => {
  it("gives the place in physical pixels while the tab shows all of it", () => {
    expect(placeOf(place, view, [], false, 1.5)).toEqual({ x: 30, y: 180, width: 960, height: 540, covered: false });
  });

  it("hides mpv when the place is scrolled half away or has no size", () => {
    expect(placeOf(box(20, 700, 640, 360), view, [], false, 1)).toEqual(HIDDEN);
    expect(placeOf(box(20, 60, 640, 360), view, [], false, 1)).toEqual(HIDDEN);
    expect(placeOf(box(0, 0, 0, 0), view, [], false, 1)).toEqual(HIDDEN);
  });

  it("steps aside while a dropdown, menu or message lies over the place, not beside it", () => {
    const dropdown = box(600, 400, 300, 200);
    const message = box(700, 850, 380, 60);
    expect(placeOf(place, view, [dropdown], false, 1).covered).toBe(true);
    expect(placeOf(place, view, [message], false, 1).covered).toBe(false);
  });

  it("steps aside while a dialog is open, wherever it is", () => {
    expect(placeOf(place, view, [], true, 1).covered).toBe(true);
  });
});

describe("overlaps", () => {
  it("counts touching edges as apart", () => {
    expect(overlaps(box(0, 0, 10, 10), box(10, 0, 10, 10))).toBe(false);
    expect(overlaps(box(0, 0, 10, 10), box(9, 9, 10, 10))).toBe(true);
  });
});
