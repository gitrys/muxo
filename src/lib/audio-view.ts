import type { AlignPoint, AlignResult_Serialize, AudioSyncLook_Serialize, OnsetCurve, SpeechMode } from "@/bindings";
import { formatOffset } from "@/lib/audio-sync";

/**
 * The views of the "Audio sync" tab (D143): both tracks overlaid as waveforms on the reference's
 * time, the second one moved by the offset, their onsets marked, and the offset each measured
 * window found. What they show, as plain functions; the components only draw.
 */

/** A stretch of the reference's time that the waveforms show. */
export type View = { fromMs: number; spanMs: number };

/** The closest view: 2 s, so every slice of a wide window still holds a sample. */
export const MIN_SPAN_MS = 2000;
/** Samples per millisecond of the decoded tracks (`audio_align::SAMPLE_RATE`, 8 kHz). */
const SAMPLES_PER_MS = 8;
/** The most slices one call returns (`audio_align::MAX_BUCKETS`). */
export const MAX_BUCKETS = 12_000;
/** The slices of the whole track, read once per measurement: the widest views and each track's peak. */
export const OVERVIEW_BUCKETS = 2000;

/** `view` kept inside the reference: at least [`MIN_SPAN_MS`] (or all of a shorter one). */
export function clampView(view: View, durationMs: number): View {
  const duration = Math.max(1, durationMs);
  const spanMs = Math.round(Math.min(duration, Math.max(Math.min(MIN_SPAN_MS, duration), view.spanMs)));
  const fromMs = Math.round(Math.min(duration - spanMs, Math.max(0, view.fromMs)));
  return { fromMs, spanMs };
}

export function wholeView(durationMs: number): View {
  return clampView({ fromMs: 0, spanMs: durationMs }, durationMs);
}

/** Where a new measurement starts (D148): the kept width from the start, or all of the reference. */
export function startView(durationMs: number, zoomMs: number | null): View {
  if (zoomMs === null || zoomMs >= durationMs) return wholeView(durationMs);
  return clampView({ fromMs: 0, spanMs: zoomMs }, durationMs);
}

/** The width a view keeps for the next measurement (D148): `null` when it shows all of the reference. */
export function keptZoom(view: View, durationMs: number): number | null {
  return view.spanMs >= durationMs ? null : Math.round(view.spanMs);
}

/** `spanMs` around `atMs` (`null`: the whole reference). */
export function centerOn(atMs: number, spanMs: number | null, durationMs: number): View {
  if (spanMs === null) return wholeView(durationMs);
  return clampView({ fromMs: atMs - spanMs / 2, spanMs }, durationMs);
}

/** `factor` times the span, `atMs` staying where it is on the screen. */
export function zoomAround(view: View, atMs: number, factor: number, durationMs: number): View {
  const spanMs = view.spanMs * factor;
  const share = view.spanMs > 0 ? (atMs - view.fromMs) / view.spanMs : 0.5;
  return clampView({ fromMs: atMs - share * spanMs, spanMs }, durationMs);
}

/** Moved by `share` of its span (negative: earlier). */
export function panBy(view: View, share: number, durationMs: number): View {
  return clampView({ fromMs: view.fromMs + share * view.spanMs, spanMs: view.spanMs }, durationMs);
}

/**
 * Where a track's own time lies on the reference's: stretched by `ratio` (D174; 1 as it is), then
 * moved by `shiftMs` (a positive offset delays it, as `mkvmerge --sync`).
 */
export type Placement = { shiftMs: number; ratio: number };

/** A track moved by `shiftMs`, not stretched. */
export function movedBy(shiftMs: number): Placement {
  return { shiftMs, ratio: 1 };
}

/** The reference's time of the track's own time `ms`. */
export function placedAt(ms: number, place: Placement): number {
  return ms * place.ratio + place.shiftMs;
}

/** The track's own time at the reference's time `ms`. */
export function ownAt(ms: number, place: Placement): number {
  return (ms - place.shiftMs) / place.ratio;
}

/** The stretch of the second track under `view`, in its own time: the reference's time `t` shows its time `(t − offset) / ratio`. */
export function otherRange(view: View, place: Placement): { fromMs: number; toMs: number } {
  return { fromMs: ownAt(view.fromMs, place), toMs: ownAt(view.fromMs + view.spanMs, place) };
}

/** How many slices a lane `widthPx` device pixels wide asks for: a sample in each at least. */
export function bucketsFor(widthPx: number, spanMs: number): number {
  return Math.max(1, Math.min(Math.floor(widthPx), MAX_BUCKETS, Math.floor(spanMs * SAMPLES_PER_MS)));
}

/** The overview is fine enough when its slices are no wider than the ones asked for. */
export function overviewSuffices(spanMs: number, buckets: number, durationMs: number): boolean {
  return spanMs / buckets >= durationMs / OVERVIEW_BUCKETS;
}

/** A stretch of a track's own time. */
export type Span = { fromMs: number; toMs: number };
/** Peaks asked for: a stretch and its slices. */
export type Load = Span & { buckets: number };

/**
 * What to load for `wanted` (a track's stretch in view): it and its length again on each side, so
 * scrolling and dragging within that need no new request.
 */
export function widen(wanted: Span): Span {
  const length = wanted.toMs - wanted.fromMs;
  return { fromMs: Math.floor(wanted.fromMs - length), toMs: Math.ceil(wanted.toMs + length) };
}

/** `loaded` holds all of `wanted`. */
export function covers(loaded: Span, wanted: Span): boolean {
  return loaded.fromMs <= wanted.fromMs && loaded.toMs >= wanted.toMs;
}

/** The peaks to load for `wanted` shown in `buckets` slices: widened, with slices as wide. */
export function peaksLoad(wanted: Span, buckets: number): Load {
  const span = widen(wanted);
  const length = span.toMs - span.fromMs;
  const share = wanted.toMs > wanted.fromMs ? length / (wanted.toMs - wanted.fromMs) : 1;
  const wide = Math.min(MAX_BUCKETS, Math.round(buckets * share), Math.floor(length * SAMPLES_PER_MS));
  return { ...span, buckets: Math.max(1, wide) };
}

/**
 * `loaded` still serves `wanted` in `buckets` slices: it holds it, and its slices are between half
 * and twice as wide as a new load's (closer zoom asks anew, a little zoom does not).
 */
export function peaksServe(loaded: Load, wanted: Span, buckets: number): boolean {
  if (!covers(loaded, wanted)) return false;
  const next = peaksLoad(wanted, buckets);
  const loadedWidth = (loaded.toMs - loaded.fromMs) / loaded.buckets;
  const nextWidth = (next.toMs - next.fromMs) / next.buckets;
  return loadedWidth <= nextWidth * 2 && loadedWidth >= nextWidth / 2;
}

/** Where time `ms` of the reference lies in a lane `widthPx` wide showing `view`. */
export function toPx(ms: number, view: View, widthPx: number): number {
  return ((ms - view.fromMs) * widthPx) / view.spanMs;
}

/** The time of the reference at `px` in a lane `widthPx` wide showing `view`. */
export function toMs(px: number, view: View, widthPx: number): number {
  return widthPx > 0 ? view.fromMs + (px * view.spanMs) / widthPx : view.fromMs;
}

/** Steps of the zoom slider: 0 shows the whole reference, the last one 2 s. */
export const ZOOM_STEPS = 1000;

/** The span the zoom slider at `value` shows: evenly in ratio from the whole reference to 2 s. */
export function spanFromSlider(value: number, durationMs: number): number {
  const widest = Math.max(1, durationMs);
  const closest = Math.min(MIN_SPAN_MS, widest);
  const share = Math.min(1, Math.max(0, value / ZOOM_STEPS));
  return Math.round(widest * (closest / widest) ** share);
}

/** Where the zoom slider stands for `spanMs`. */
export function sliderFromSpan(spanMs: number, durationMs: number): number {
  const widest = Math.max(1, durationMs);
  const closest = Math.min(MIN_SPAN_MS, widest);
  if (closest >= widest) return 0;
  const share = Math.log(Math.min(widest, Math.max(closest, spanMs)) / widest) / Math.log(closest / widest);
  // Math.max turns the -0 of log(1) / log(x) into 0.
  return Math.max(0, Math.round(share * ZOOM_STEPS));
}

/** The span of a view for the zoom slider: "2.5 s", "40 s", "2:00", "1:02:00". */
export function formatSpan(spanMs: number): string {
  if (spanMs < 10_000) return `${(spanMs / 1000).toFixed(1)} s`;
  if (spanMs < 60_000) return `${Math.round(spanMs / 1000)} s`;
  return formatClock(Math.round(spanMs / 1000) * 1000).replace(/\.\d+$/, "");
}

/** The height slider: each track scaled to its own loudest sample, then by this much. */
export const MIN_HEIGHT_PERCENT = 100;
export const MAX_HEIGHT_PERCENT = 500;
export const DEFAULT_HEIGHT_PERCENT = 300;

/** What the dock shows until the kept look is read (`AudioSyncLook::default` in the backend, D148). */
export const DEFAULT_LOOK: AudioSyncLook_Serialize = {
  heightPercent: DEFAULT_HEIGHT_PERCENT,
  referenceAlpha: 90,
  otherAlpha: 60,
  shape: "envelope",
  fill: "outline",
  speech: "gray",
  hear: "both",
  ears: 50,
  looped: true,
  zoomMs: null,
  settingsWidth: 400,
  chartHeight: 250,
  chartOpen: true,
  filesOpen: true,
};

/** The loudest sample of a track (from its overview), the 100 % of its waveform. */
export function peakOf(peaks: { min: readonly (number | null)[]; max: readonly (number | null)[] }): number {
  let peak = 0;
  for (const v of peaks.max) if (v !== null) peak = Math.max(peak, Math.abs(v));
  for (const v of peaks.min) if (v !== null) peak = Math.max(peak, Math.abs(v));
  return peak;
}

/** A sample as a share of half the lane's height (-1 to 1, clipped at the edge). */
export function scaledHeight(value: number, peak: number, percent: number): number {
  if (peak <= 0) return 0;
  return Math.min(1, Math.max(-1, (value / peak) * (percent / 100)));
}

/** The envelope averages loudness over at least this long, longer than a low voice's period. */
export const ENVELOPE_WINDOW_MS = 10;
/** The envelope against the loudest sample: a pure tone reaches the same height as its peaks. */
export const ENVELOPE_GAIN = Math.SQRT2;

/**
 * The envelope of a track: per slice the root of the mean square over as many neighbouring slices
 * as cover `windowMs` (each slice alone when it is that long already). Slices without samples
 * (`null`, outside the track) stay `null` and are not counted for their neighbours.
 */
export function envelope(
  meanSquare: readonly (number | null)[],
  sliceMs: number,
  windowMs = ENVELOPE_WINDOW_MS,
): (number | null)[] {
  const reach = sliceMs >= windowMs || sliceMs <= 0 ? 0 : Math.ceil((windowMs / sliceMs - 1) / 2);
  // Running sums, so each slice costs the same however wide the window.
  const sums = [0];
  const counts = [0];
  meanSquare.forEach((value, i) => {
    sums.push((sums[i] ?? 0) + (value ?? 0));
    counts.push((counts[i] ?? 0) + (value === null ? 0 : 1));
  });
  return meanSquare.map((value, i) => {
    if (value === null) return null;
    const from = Math.max(0, i - reach);
    const to = Math.min(meanSquare.length, i + reach + 1);
    const n = (counts[to] ?? 0) - (counts[from] ?? 0);
    return n > 0 ? Math.sqrt(Math.max(0, ((sums[to] ?? 0) - (sums[from] ?? 0)) / n)) : null;
  });
}

/** Onsets are marked in views up to 2 minutes; beyond they would be a carpet. */
export const ONSET_MAX_SPAN_MS = 120_000;
/** The longest stretch of onsets one call reads (`audio_align::MAX_ONSET_SPAN_MS`). */
export const ONSET_MAX_LOAD_MS = 360_000;

/** The onsets to load for `wanted`: widened like peaks, but never past what one call reads. */
export function onsetsLoad(wanted: Span): Span {
  const span = widen(wanted);
  const excess = span.toMs - span.fromMs - ONSET_MAX_LOAD_MS;
  if (excess <= 0) return span;
  const cut = Math.ceil(excess / 2);
  return { fromMs: span.fromMs + cut, toMs: span.toMs - cut };
}
/** Onsets weaker than this share of the strongest in view are left out. */
const ONSET_FLOOR = 0.15;

/**
 * The onsets of a track to mark, one per pixel column at most: where they lie in a lane `widthPx`
 * wide showing `view` (the track placed by `place`), and how strong, against the strongest in view.
 */
export function onsetMarks(
  curve: Pick<OnsetCurve, "startMs" | "stepMs" | "values">,
  view: View,
  place: Placement,
  widthPx: number,
): { x: number; strength: number }[] {
  const columns = new Map<number, number>();
  curve.values.forEach((value, i) => {
    // A value that is not a number (NaN) arrives as null: no onset there.
    if (value === null || value <= 0) return;
    const x = Math.floor(toPx(placedAt(curve.startMs + i * curve.stepMs, place), view, widthPx));
    if (x < 0 || x >= widthPx) return;
    columns.set(x, Math.max(columns.get(x) ?? 0, value));
  });
  const strongest = Math.max(0, ...columns.values());
  if (strongest <= 0) return [];
  return [...columns]
    .map(([x, value]) => ({ x, strength: value / strongest }))
    .filter((mark) => mark.strength >= ONSET_FLOOR)
    .sort((a, b) => a.x - b.x);
}

/** Ruler steps, from a tenth of a second to an hour. */
const RULER_STEPS = [100, 200, 500, 1000, 2000, 5000, 10_000, 15_000, 30_000, 60_000, 120_000, 300_000, 600_000, 900_000, 1_800_000, 3_600_000];

/** The marks of the time ruler: the closest step that leaves `minGapPx` between them. */
export function rulerTicks(view: View, widthPx: number, minGapPx = 70): { atMs: number; label: string }[] {
  if (widthPx <= 0 || view.spanMs <= 0) return [];
  const step = RULER_STEPS.find((s) => (s / view.spanMs) * widthPx >= minGapPx) ?? 3_600_000;
  const ticks: { atMs: number; label: string }[] = [];
  for (let at = Math.ceil(view.fromMs / step) * step; at <= view.fromMs + view.spanMs; at += step) {
    const clock = formatClock(at);
    // "12:31.000" → "12:31" for whole seconds, "12:31.200" → "12:31.2" between them.
    const label = at % 1000 === 0 ? clock.replace(/\.\d+$/, "") : clock.replace(/(\.\d)\d\d$/, "$1");
    ticks.push({ atMs: at, label });
  }
  return ticks;
}

/** A marked stretch of the reference (D145): from `aMs` to `bMs` in either order, inside the file. */
export function markOf(aMs: number, bMs: number, durationMs: number): Span {
  const clamp = (ms: number) => Math.round(Math.min(Math.max(0, durationMs), Math.max(0, ms)));
  const a = clamp(aMs);
  const b = clamp(bMs);
  return { fromMs: Math.min(a, b), toMs: Math.max(a, b) };
}

/**
 * What the mouse set in the waves (D145): a marked stretch and the line where playing starts, both
 * on the reference's time. While the two mpv play, the line follows them (D146).
 */
export type Marking = { mark: Span | null; cursorMs: number | null };
export const NOTHING_MARKED: Marking = { mark: null, cursorMs: null };

/** How far into the view the line stands once the view followed it, as a share of its span. */
const FOLLOW_LEAD = 0.05;

/**
 * The view that keeps the playing line in sight (D146): when the line runs out of `view` (it was
 * inside, or nowhere yet), the view turns to it; `null` when it stays. A line the user scrolled
 * away from is left alone, so one can look around while it plays.
 */
export function followCursor(view: View, beforeMs: number | null, nowMs: number, durationMs: number): View | null {
  const inside = (ms: number) => ms >= view.fromMs && ms <= view.fromMs + view.spanMs;
  if (inside(nowMs) || (beforeMs !== null && !inside(beforeMs))) return null;
  return clampView({ fromMs: nowMs - view.spanMs * FOLLOW_LEAD, spanMs: view.spanMs }, durationMs);
}

/** "12:31.200", or "1:02:31.200" past an hour. */
export function formatClock(ms: number): string {
  const total = Math.max(0, Math.round(ms));
  const hours = Math.floor(total / 3_600_000);
  const minutes = Math.floor(total / 60_000) % 60;
  const seconds = Math.floor(total / 1000) % 60;
  const millis = total % 1000;
  const tail = `${String(seconds).padStart(2, "0")}.${String(millis).padStart(3, "0")}`;
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${tail}` : `${minutes}:${tail}`;
}

/** A measured window counts once its best match is clearly better (`MIN_CONFIDENCE` in D141). */
const MIN_CONFIDENCE = 1.3;

function sure(point: AlignPoint): boolean {
  // An infinite confidence (no runner-up at all) arrives as null.
  return point.confidence === null || point.confidence >= MIN_CONFIDENCE;
}

/** "12:30.000 · +6.010 s · on the line" for a point of the chart. */
export function pointLabel(point: AlignPoint): string {
  const state = point.used ? "on the line" : sure(point) ? "off the line" : "unsure";
  return `${formatClock(point.atMs)} · ${formatOffset(point.offsetMs)} · ${state}`;
}

/** The line through `points` by least squares: the offset at 0 and its rise per millisecond. */
export function fitLine(points: readonly AlignPoint[]): { atZeroMs: number; slope: number } | null {
  if (points.length === 0) return null;
  const n = points.length;
  const meanAt = points.reduce((s, p) => s + p.atMs, 0) / n;
  const meanOffset = points.reduce((s, p) => s + p.offsetMs, 0) / n;
  const spread = points.reduce((s, p) => s + (p.atMs - meanAt) ** 2, 0);
  if (n < 2 || spread === 0) return { atZeroMs: meanOffset, slope: 0 };
  const slope = points.reduce((s, p) => s + (p.atMs - meanAt) * (p.offsetMs - meanOffset), 0) / spread;
  return { atZeroMs: meanOffset - slope * meanAt, slope };
}

export type ChartPoint = AlignPoint & { sure: boolean; clipped: "above" | "below" | null };

/** What the offset chart shows: its range, the points (outliers held at the edge) and lines. */
export type ChartScale = {
  lowMs: number;
  highMs: number;
  durationMs: number;
  points: ChartPoint[];
  /** The line the result comes from, at the start and the end; none when it is unsure. */
  line: { startMs: number; endMs: number } | null;
  /** The offset in the field, when it lies in the range. */
  fieldMs: number | null;
};

/** The least range of the chart: 0.2 s, so a constant offset is not drawn as noise. */
const MIN_RANGE_MS = 200;

export function chartScale(result: AlignResult_Serialize, fieldOffsetMs: number | null): ChartScale {
  const used = result.points.filter((p) => p.used);
  const sureOnes = result.points.filter(sure);
  const basis = used.length > 0 ? used : sureOnes.length > 0 ? sureOnes : result.points;
  const offsets = basis.map((p) => p.offsetMs);
  let lowMs = offsets.length > 0 ? Math.min(...offsets) : result.offsetMs;
  let highMs = offsets.length > 0 ? Math.max(...offsets) : result.offsetMs;
  const pad = Math.max((highMs - lowMs) * 0.15, MIN_RANGE_MS / 2 - (highMs - lowMs) / 2, 20);
  lowMs = Math.floor(lowMs - pad);
  highMs = Math.ceil(highMs + pad);
  const durationMs = Math.max(1, result.referenceMs);

  let line: ChartScale["line"] = null;
  if (result.verdict === "constant") line = { startMs: result.offsetMs, endMs: result.offsetMs };
  else if (result.verdict === "tempo") {
    const fit = fitLine(used);
    if (fit !== null) line = { startMs: fit.atZeroMs, endMs: fit.atZeroMs + fit.slope * durationMs };
  }
  const points = result.points.map((p) => ({
    ...p,
    sure: sure(p),
    clipped: p.offsetMs > highMs ? ("above" as const) : p.offsetMs < lowMs ? ("below" as const) : null,
  }));
  const fieldMs = fieldOffsetMs !== null && fieldOffsetMs >= lowMs && fieldOffsetMs <= highMs ? fieldOffsetMs : null;
  return { lowMs, highMs, durationMs, points, line, fieldMs };
}

// --- Speech in the dock (D144) ---

/** Speech in the dock: grayed out in the waves with its lines shown, only the lines, or nothing. */
export type { SpeechMode };
/** The height of one row of subtitle lines, in CSS pixels. */
export const SPEECH_ROW_HEIGHT = 14;

/** A line of a subtitle: start and end in ms. */
export type Line = readonly [number, number];

/** The lines of several sources as one sorted list, overlapping ones joined. */
export function joinLines(lists: readonly (readonly Line[])[]): Line[] {
  const sorted = lists.flat().sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const joined: [number, number][] = [];
  for (const [start, end] of sorted) {
    const last = joined[joined.length - 1] as [number, number] | undefined;
    if (last !== undefined && start < last[1]) last[1] = Math.max(last[1], end);
    else joined.push([start, end]);
  }
  return joined;
}

/** The one of `lines` (sorted, not overlapping) that `ms` lies within, the end not counting; else `null`. */
export function lineAt(lines: readonly Line[], ms: number): Line | null {
  let low = 0;
  let high = lines.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (lines[middle][1] <= ms) low = middle + 1;
    else high = middle;
  }
  return low < lines.length && lines[low][0] <= ms ? lines[low] : null;
}

/** True when `ms` lies within one of `lines` (sorted, not overlapping; the end does not count). */
export function inLines(lines: readonly Line[], ms: number): boolean {
  return lineAt(lines, ms) !== null;
}

/**
 * The row of subtitle lines at `y` (CSS pixels) of a dock `heightPx` high, with `top` rows above
 * the waves and `bottom` rows below them, over a ruler `rulerPx` high (D145); `null` off the rows.
 */
export function rowAt(
  y: number,
  top: number,
  bottom: number,
  heightPx: number,
  rulerPx: number,
): { side: "top" | "bottom"; index: number } | null {
  if (y >= 0 && y < top * SPEECH_ROW_HEIGHT) return { side: "top", index: Math.floor(y / SPEECH_ROW_HEIGHT) };
  const rulerTop = heightPx - rulerPx;
  const rowsTop = rulerTop - bottom * SPEECH_ROW_HEIGHT;
  if (bottom > 0 && y >= rowsTop && y < rulerTop) {
    return { side: "bottom", index: Math.floor((y - rowsTop) / SPEECH_ROW_HEIGHT) };
  }
  return null;
}

/**
 * The bars of `lines` (their own time, placed by `place`) that show in `view` on a canvas `widthPx`
 * wide, in pixels; at least `minPx` wide, so a short line still shows.
 */
export function lineBars(
  lines: readonly Line[],
  view: View,
  place: Placement,
  widthPx: number,
  minPx = 2,
): { x: number; width: number }[] {
  const bars: { x: number; width: number }[] = [];
  for (const [start, end] of lines) {
    const x0 = toPx(placedAt(start, place), view, widthPx);
    const x1 = toPx(placedAt(end, place), view, widthPx);
    if (x1 < 0 || x0 > widthPx) continue;
    bars.push({ x: x0, width: Math.max(minPx, x1 - x0) });
  }
  return bars;
}
