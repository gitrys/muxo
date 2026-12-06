import { describe, expect, it } from "vitest";
import { formatFrameRate } from "./frame-rate";

describe("formatFrameRate", () => {
  // Frame durations as mkvmerge writes them for these rates (measured on clips made by ffmpeg).
  it.each([
    [41_708_333, "23.976 fps"],
    [41_666_666, "24 fps"],
    [41_666_667, "24 fps"],
    [40_000_000, "25 fps"],
    [33_366_666, "29.97 fps"],
    [20_000_000, "50 fps"],
    [16_683_333, "59.94 fps"],
    [8_341_666, "119.88 fps"],
  ])("shows %i ns per frame as %s", (ns, label) => {
    expect(formatFrameRate(ns)).toBe(label);
  });

  it("shows nothing when the rate is unknown", () => {
    expect(formatFrameRate(null)).toBeNull();
    expect(formatFrameRate(undefined)).toBeNull();
    expect(formatFrameRate(0)).toBeNull();
  });
});
