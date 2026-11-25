import { describe, expect, it } from "vitest";
import { ZOOM, createWheelStepper, nextZoom, zoomKeyOf, zoomLimit } from "./zoom";

/** The backend's limits, read from its source: the frontend must not offer what it refuses. */
const SETTINGS_RS = import.meta.glob<string>("../../core/src/settings.rs", {
  query: "?raw",
  import: "default",
  eager: true,
})["../../core/src/settings.rs"];

const key = (k: string, mods: { ctrl?: boolean; alt?: boolean; shift?: boolean; meta?: boolean } = { ctrl: true }) => ({
  key: k,
  ctrlKey: mods.ctrl ?? false,
  altKey: mods.alt ?? false,
  shiftKey: mods.shift ?? false,
  metaKey: mods.meta ?? false,
});

describe("zoom limits", () => {
  it("match ZOOM_MIN, ZOOM_MAX and ZOOM_DEFAULT of the backend", () => {
    const constant = (name: string) => Number(new RegExp(`pub const ${name}: u16 = (\\d+);`).exec(SETTINGS_RS ?? "")?.[1]);
    expect([constant("ZOOM_MIN"), constant("ZOOM_MAX"), constant("ZOOM_DEFAULT")]).toEqual([
      ZOOM.min,
      ZOOM.max,
      ZOOM.default,
    ]);
  });
});

describe("nextZoom", () => {
  it("steps by 5 and snaps to the grid", () => {
    expect(nextZoom(100, "in")).toBe(105);
    expect(nextZoom(100, "out")).toBe(95);
    expect(nextZoom(103, "in")).toBe(105);
    expect(nextZoom(103, "out")).toBe(100);
  });

  it("stays inside 70 to 130", () => {
    expect(nextZoom(130, "in")).toBe(130);
    expect(nextZoom(70, "out")).toBe(70);
    expect(nextZoom(150, "out")).toBe(130);
  });

  it("names the limit it is at", () => {
    expect([zoomLimit(130), zoomLimit(70), zoomLimit(100)]).toEqual(["max", "min", null]);
  });
});

describe("zoomKeyOf", () => {
  it("zooms with Ctrl + plus / minus and resets with Ctrl + 0", () => {
    expect(zoomKeyOf(key("+"))).toBe("in");
    expect(zoomKeyOf(key("+", { ctrl: true, shift: true }))).toBe("in");
    expect(zoomKeyOf(key("="))).toBe("in");
    expect(zoomKeyOf(key("-"))).toBe("out");
    expect(zoomKeyOf(key("0"))).toBe("reset");
    expect(zoomKeyOf(key("0", { meta: true }))).toBe("reset");
  });

  it("ignores the keys without Ctrl, with Alt (AltGr) and other keys", () => {
    expect(zoomKeyOf(key("+", {}))).toBeNull();
    expect(zoomKeyOf(key("0", { ctrl: true, alt: true }))).toBeNull();
    expect(zoomKeyOf(key("a"))).toBeNull();
  });
});

describe("createWheelStepper", () => {
  it("takes one notch as one step, up zooms in", () => {
    const step = createWheelStepper();
    expect(step(-100, 0, 0)).toBe("in");
    expect(step(100, 0, 10)).toBe("out");
    expect(step(3, 1, 20)).toBe("out");
  });

  it("sums small touchpad deltas to one step", () => {
    const step = createWheelStepper();
    expect(step(-40, 0, 0)).toBeNull();
    expect(step(-40, 0, 10)).toBeNull();
    expect(step(-40, 0, 20)).toBe("in");
  });

  it("starts a new sum after a pause, so a leftover adds no step", () => {
    const step = createWheelStepper();
    expect(step(-40, 0, 0)).toBeNull();
    expect(step(-40, 0, 10)).toBeNull();
    // Without the pause rule the sum would be -120 here, one step in.
    expect(step(-40, 0, 1000)).toBeNull();
  });

  it("starts a new sum when the direction turns", () => {
    const step = createWheelStepper();
    expect(step(-40, 0, 0)).toBeNull();
    expect(step(-40, 0, 10)).toBeNull();
    expect(step(40, 0, 20)).toBeNull();
    expect(step(40, 0, 30)).toBeNull();
    // Without the turn rule the sum would be +40 here, no step.
    expect(step(40, 0, 40)).toBe("out");
  });
});
