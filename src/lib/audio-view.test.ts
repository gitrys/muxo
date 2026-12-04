import { describe, expect, it } from "vitest";
import type { AlignPoint, AlignResult_Serialize } from "@/bindings";
import {
  bucketsFor,
  centerOn,
  chartScale,
  clampView,
  dragOffset,
  fitLine,
  formatClock,
  MAX_BUCKETS,
  otherRange,
  overviewSuffices,
  panBy,
  pointLabel,
  toMs,
  toPx,
  wholeView,
  zoomAround,
} from "./audio-view";

function point(atMs: number, offsetMs: number, used = true, confidence: number | null = 2): AlignPoint {
  return { atMs, offsetMs, used, confidence };
}

function result(extra: Partial<AlignResult_Serialize> = {}): AlignResult_Serialize {
  return {
    verdict: "constant",
    offsetMs: 6011,
    ratio: 1,
    frameRates: null,
    points: [point(60_000, 6010), point(120_000, 6012), point(180_000, 6011)],
    referenceMs: 1_680_000,
    otherMs: 1_690_000,
    ...extra,
  };
}

describe("views", () => {
  it("keeps the view inside the reference and at least 2 s wide", () => {
    expect(clampView({ fromMs: -500, spanMs: 10_000 }, 60_000)).toEqual({ fromMs: 0, spanMs: 10_000 });
    expect(clampView({ fromMs: 58_000, spanMs: 10_000 }, 60_000)).toEqual({ fromMs: 50_000, spanMs: 10_000 });
    expect(clampView({ fromMs: 1000, spanMs: 100 }, 60_000)).toEqual({ fromMs: 1000, spanMs: 2000 });
    expect(clampView({ fromMs: 0, spanMs: 999_999 }, 60_000)).toEqual({ fromMs: 0, spanMs: 60_000 });
    // A reference shorter than 2 s is shown whole.
    expect(clampView({ fromMs: 0, spanMs: 100 }, 1500)).toEqual({ fromMs: 0, spanMs: 1500 });
  });

  it("centres on a point and zooms around the mouse", () => {
    expect(wholeView(60_000)).toEqual({ fromMs: 0, spanMs: 60_000 });
    expect(centerOn(30_000, 10_000, 60_000)).toEqual({ fromMs: 25_000, spanMs: 10_000 });
    expect(centerOn(1000, 10_000, 60_000)).toEqual({ fromMs: 0, spanMs: 10_000 });
    expect(centerOn(1000, null, 60_000)).toEqual({ fromMs: 0, spanMs: 60_000 });
    // The time under the mouse (a quarter in) stays a quarter in.
    expect(zoomAround({ fromMs: 20_000, spanMs: 20_000 }, 25_000, 0.5, 60_000)).toEqual({
      fromMs: 22_500,
      spanMs: 10_000,
    });
    expect(panBy({ fromMs: 20_000, spanMs: 10_000 }, 0.5, 60_000)).toEqual({ fromMs: 25_000, spanMs: 10_000 });
    expect(panBy({ fromMs: 2000, spanMs: 10_000 }, -0.5, 60_000)).toEqual({ fromMs: 0, spanMs: 10_000 });
  });

  it("reads the second track where the offset puts it", () => {
    // Delayed by 6 s: at 10 s of the reference it plays its own 4 s.
    expect(otherRange({ fromMs: 10_000, spanMs: 2000 }, 6000)).toEqual({ fromMs: 4000, toMs: 6000 });
    expect(otherRange({ fromMs: 0, spanMs: 2000 }, -1250)).toEqual({ fromMs: 1250, toMs: 3250 });
  });

  it("asks for a slice a pixel, a sample each at least", () => {
    expect(bucketsFor(800.7, 10_000)).toBe(800);
    expect(bucketsFor(9000, 3_600_000)).toBe(MAX_BUCKETS);
    expect(bucketsFor(800, 50)).toBe(400);
    expect(bucketsFor(0, 10_000)).toBe(1);
  });

  it("draws from the overview only while it is fine enough", () => {
    // An hour in 2000 slices: 1.8 s each.
    expect(overviewSuffices(3_600_000, 1600, 3_600_000)).toBe(true);
    expect(overviewSuffices(60_000, 800, 3_600_000)).toBe(false);
  });

  it("maps times to pixels and back", () => {
    const view = { fromMs: 10_000, spanMs: 2000 };
    expect(toPx(11_000, view, 800)).toBe(400);
    expect(toPx(9000, view, 800)).toBe(-400);
    expect(toMs(400, view, 800)).toBe(11_000);
    expect(toMs(400, view, 0)).toBe(10_000);
  });

  it("turns a drag into whole milliseconds", () => {
    // 100 px of 1000 px showing 10 s: 1 s later.
    expect(dragOffset(6011, 100, 1000, 10_000)).toBe(7011);
    expect(dragOffset(6011, -3, 1000, 2000)).toBe(6005);
    expect(dragOffset(6011, 50, 0, 2000)).toBe(6011);
  });
});

describe("labels", () => {
  it("writes clock times", () => {
    expect(formatClock(0)).toBe("0:00.000");
    expect(formatClock(751_200)).toBe("12:31.200");
    expect(formatClock(3_751_200)).toBe("1:02:31.200");
    expect(formatClock(-5)).toBe("0:00.000");
  });

  it("names a point by its time, offset and state", () => {
    expect(pointLabel(point(750_000, 6010))).toBe("12:30.000 · +6.010 s · on the line");
    expect(pointLabel(point(750_000, -200, false))).toBe("12:30.000 · −0.200 s · off the line");
    expect(pointLabel(point(750_000, 0, false, 1.1))).toBe("12:30.000 · 0.000 s · unsure");
    // No runner-up at all comes as null: sure.
    expect(pointLabel(point(750_000, 0, false, null))).toBe("12:30.000 · 0.000 s · off the line");
  });
});

describe("offset chart", () => {
  it("fits a line through points", () => {
    expect(fitLine([])).toBeNull();
    expect(fitLine([point(1000, 50)])).toEqual({ atZeroMs: 50, slope: 0 });
    const fit = fitLine([point(0, 100), point(1000, 140), point(2000, 180)]);
    expect(fit?.atZeroMs).toBeCloseTo(100);
    expect(fit?.slope).toBeCloseTo(0.04);
  });

  it("spans the agreeing points, at least 0.2 s, with the flat line of a constant offset", () => {
    const scale = chartScale(result(), 6011);
    expect(scale.lowMs).toBeLessThanOrEqual(5911);
    expect(scale.highMs).toBeGreaterThanOrEqual(6111);
    expect(scale.highMs - scale.lowMs).toBeLessThan(300);
    expect(scale.line).toEqual({ startMs: 6011, endMs: 6011 });
    expect(scale.fieldMs).toBe(6011);
    expect(scale.durationMs).toBe(1_680_000);
    expect(scale.points.every((p) => p.clipped === null)).toBe(true);
  });

  it("holds outliers at the edge and leaves out a field offset far off", () => {
    const scale = chartScale(
      result({ points: [point(60_000, 6010), point(120_000, 6012), point(180_000, 90_000, false)] }),
      -4000,
    );
    expect(scale.points.map((p) => p.clipped)).toEqual([null, null, "above"]);
    expect(scale.fieldMs).toBeNull();
    expect(scale.highMs).toBeLessThan(7000);
  });

  it("draws the sloped line of another speed, and none when unsure", () => {
    const tempo = chartScale(
      result({ verdict: "tempo", points: [point(0, 0), point(600_000, 25_000), point(1_200_000, 50_000)] }),
      null,
    );
    expect(tempo.line?.startMs).toBeCloseTo(0);
    expect(tempo.line?.endMs).toBeCloseTo(70_000);
    const unsure = chartScale(
      result({ verdict: "unsure", points: [point(0, 500, false, 1.1), point(60_000, 9000, false, 1.6)] }),
      null,
    );
    expect(unsure.line).toBeNull();
    // Without agreeing points the sure ones set the range.
    expect(unsure.points.map((p) => p.clipped)).toEqual(["below", null]);
  });
});
