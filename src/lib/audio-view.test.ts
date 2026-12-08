import { describe, expect, it } from "vitest";
import type { AlignPoint, AlignResult_Serialize } from "@/bindings";
import {
  bucketsFor,
  centerOn,
  chartScale,
  clampView,
  covers,
  envelope,
  fitLine,
  followCursor,
  formatClock,
  formatSpan,
  inLines,
  joinLines,
  lineAt,
  lineBars,
  markOf,
  MAX_BUCKETS,
  movedBy,
  otherRange,
  ownAt,
  placedAt,
  onsetMarks,
  onsetsLoad,
  overviewSuffices,
  panBy,
  peakOf,
  peaksLoad,
  peaksServe,
  pointLabel,
  rowAt,
  rulerTicks,
  scaledHeight,
  sliderFromSpan,
  spanFromSlider,
  toMs,
  toPx,
  wholeView,
  startView,
  keptZoom,
  widen,
  ZOOM_STEPS,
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
    speech: [],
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
    expect(otherRange({ fromMs: 10_000, spanMs: 2000 }, movedBy(6000))).toEqual({ fromMs: 4000, toMs: 6000 });
    expect(otherRange({ fromMs: 0, spanMs: 2000 }, movedBy(-1250))).toEqual({ fromMs: 1250, toMs: 3250 });
    // Stretched (D174): the track to add runs 26/25 faster, so the reference's 10.48–10.74 s show
    // its own 10–10.25 s, after 0.48 s of delay.
    const stretched = { shiftMs: 480, ratio: 26 / 25 };
    const range = otherRange({ fromMs: 10_880, spanMs: 260 }, stretched);
    expect(range.fromMs).toBeCloseTo(10_000, 6);
    expect(range.toMs).toBeCloseTo(10_250, 6);
    expect(placedAt(range.toMs, stretched)).toBeCloseTo(11_140, 6);
    expect(ownAt(placedAt(1234, stretched), stretched)).toBeCloseTo(1234, 6);
  });

  it("asks for a slice a pixel, a sample each at least", () => {
    expect(bucketsFor(800.7, 10_000)).toBe(800);
    expect(bucketsFor(20_000, 3_600_000)).toBe(MAX_BUCKETS);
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

  it("orders a marked stretch and keeps it inside the file", () => {
    expect(markOf(5000, 2000.4, 60_000)).toEqual({ fromMs: 2000, toMs: 5000 });
    expect(markOf(-300, 1000, 60_000)).toEqual({ fromMs: 0, toMs: 1000 });
    expect(markOf(59_000, 70_000, 60_000)).toEqual({ fromMs: 59_000, toMs: 60_000 });
  });
});

describe("waveform dock", () => {
  const hour = 3_600_000;

  it("loads a length on each side and keeps it while scrolling, dragging and zooming a little", () => {
    const wanted = { fromMs: 60_000, toMs: 70_000 };
    expect(widen(wanted)).toEqual({ fromMs: 50_000, toMs: 80_000 });
    expect(covers({ fromMs: 50_000, toMs: 80_000 }, { fromMs: 69_000, toMs: 79_000 })).toBe(true);
    expect(covers({ fromMs: 50_000, toMs: 80_000 }, { fromMs: 71_000, toMs: 81_000 })).toBe(false);
    // Slices as wide as asked for: three times as many over three times the length.
    const loaded = peaksLoad(wanted, 2000);
    expect(loaded).toEqual({ fromMs: 50_000, toMs: 80_000, buckets: 6000 });
    expect(peaksServe(loaded, wanted, 2000)).toBe(true);
    // A fifth further (a wheel step) and a drag of half a view: no new request.
    expect(peaksServe(loaded, { fromMs: 62_000, toMs: 72_000 }, 2000)).toBe(true);
    expect(peaksServe(loaded, { fromMs: 55_000, toMs: 65_000 }, 2000)).toBe(true);
    // Past the loaded stretch, or zoomed in more than twice: a new request.
    expect(peaksServe(loaded, { fromMs: 75_000, toMs: 85_000 }, 2000)).toBe(false);
    expect(peaksServe(loaded, { fromMs: 62_000, toMs: 66_000 }, 2000)).toBe(false);
    // Zoomed out a little, still inside: served by the slices there are.
    expect(peaksServe(loaded, { fromMs: 55_000, toMs: 75_000 }, 2000)).toBe(true);
    // At most MAX_BUCKETS, and never more slices than samples.
    expect(peaksLoad({ fromMs: 0, toMs: 100_000 }, 5000).buckets).toBe(MAX_BUCKETS);
    expect(peaksLoad({ fromMs: 0, toMs: 100 }, 800).buckets).toBe(2400);    // Onsets: widened the same, but no longer than one call reads.
    expect(onsetsLoad(wanted)).toEqual({ fromMs: 50_000, toMs: 80_000 });
    expect(onsetsLoad({ fromMs: 600_000, toMs: 720_001 })).toEqual({ fromMs: 480_001, toMs: 840_000 });
  });

  it("zooms evenly in ratio from the whole track to 2 s, and back", () => {
    expect(spanFromSlider(0, hour)).toBe(hour);
    expect(spanFromSlider(ZOOM_STEPS, hour)).toBe(2000);
    // Half way is the geometric middle: sqrt(3 600 000 × 2000) ≈ 84 853 ms.
    expect(spanFromSlider(ZOOM_STEPS / 2, hour)).toBe(84_853);
    expect(spanFromSlider(-5, hour)).toBe(hour);
    for (const value of [0, 137, 500, 999, ZOOM_STEPS]) {
      expect(sliderFromSpan(spanFromSlider(value, hour), hour)).toBe(value);
    }
    expect(sliderFromSpan(500, hour)).toBe(ZOOM_STEPS);
    // A track no longer than 2 s has only the one view.
    expect(spanFromSlider(700, 1500)).toBe(1500);
    expect(sliderFromSpan(1500, 1500)).toBe(0);
  });

  it("names the span of the zoom", () => {
    expect(formatSpan(2000)).toBe("2.0 s");
    expect(formatSpan(9_960)).toBe("10.0 s");
    expect(formatSpan(40_400)).toBe("40 s");
    expect(formatSpan(84_853)).toBe("1:25");
    expect(formatSpan(3_725_000)).toBe("1:02:05");
  });

  it("scales each track to its own loudest sample, clipped at the edge", () => {
    expect(peakOf({ min: [null, -0.23, -0.1], max: [null, 0.2, 0.05] })).toBe(0.23);
    expect(peakOf({ min: [null], max: [null] })).toBe(0);
    expect(scaledHeight(0.23, 0.23, 100)).toBe(1);
    expect(scaledHeight(-0.023, 0.23, 300)).toBeCloseTo(-0.3);
    expect(scaledHeight(0.1, 0.23, 1000)).toBe(1);
    expect(scaledHeight(-0.1, 0.23, 1000)).toBe(-1);
    expect(scaledHeight(0.1, 0, 300)).toBe(0);
  });

  it("draws the envelope as the loudness over at least 10 ms", () => {
    // Slices of 10 ms or more stand alone.
    expect(envelope([0.25, 0, null], 10)).toEqual([0.5, 0, null]);
    // 4 ms slices: three together make 12 ms; outside the track is not counted.
    const shown = envelope([0.25, 0, 0, 0.25, null], 4);
    expect(shown[0]).toBeCloseTo(Math.sqrt(0.125));
    expect(shown[1]).toBeCloseTo(Math.sqrt(0.25 / 3));
    expect(shown[2]).toBeCloseTo(Math.sqrt(0.25 / 3));
    expect(shown[3]).toBeCloseTo(Math.sqrt(0.125));
    expect(shown[4]).toBeNull();
    // 1 ms slices: eleven together.
    const fine = envelope([...Array<number>(5).fill(0), 1.1, ...Array<number>(5).fill(0)], 1);
    expect(fine[5]).toBeCloseTo(Math.sqrt(0.1));
    expect(envelope([], 4)).toEqual([]);
  });

  it("marks the onsets of a track where it lies, the strongest in view as 1", () => {
    const curve = { startMs: 1000, stepMs: 10, values: [0, 2, 8, 1, null, 0, 4, 0.5] };
    const view = { fromMs: 1000, spanMs: 100 };
    // 10 px per 10 ms; values 0, null and below a share of 0.15 are left out.
    expect(onsetMarks(curve, view, movedBy(0), 100)).toEqual([
      { x: 10, strength: 0.25 },
      { x: 20, strength: 1 },
      { x: 60, strength: 0.5 },
    ]);
    // The second track moved by +30 ms: its onsets appear 30 px later, those past the edge drop.
    expect(onsetMarks(curve, view, movedBy(30), 100)).toEqual([
      { x: 40, strength: 0.25 },
      { x: 50, strength: 1 },
      { x: 90, strength: 0.5 },
    ]);
    // 20 ms per pixel: several values in one column count once, with the strongest.
    expect(onsetMarks(curve, view, movedBy(0), 5)).toEqual([
      { x: 0, strength: 0.25 },
      { x: 1, strength: 1 },
      { x: 3, strength: 0.5 },
    ]);
    expect(onsetMarks({ startMs: 0, stepMs: 10, values: [] }, view, movedBy(0), 100)).toEqual([]);
  });

  it("spaces the ruler to the width", () => {
    const ticks = rulerTicks({ fromMs: 61_500, spanMs: 10_000 }, 1000);
    expect(ticks.map((t) => t.label)).toEqual(["1:02", "1:03", "1:04", "1:05", "1:06", "1:07", "1:08", "1:09", "1:10", "1:11"]);
    expect(rulerTicks({ fromMs: 0, spanMs: 2000 }, 1000).map((t) => t.label).slice(0, 3)).toEqual(["0:00", "0:00.2", "0:00.4"]);
    expect(rulerTicks({ fromMs: 0, spanMs: hour }, 1000).map((t) => t.atMs).slice(0, 2)).toEqual([0, 300_000]);
    expect(rulerTicks({ fromMs: 0, spanMs: 1000 }, 0)).toEqual([]);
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

describe("speech lines", () => {
  it("joins the lines of several sources into one sorted list, overlapping ones as one", () => {
    expect(
      joinLines([
        [
          [5000, 7000],
          [20_000, 21_000],
        ],
        [
          [6000, 8000],
          [8000, 9000],
          [1000, 2000],
        ],
      ]),
    ).toEqual([
      [1000, 2000],
      [5000, 8000],
      [8000, 9000],
      [20_000, 21_000],
    ]);
    expect(joinLines([])).toEqual([]);
  });

  it("finds whether a moment lies within a line, the end not counting", () => {
    const lines = joinLines([
      [
        [1000, 2000],
        [5000, 8000],
      ],
    ]);
    expect([999, 1000, 1999, 2000, 4999, 5000, 7999, 8000, 9000].map((ms) => inLines(lines, ms))).toEqual([
      false,
      true,
      true,
      false,
      false,
      true,
      true,
      false,
      false,
    ]);
    expect(inLines([], 0)).toBe(false);
  });

  it("places the lines that show as bars, moved by the offset and at least two pixels wide", () => {
    const view = { fromMs: 10_000, spanMs: 10_000 };
    const lines: [number, number][] = [
      [0, 5000],
      [9000, 12_000],
      [15_000, 15_001],
      [30_000, 31_000],
    ];
    expect(lineBars(lines, view, movedBy(0), 1000)).toEqual([
      { x: -100, width: 300 },
      { x: 500, width: 2 },
    ]);
    // Moved 1 s later: the first bar starts on the left edge.
    expect(lineBars(lines, view, movedBy(1000), 1000)[0]).toEqual({ x: 0, width: 300 });
  });

  it("finds the line a moment lies within, the end not counting", () => {
    const lines: [number, number][] = [
      [1000, 2000],
      [5000, 8000],
    ];
    expect(lineAt(lines, 1000)).toEqual([1000, 2000]);
    expect(lineAt(lines, 7999)).toEqual([5000, 8000]);
    expect(lineAt(lines, 2000)).toBeNull();
    expect(lineAt(lines, 999)).toBeNull();
    expect(lineAt([], 0)).toBeNull();
  });

  it("finds the row of lines under the mouse: the top rows, the bottom rows above the ruler", () => {
    // Two rows at the top, one at the bottom, 14 px each; 200 px high with a 16 px ruler.
    expect(rowAt(0, 2, 1, 200, 16)).toEqual({ side: "top", index: 0 });
    expect(rowAt(27, 2, 1, 200, 16)).toEqual({ side: "top", index: 1 });
    expect(rowAt(28, 2, 1, 200, 16)).toBeNull();
    expect(rowAt(169, 2, 1, 200, 16)).toBeNull();
    expect(rowAt(170, 2, 1, 200, 16)).toEqual({ side: "bottom", index: 0 });
    expect(rowAt(183, 2, 1, 200, 16)).toEqual({ side: "bottom", index: 0 });
    // The ruler is no row.
    expect(rowAt(184, 2, 1, 200, 16)).toBeNull();
    expect(rowAt(5, 0, 0, 200, 16)).toBeNull();
    expect(rowAt(180, 0, 0, 200, 16)).toBeNull();
  });
});

describe("followCursor", () => {
  const view = { fromMs: 10_000, spanMs: 20_000 };

  it("leaves the view while the line is in it", () => {
    expect(followCursor(view, 12_000, 12_100, 600_000)).toBeNull();
    expect(followCursor(view, null, 30_000, 600_000)).toBeNull();
  });

  it("turns to the line once it runs out, with it a little in from the left", () => {
    expect(followCursor(view, 29_950, 30_050, 600_000)).toEqual({ fromMs: 29_050, spanMs: 20_000 });
    // Back to the start of a loop, left of the view.
    expect(followCursor(view, 15_000, 5_000, 600_000)).toEqual({ fromMs: 4_000, spanMs: 20_000 });
    // Not yet anywhere: the view goes to it too; at the end it stays inside the file.
    expect(followCursor(view, null, 595_000, 600_000)).toEqual({ fromMs: 580_000, spanMs: 20_000 });
  });

  it("leaves a line the user scrolled away from", () => {
    expect(followCursor(view, 50_000, 50_100, 600_000)).toBeNull();
  });
});

describe("kept zoom (D148)", () => {
  it("starts a measurement with the kept width from the start, or all of the reference", () => {
    expect(startView(600_000, null)).toEqual({ fromMs: 0, spanMs: 600_000 });
    expect(startView(600_000, 10_000)).toEqual({ fromMs: 0, spanMs: 10_000 });
    expect(startView(8000, 10_000)).toEqual({ fromMs: 0, spanMs: 8000 });
    expect(startView(600_000, 500)).toEqual({ fromMs: 0, spanMs: 2000 });
  });

  it("keeps the width of a view, and nothing for the whole reference", () => {
    expect(keptZoom({ fromMs: 30_000, spanMs: 10_000.4 }, 600_000)).toBe(10_000);
    expect(keptZoom({ fromMs: 0, spanMs: 600_000 }, 600_000)).toBeNull();
  });
});
