import { useEffect, useMemo, useRef, useState, type PointerEvent, type ReactNode } from "react";
import { Keyboard, LoaderCircle, Pause, Play, RotateCcw, SlidersHorizontal } from "lucide-react";
import {
  commands,
  type AudioSyncLook_Serialize,
  type Hear,
  type OnsetCurve,
  type SpeechSide,
  type WaveFill,
  type WaveShape,
} from "@/bindings";
import { KeyLines } from "@/components/settings/keyboard-settings";
import { SegmentedControl } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { AUDIO_SYNC_LINES, offsetKeyOf } from "@/lib/shortcuts";
import { earsLabel, formatOffset } from "@/lib/audio-sync";
import {
  bucketsFor,
  centerOn,
  clampView,
  ENVELOPE_GAIN,
  envelope,
  formatClock,
  formatSpan,
  inLines,
  joinLines,
  lineAt,
  lineBars,
  markOf,
  MAX_HEIGHT_PERCENT,
  MIN_HEIGHT_PERCENT,
  covers,
  DEFAULT_LOOK,
  ONSET_MAX_SPAN_MS,
  onsetMarks,
  onsetsLoad,
  otherRange,
  ownAt,
  OVERVIEW_BUCKETS,
  overviewSuffices,
  panBy,
  peakOf,
  peaksLoad,
  peaksServe,
  placedAt,
  rowAt,
  rulerTicks,
  scaledHeight,
  sliderFromSpan,
  SPEECH_ROW_HEIGHT,
  spanFromSlider,
  toMs,
  toPx,
  ZOOM_STEPS,
  zoomAround,
  type Line,
  type Load,
  type Marking,
  type Span,
  type SpeechMode,
  type Placement,
  type View,
} from "@/lib/audio-view";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";
import { useSize } from "./use-width";

/** An audio track of a measurement: its file, its id and how long it is. */
export type Lane = { path: string; track: number; durationMs: number };
/** The lines of one subtitle source of a measurement, on the time of its own file (D144). */
export type DockSpeech = { side: SpeechSide; label: string; lines: readonly Line[] };
/**
 * The two tracks of a measurement and the subtitle lines it read; `seq` names the measurement
 * whose decoded tracks are drawn.
 */
export type DockLanes = { reference: Lane; other: Lane; seq: number; speech: readonly DockSpeech[] };
/** The track of the other file Play hears: the one measured, or the one added (D156). */
export type SecondTrack = "measured" | "toAdd";

/** ▶ Play, Loop, what is heard and on which ear (D146, D155); the tab sends them to Muxo's sound. */
export type DockPlayer = {
  hear: Hear;
  /** The reference's share of the left ear with both heard, 0–100 (D155). */
  ears: number;
  loop: boolean;
  playing: boolean;
  /** The sound is being opened: the button waits. */
  starting: boolean;
  /** The sound is being looked for or prepared: the button waits and shows this instead of Play. */
  busy: string | null;
  /** Why playing is off; `null` when it can play. */
  off: string | null;
  /** What went wrong the last time something was sent to it. */
  error: string | null;
  onHear: (hear: Hear) => void;
  onEars: (ears: number) => void;
  /** Whether Play hears the measured track or the one added, when they differ (D156); `null` when they do not. */
  second: { value: SecondTrack; onChange: (value: SecondTrack) => void } | null;
  onLoop: (loop: boolean) => void;
  onPlay: () => void;
};

/**
 * Peaks of a stretch of a lane, drawn by their own time so stale ones still sit right; with its
 * envelope, worked out once when they arrive.
 */
type Drawn = {
  lane: string;
  span: Span;
  min: (number | null)[];
  max: (number | null)[];
  envelope: (number | null)[];
};
/** How the waves are drawn: their loudness or their peaks; the track to add filled or outlined. */
type Shape = WaveShape;
type Fill = WaveFill;
/** Onsets of a stretch of a lane, in its own time. */
type DrawnOnsets = { lane: string; curve: OnsetCurve };

/**
 * The canvas: rows of subtitle lines of the reference at the top, then its onsets; onsets of the
 * track to add and its rows of lines above the ruler. Each row adds `SPEECH_ROW_HEIGHT`.
 */
const CANVAS_HEIGHT = 168;
/** The least height of the waves when the dock fills its place (D175). */
const FILL_MIN_HEIGHT = 120;
const ONSET_ZONE = 12;
const RULER_HEIGHT = 16;
/**
 * Closer peaks and onsets are asked for once the view stood still this long, so a fast drag past
 * the loaded stretch asks once, not on every step.
 */
const SETTLE_MS = 120;
/** One wheel step moves the view by this share of its span, or zooms by this factor. */
const WHEEL_SHARE = 0.2;
const WHEEL_ZOOM = 1.25;
/** Behind the envelope the peaks are drawn this faint, as a share of the track's opacity. */
const FAINT_PEAKS = 0.22;
/** How strongly speech grayed out still shows, as a share of the track's opacity. */
const GRAYED = 0.35;

/** The reference, on its own time. */
const IN_PLACE: Placement = { shiftMs: 0, ratio: 1 };
/** How far the mouse moves before a press marks instead of clicking, in CSS pixels. */
const MARK_MIN_PX = 4;
/** The marked stretch shows this strongly over the waves. */
const MARKED = 0.18;

const NO_SPEECH: readonly DockSpeech[] = [];

/** How high the canvas is with `rows` rows of subtitle lines and waves `waves` high. */
function canvasHeight(rows: number, waves = CANVAS_HEIGHT): number {
  return waves + rows * SPEECH_ROW_HEIGHT;
}

function laneKey(lane: Lane, seq: number): string {
  return JSON.stringify([lane.path, lane.track, seq]);
}

/**
 * The peaks of `load` of `lane` (none while `load` is null), asked for after `delayMs`; only the
 * answer for the latest request counts. The last peaks of this lane stay to be drawn while newer
 * ones load.
 */
function usePeaks(lane: Lane, seq: number, load: Load | null, delayMs: number) {
  const which = laneKey(lane, seq);
  const fromMs = load?.fromMs ?? null;
  const toMs = load?.toMs ?? null;
  const buckets = load?.buckets ?? 0;
  const key = JSON.stringify([which, fromMs, toMs, buckets]);
  const [loaded, setLoaded] = useState<{ key: string; error: string | null } | null>(null);
  const [drawn, setDrawn] = useState<Drawn | null>(null);
  useEffect(() => {
    if (fromMs === null || toMs === null) return;
    let current = true;
    const timer = setTimeout(() => {
      unwrap(() => commands.audioPeaks(lane.path, lane.track, fromMs, toMs, buckets), "The waveform could not be read")
        .then((peaks) => {
          if (!current) return;
          const sliceMs = (toMs - fromMs) / Math.max(1, peaks.max.length);
          setDrawn({
            lane: which,
            span: { fromMs, toMs },
            min: peaks.min,
            max: peaks.max,
            envelope: envelope(peaks.meanSquare, sliceMs),
          });
          setLoaded({ key, error: null });
        })
        .catch((e: unknown) => current && setLoaded({ key, error: messageOf(e) }));
    }, delayMs);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [key, which, lane.path, lane.track, fromMs, toMs, buckets, delayMs]);
  const done = loaded?.key === key;
  return {
    drawn: drawn?.lane === which ? drawn : null,
    loading: load !== null && !done,
    error: done ? loaded.error : null,
  };
}

/**
 * The stretch a lane loads for `wanted`: kept while `serves` says it still does, otherwise
 * `make(wanted)` (null while nothing is wanted). Changed during rendering, guarded, so the
 * request goes out in the same commit.
 */
function useLoadTarget<T>(which: string, wanted: Span | null, serves: (loaded: T) => boolean, make: () => T): T | null {
  const [target, setTarget] = useState<{ which: string; load: T } | null>(null);
  if (wanted === null) return null;
  if (target !== null && target.which === which && serves(target.load)) return target.load;
  // A fresh target always serves what it was made for, so this sets once per change.
  setTarget({ which, load: make() });
  return null;
}

/**
 * The peaks a lane shows, in its own time: the overview of the whole track, and the closer ones
 * when the view needs them (loaded with a view's length on each side, D143 addendum); and its
 * loudest sample, from the overview: the 100 % of its height.
 */
function useLanePeaks(lane: Lane, seq: number, span: Span, spanMs: number, widthPx: number) {
  const which = laneKey(lane, seq);
  const buckets = bucketsFor(widthPx, spanMs);
  const overviewBuckets = Math.max(1, Math.min(OVERVIEW_BUCKETS, Math.floor(lane.durationMs * 8)));
  const shown = widthPx > 0;
  const overview = usePeaks(lane, seq, shown ? { fromMs: 0, toMs: lane.durationMs, buckets: overviewBuckets } : null, 0);
  const closer = shown && !overviewSuffices(spanMs, buckets, lane.durationMs);
  const load = useLoadTarget(
    which,
    closer ? span : null,
    (loaded: Load) => peaksServe(loaded, span, buckets),
    () => peaksLoad(span, buckets),
  );
  const detail = usePeaks(lane, seq, load, SETTLE_MS);
  return {
    overview: overview.drawn,
    detail: closer ? detail.drawn : null,
    peak: overview.drawn === null ? 0 : peakOf(overview.drawn),
    loading: overview.loading || detail.loading,
    error: overview.error ?? detail.error,
  };
}

/**
 * The onsets of `span` of `lane` (none while `span` is null), loaded with a view's length on each
 * side and asked for anew once the view left that.
 */
function useOnsets(lane: Lane, seq: number, span: Span | null) {
  const which = laneKey(lane, seq);
  const load = useLoadTarget(
    which,
    span,
    (loaded: Span) => span !== null && covers(loaded, span),
    () => (span === null ? { fromMs: 0, toMs: 0 } : onsetsLoad(span)),
  );
  const fromMs = load?.fromMs ?? null;
  const toMs = load?.toMs ?? null;
  const key = JSON.stringify([which, fromMs, toMs]);
  const [loaded, setLoaded] = useState<{ key: string; error: string | null } | null>(null);
  const [drawn, setDrawn] = useState<DrawnOnsets | null>(null);
  useEffect(() => {
    if (fromMs === null || toMs === null) return;
    let current = true;
    const timer = setTimeout(() => {
      unwrap(() => commands.audioOnsets(lane.path, lane.track, fromMs, toMs), "The onsets could not be read")
        .then((curve) => {
          if (!current) return;
          setDrawn({ lane: which, curve });
          setLoaded({ key, error: null });
        })
        .catch((e: unknown) => current && setLoaded({ key, error: messageOf(e) }));
    }, SETTLE_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [key, which, lane.path, lane.track, fromMs, toMs]);
  const done = loaded?.key === key;
  return {
    // Beyond the closest views the marks are not drawn at all, not even the last ones.
    curve: span !== null && drawn?.lane === which ? drawn.curve : null,
    loading: load !== null && !done,
    error: done ? loaded.error : null,
  };
}

/** A token of the colour scheme as a canvas colour. */
function token(name: string): string {
  return `hsl(${getComputedStyle(document.documentElement).getPropertyValue(name).trim()})`;
}

/** Counts changes of the colour scheme (classes on <html>), so the canvas draws anew. */
function useSchemeStamp(): number {
  const [stamp, setStamp] = useState(0);
  useEffect(() => {
    const observer = new MutationObserver(() => setStamp((s) => s + 1));
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ["class", "style"] });
    return () => observer.disconnect();
  }, []);
  return stamp;
}

/**
 * One track to draw: its peaks placed by `place` (the closer ones, and the overview wherever they
 * do not reach yet), its colour and opacity, its onsets.
 */
type Layer = {
  overview: Drawn | null;
  detail: Drawn | null;
  /** Only the contour, so the track below shows through. */
  outline: boolean;
  peak: number;
  place: Placement;
  color: string;
  alpha: number;
  onsets: OnsetCurve | null;
  onsetEdge: "top" | "bottom";
  /** Where someone speaks in the track's own time, grayed out; `null` when nothing is. */
  speech: readonly Line[] | null;
};

/** A row of subtitle lines: on the time of its file, placed by `place`, in its track's colour. */
type Row = { label: string; lines: readonly Line[]; place: Placement; color: string };

/**
 * Draws both tracks over each other on the reference's time of `view`, their onsets, the rows of
 * subtitle lines (the reference's at the top, the track to add's at the bottom), the ruler, and
 * what the mouse set: the marked stretch under the waves, its edges, its length and the line on top.
 */
function drawDock(
  canvas: HTMLCanvasElement,
  widthCss: number,
  heightCss: number,
  layers: readonly Layer[],
  rows: { top: readonly Row[]; bottom: readonly Row[] },
  view: View,
  percent: number,
  shape: Shape,
  marking: Marking,
) {
  const ratio = window.devicePixelRatio || 1;
  const width = Math.max(1, Math.round(widthCss * ratio));
  const height = Math.max(1, Math.round(heightCss * ratio));
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) return;
  context.clearRect(0, 0, width, height);
  const zone = ONSET_ZONE * ratio;
  const rowHeight = SPEECH_ROW_HEIGHT * ratio;
  const rulerTop = height - RULER_HEIGHT * ratio;
  const waveTop = rows.top.length * rowHeight;
  const waveBottom = rulerTop - rows.bottom.length * rowHeight;
  // The waves fill what the rows and onset zones leave between them.
  const middle = (waveTop + waveBottom) / 2;
  const half = (waveBottom - waveTop) / 2 - zone;
  const line = Math.max(1, Math.round(ratio / 2));
  const gray = token("--muted-foreground");

  const marked =
    marking.mark === null
      ? null
      : { x0: Math.round(toPx(marking.mark.fromMs, view, width)), x1: Math.round(toPx(marking.mark.toMs, view, width)) };
  if (marked !== null) {
    context.fillStyle = token("--primary");
    context.globalAlpha = MARKED;
    context.fillRect(marked.x0, 0, Math.max(line, marked.x1 - marked.x0), rulerTop);
    context.globalAlpha = 1;
  }

  context.fillStyle = token("--border");
  context.fillRect(0, Math.floor(middle), width, line);

  /**
   * Draws `drawn` of `layer`, leaving out the slices that lie wholly within `skip`: filled, the
   * envelope over faint peaks or the peaks alone; outlined, only the contour of either.
   */
  const drawPeaks = (layer: Layer, drawn: Drawn, skip: Span | null) => {
    const count = drawn.max.length;
    const length = drawn.span.toMs - drawn.span.fromMs;
    // Outlines in two sets: the track's own colour, and gray where someone speaks.
    const paths = { plain: [new Path2D(), new Path2D()], grayed: [new Path2D(), new Path2D()] };
    let joined = false;
    let wasGrayed = false;
    for (let i = 0; i < count; i++) {
      const high = drawn.max[i];
      const low = drawn.min[i];
      const loud = drawn.envelope[i];
      const startMs = drawn.span.fromMs + (length * i) / count;
      const endMs = drawn.span.fromMs + (length * (i + 1)) / count;
      const x0 = toPx(placedAt(startMs, layer.place), view, width);
      const x1 = toPx(placedAt(endMs, layer.place), view, width);
      if (
        high === null ||
        high === undefined ||
        low === null ||
        low === undefined ||
        (skip !== null && startMs >= skip.fromMs && endMs <= skip.toMs) ||
        x1 < 0 ||
        x0 > width
      ) {
        joined = false;
        continue;
      }
      const left = Math.floor(x0);
      const wide = Math.max(1, Math.ceil(x1) - left);
      const grayed = layer.speech !== null && inLines(layer.speech, (startMs + endMs) / 2);
      if (grayed !== wasGrayed) joined = false;
      wasGrayed = grayed;
      const peakTop = middle - scaledHeight(high, layer.peak, percent) * half;
      const peakBottom = middle - scaledHeight(low, layer.peak, percent) * half;
      const reach = scaledHeight((loud ?? 0) * ENVELOPE_GAIN, layer.peak, percent) * half;
      const [upper, lower] = shape === "envelope" ? [middle - reach, middle + reach] : [peakTop, peakBottom];
      if (layer.outline) {
        const x = (x0 + x1) / 2;
        const [top, bottom] = grayed ? paths.grayed : paths.plain;
        if (joined) {
          top.lineTo(x, upper);
          bottom.lineTo(x, lower);
        } else {
          top.moveTo(x, upper);
          bottom.moveTo(x, lower);
        }
        joined = true;
        continue;
      }
      const alpha = grayed ? layer.alpha * GRAYED : layer.alpha;
      context.fillStyle = grayed ? gray : layer.color;
      if (shape === "envelope") {
        context.globalAlpha = alpha * FAINT_PEAKS;
        context.fillRect(left, peakTop, wide, Math.max(1, peakBottom - peakTop));
      }
      context.globalAlpha = alpha;
      context.fillRect(left, upper, wide, Math.max(1, lower - upper));
    }
    if (layer.outline) {
      for (const [set, color, alpha] of [
        [paths.plain, layer.color, layer.alpha],
        [paths.grayed, gray, layer.alpha * GRAYED],
      ] as const) {
        context.strokeStyle = color;
        context.globalAlpha = alpha;
        context.stroke(set[0]);
        context.stroke(set[1]);
      }
    }
  };
  for (const layer of layers) {
    context.globalAlpha = layer.alpha;
    context.fillStyle = layer.color;
    context.strokeStyle = layer.color;
    context.lineWidth = 1.5 * ratio;
    context.lineJoin = "round";
    // The overview fills where the closer peaks do not reach yet (after zooming out or a jump).
    if (layer.overview !== null) drawPeaks(layer, layer.overview, layer.detail?.span ?? null);
    if (layer.detail !== null) drawPeaks(layer, layer.detail, null);
  }
  context.globalAlpha = 1;

  const markWidth = Math.max(1, Math.round(2 * ratio));
  for (const layer of layers) {
    if (layer.onsets === null) continue;
    for (const mark of onsetMarks(layer.onsets, view, layer.place, width)) {
      const size = Math.max(ratio, mark.strength * (zone - ratio));
      const grayed = layer.speech !== null && inLines(layer.speech, ownAt(toMs(mark.x, view, width), layer.place));
      context.fillStyle = grayed ? gray : layer.color;
      context.globalAlpha = grayed ? GRAYED : 1;
      context.fillRect(mark.x, layer.onsetEdge === "top" ? waveTop : waveBottom - size, markWidth, size);
    }
  }
  context.globalAlpha = 1;

  // Rows of subtitle lines: a bar per line with an edge where it starts, the source's name right.
  context.font = `bold ${9 * ratio}px ${getComputedStyle(canvas).fontFamily}`;
  context.textBaseline = "middle";
  const drawRow = (row: Row, top: number) => {
    context.globalAlpha = 1;
    context.fillStyle = token("--muted");
    context.fillRect(0, top + ratio, width, rowHeight - 2 * ratio);
    const edge = Math.max(1, Math.round(2 * ratio));
    for (const bar of lineBars(row.lines, view, row.place, width, edge)) {
      context.fillStyle = row.color;
      context.globalAlpha = 0.35;
      context.fillRect(bar.x, top + 3 * ratio, bar.width, rowHeight - 6 * ratio);
      context.globalAlpha = 1;
      context.fillRect(bar.x, top + 3 * ratio, edge, rowHeight - 6 * ratio);
    }
    const tagWidth = context.measureText(row.label).width + 8 * ratio;
    context.fillStyle = token("--background");
    context.globalAlpha = 0.85;
    context.fillRect(width - tagWidth - 2 * ratio, top + 2 * ratio, tagWidth, rowHeight - 4 * ratio);
    context.globalAlpha = 1;
    context.fillStyle = row.color;
    context.fillText(row.label, width - tagWidth + 2 * ratio, top + rowHeight / 2);
  };
  rows.top.forEach((row, i) => drawRow(row, i * rowHeight));
  rows.bottom.forEach((row, i) => drawRow(row, waveBottom + i * rowHeight));

  context.fillStyle = token("--border");
  context.fillRect(0, rulerTop, width, line);
  context.font = `${10 * ratio}px ${getComputedStyle(canvas).fontFamily}`;
  context.textBaseline = "bottom";
  const label = token("--muted-foreground");
  for (const tick of rulerTicks(view, width, 70 * ratio)) {
    const x = Math.round(toPx(tick.atMs, view, width));
    context.fillStyle = token("--border");
    context.fillRect(x, rulerTop, line, 4 * ratio);
    context.fillStyle = label;
    context.fillText(tick.label, x + 3 * ratio, height - ratio);
  }

  // The marked stretch: its edges and, at its start, how long it is.
  if (marked !== null && marking.mark !== null) {
    const primary = token("--primary");
    context.fillStyle = primary;
    context.fillRect(marked.x0, 0, line, rulerTop);
    context.fillRect(marked.x1 - line, 0, line, rulerTop);
    const text = `${((marking.mark.toMs - marking.mark.fromMs) / 1000).toFixed(3)} s`;
    context.textBaseline = "middle";
    const tagWidth = context.measureText(text).width + 8 * ratio;
    const tagHeight = 14 * ratio;
    context.fillRect(marked.x0, 0, tagWidth, tagHeight);
    context.fillStyle = token("--primary-foreground");
    context.fillText(text, marked.x0 + 4 * ratio, tagHeight / 2);
  }
  // Where playing starts: a line over the waves with a mark on the ruler.
  if (marking.cursorMs !== null) {
    const x = Math.round(toPx(marking.cursorMs, view, width));
    if (x >= 0 && x <= width) {
      const reach = 5 * ratio;
      context.fillStyle = token("--foreground");
      context.fillRect(x, 0, line, rulerTop);
      context.beginPath();
      context.moveTo(x - reach, rulerTop);
      context.lineTo(x + line + reach, rulerTop);
      context.lineTo(x + line / 2, rulerTop - 6 * ratio);
      context.closePath();
      context.fill();
    }
  }
}

/** A press in the waves: where it began; once it moved far enough, it marks. */
type Press = { pointer: number; x: number; atMs: number; marking: boolean };

/** A labelled slider of the dock. */
function Slider({
  name,
  nameClass,
  shown,
  title,
  ...input
}: {
  name: string;
  nameClass?: string;
  /** Explains the slider on hover. */
  title?: string;
  shown?: ReactNode;
  min: number;
  max: number;
  step: number;
  value: number;
  disabled: boolean;
  label: string;
  className: string;
  onValue: (value: number) => void;
}) {
  return (
    <label className="flex items-center gap-1.5 text-xs text-muted-foreground" title={title}>
      <span className={nameClass}>{name}</span>
      <input
        type="range"
        aria-label={input.label}
        className={input.className}
        min={input.min}
        max={input.max}
        step={input.step}
        value={input.value}
        disabled={input.disabled}
        onChange={(event) => input.onValue(Number(event.target.value))}
      />
      {shown !== undefined && <span className="w-10 tabular-nums">{shown}</span>}
    </label>
  );
}

/**
 * The look of the waves behind “View” (D176): height, shape, speech, the two opacities and how the
 * other release is drawn. It stays open while they change; Esc, a click beside it or “View” closes
 * it. The tab's keys keep working meanwhile (`data-keeps-keys`), so playing goes on.
 */
export function LookPopover({
  kept,
  onKeep,
  off,
  noSpeech,
}: {
  kept: AudioSyncLook_Serialize;
  onKeep: (change: Partial<AudioSyncLook_Serialize>) => void;
  /** Nothing to look at yet. */
  off: boolean;
  /** No subtitles tell where someone speaks. */
  noSpeech: boolean;
}) {
  const reset = () =>
    onKeep({
      heightPercent: DEFAULT_LOOK.heightPercent,
      referenceAlpha: DEFAULT_LOOK.referenceAlpha,
      otherAlpha: DEFAULT_LOOK.otherAlpha,
      shape: DEFAULT_LOOK.shape,
      fill: DEFAULT_LOOK.fill,
      speech: DEFAULT_LOOK.speech,
    });
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" title="Height, shape and colors of the waves">
          <SlidersHorizontal aria-hidden />
          View
        </Button>
      </PopoverTrigger>
      <PopoverContent
        side="top"
        align="end"
        aria-label="Look of the waveforms"
        data-keeps-keys=""
        className="flex w-96 flex-col gap-2.5"
      >
        <div className="flex items-center gap-2">
          <span className="flex-1 text-xs font-semibold tracking-wider text-muted-foreground uppercase">
            Look of the waveforms
          </span>
          <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" disabled={off} onClick={reset}>
            <RotateCcw aria-hidden />
            Reset look
          </Button>
        </div>
        <Slider
          name="Height"
          nameClass="w-28"
          label="Height of the waveforms"
          className="min-w-0 flex-1 accent-primary"
          min={MIN_HEIGHT_PERCENT}
          max={MAX_HEIGHT_PERCENT}
          step={10}
          value={kept.heightPercent}
          disabled={off}
          shown={`${kept.heightPercent}%`}
          onValue={(heightPercent) => onKeep({ heightPercent })}
        />
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <span className="w-28">Shape</span>
          <SegmentedControl<Shape>
            label="Shape of the waveforms"
            value={kept.shape}
            disabled={off}
            options={[
              { value: "envelope", label: "Envelope", title: "Loudness over 10 ms, the peaks faint behind it" },
              { value: "peaks", label: "Peaks", title: "Lowest and highest sample of each column" },
            ]}
            onChange={(shape) => onKeep({ shape })}
          />
        </span>
        <span
          className="flex items-center gap-1.5 text-xs text-muted-foreground"
          title={noSpeech ? "Choose subtitles under “Speech from” and measure to see where someone speaks" : undefined}
        >
          <span className="w-28">Speech</span>
          <SegmentedControl<SpeechMode>
            label="Speech in the waveforms"
            value={kept.speech}
            disabled={off || noSpeech}
            options={[
              { value: "gray", label: "Gray out", title: "The waves gray where someone speaks, with the subtitle lines" },
              { value: "mark", label: "Mark", title: "Only the subtitle lines" },
              { value: "off", label: "Off" },
            ]}
            onChange={(speech) => onKeep({ speech })}
          />
        </span>
        <div className="h-px bg-border" />
        <Slider
          name="Reference"
          nameClass="w-28 text-category-audio"
          label="Opacity of the reference"
          className="min-w-0 flex-1 accent-category-audio"
          min={0}
          max={100}
          step={5}
          value={kept.referenceAlpha}
          disabled={off}
          shown={kept.referenceAlpha}
          onValue={(referenceAlpha) => onKeep({ referenceAlpha })}
        />
        <Slider
          name="Other release"
          nameClass="w-28 text-waveform-added"
          label="Opacity of the other release"
          className="min-w-0 flex-1 accent-waveform-added"
          min={0}
          max={100}
          step={5}
          value={kept.otherAlpha}
          disabled={off}
          shown={kept.otherAlpha}
          onValue={(otherAlpha) => onKeep({ otherAlpha })}
        />
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <span className="w-28 text-waveform-added">Other drawn as</span>
          <SegmentedControl<Fill>
            label="Other release drawn as"
            value={kept.fill}
            disabled={off}
            options={[
              { value: "filled", label: "Filled" },
              { value: "outline", label: "Outline", title: "Only its contour, so the reference shows through" },
            ]}
            onChange={(fill) => onKeep({ fill })}
          />
        </span>
      </PopoverContent>
    </Popover>
  );
}

/**
 * The waveform dock of the "Audio sync" tab (D143): the reference and the track to add over each
 * other on the reference's time, the second one moved by `offsetMs` (and stretched by `ratio`, D174), each scaled to its own
 * loudest sample and with its own opacity; their onsets as marks at the top and the bottom.
 * Dragging marks a stretch, a click sets the line where playing starts (D145); the ± buttons move
 * the track to add like typing the offset. ▶ Play plays both from the line, a marked
 * stretch once or looped, and the line follows them (D146). The wheel looks around, Ctrl+wheel
 * zooms around the mouse. Before a measurement it holds its place with a note.
 */
export function WaveformDock({
  lanes,
  view,
  offsetMs,
  ratio = 1,
  disabled,
  marking,
  kept,
  onKeep,
  player,
  onView,
  onOffset,
  onMarking,
  onRemeasure,
  fillHeight = false,
}: {
  lanes: DockLanes | null;
  /** Where the dock looks; `null` before a measurement. */
  view: View | null;
  offsetMs: number;
  /** How much longer the track to add plays, stretched as it is written (D174); 1 as it is. */
  ratio?: number;
  /** Moving the track is off (while it is written). */
  disabled: boolean;
  /** What the mouse set, for this measurement (the tab keeps it, as it plays from it). */
  marking: Marking;
  /** The look the tab keeps (D148), and a change of it. */
  kept: AudioSyncLook_Serialize;
  onKeep: (change: Partial<AudioSyncLook_Serialize>) => void;
  player: DockPlayer;
  onView: (view: View) => void;
  onOffset: (offsetMs: number) => void;
  onMarking: (marking: Marking) => void;
  /** Measures again, when the decoded tracks are gone; `null` while that is not possible. */
  onRemeasure: (() => void) | null;
  /** The waves take the height the dock is given instead of a fixed one (D175). */
  fillHeight?: boolean;
}) {
  // Kept for the next measurement and start by the tab (D148). The envelope and an outlined track
  // to add keep the two apart at close views (D143 addendum); speech by the subtitles (D144).
  const { heightPercent: percent, referenceAlpha, otherAlpha, shape, fill, speech } = kept;
  const look = { percent, referenceAlpha, otherAlpha, shape, fill, speech };
  const noSpeech = lanes === null || lanes.speech.length === 0;

  const durationMs = lanes?.reference.durationMs ?? 0;
  const ready = lanes !== null && view !== null;
  const off = !ready;
  // Without a player it says why and stays reachable (G5); while it starts it is simply off.
  const playOff = blockedProps(player.off, player.playing ? "Pause" : "Play", "Play or pause (Space)", "default");

  // Position over the whole width under the waves, then one row with what aligning needs all the
  // time: playing, hearing, the offset and Zoom (D176). The look of the waves sits behind “View”;
  // narrower, the row wraps.
  const controls = (loading: boolean) => (
    <div className="flex flex-col gap-1.5">
      <input
        type="range"
        aria-label="Place in the reference"
        title="Place in the reference"
        className="w-full accent-primary"
        min={0}
        max={ready ? Math.max(0, durationMs - view.spanMs) : 0}
        step={ready ? Math.max(1, Math.round(view.spanMs / 20)) : 1}
        value={ready ? view.fromMs : 0}
        disabled={!ready || view.spanMs >= durationMs}
        onChange={(event) =>
          ready && onView(clampView({ fromMs: Number(event.target.value), spanMs: view.spanMs }, durationMs))
        }
      />
      <div className="flex flex-wrap items-center gap-x-4 gap-y-1.5">
        <Button
          size="sm"
          {...playOff}
          className={cn("w-32", playOff.className)}
          disabled={player.off === null && (player.starting || player.busy !== null)}
          aria-keyshortcuts="Space"
          onClick={() => {
            if (player.off === null) player.onPlay();
          }}
        >
          {player.starting || player.busy !== null ? (
            <LoaderCircle className="animate-spin" aria-hidden />
          ) : player.playing ? (
            <Pause aria-hidden />
          ) : (
            <Play aria-hidden />
          )}
          {player.busy ?? (player.playing ? "Pause" : "Play")}
        </Button>
        <label
          className={cn("flex items-center gap-1.5 text-xs text-muted-foreground", marking.mark === null && "opacity-50")}
          title={
            marking.mark === null ? "Mark a stretch in the waves to loop it" : "Play the marked stretch again and again (L)"
          }
        >
          <input
            type="checkbox"
            aria-keyshortcuts="L"
            className="size-4 accent-primary"
            checked={player.loop}
            disabled={off || marking.mark === null}
            onChange={(event) => player.onLoop(event.target.checked)}
          />
          Loop
        </label>
        <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
          Hear
          <SegmentedControl<Hear>
            label="What is heard"
            value={player.hear}
            disabled={off}
            options={[
              { value: "reference", label: "Reference", title: "Only the reference (1)" },
              { value: "trackToAdd", label: "Other release", title: "Moved by the offset (2)" },
              { value: "both", label: "Both", title: "Both together: in step, they sound as one (3)" },
            ]}
            onChange={player.onHear}
          />
        </span>
        <Slider
          name="Ears"
          label="Share of the reference on the left ear"
          title="Share of the reference on the left ear; the other release gets the rest. 50: both on both ears. 100: reference left, other release right."
          className="w-16 accent-primary"
          min={0}
          max={100}
          step={10}
          value={player.ears}
          disabled={off || player.hear !== "both"}
          shown={earsLabel(player.ears)}
          onValue={player.onEars}
        />
        {player.second !== null && (
          <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
            Other track
            <SegmentedControl<SecondTrack>
              label="Which track of the other file is heard"
              value={player.second.value}
              disabled={off}
              options={[
                { value: "measured", label: "Measured", title: "The track measured, as the waves show it" },
                {
                  value: "toAdd",
                  label: "To add",
                  title: "The track that is added, moved by the same offset; the waves still show the measured one",
                },
              ]}
              onChange={player.second.onChange}
            />
          </span>
        )}
        <span className="ml-auto flex items-center gap-1.5">
          <span className="flex w-4 justify-center">
            {loading && <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-label="Loading the waveforms" />}
          </span>
          {[-100, -10, -1].map((step) => (
            <Nudge key={step} step={step} disabled={off || disabled} onClick={() => onOffset(offsetMs + step)} />
          ))}
          <span className="min-w-20 text-center text-sm font-semibold tabular-nums" aria-label="Offset of the other release">
            {ready ? formatOffset(offsetMs) : "–"}
          </span>
          {[1, 10, 100].map((step) => (
            <Nudge key={step} step={step} disabled={off || disabled} onClick={() => onOffset(offsetMs + step)} />
          ))}
        </span>
        <span className="ml-auto flex items-center gap-2">
          <Slider
            name="Zoom"
            label="Zoom"
            className="w-20 accent-primary"
            min={0}
            max={ZOOM_STEPS}
            step={1}
            value={ready ? sliderFromSpan(view.spanMs, durationMs) : 0}
            disabled={off}
            shown={ready ? formatSpan(view.spanMs) : "–"}
            onValue={(value) =>
              ready && onView(centerOn(view.fromMs + view.spanMs / 2, spanFromSlider(value, durationMs), durationMs))
            }
          />
          <LookPopover kept={kept} onKeep={onKeep} off={off} noSpeech={noSpeech} />
          <Popover>
            <PopoverTrigger asChild>
              <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" title="The keys of this tab">
                <Keyboard aria-hidden />
                Keys
              </Button>
            </PopoverTrigger>
            <PopoverContent side="top" align="end" className="flex w-[30rem] flex-col gap-2">
              <KeyLines lines={AUDIO_SYNC_LINES} />
              <p className="text-xs text-muted-foreground">
                Not while typing in a field. Space and the arrows stay with a focused button, slider or switch.
              </p>
            </PopoverContent>
          </Popover>
        </span>
      </div>
    </div>
  );

  return (
    <section
      aria-label="Waveforms"
      className={cn("@container flex flex-col gap-2 border-t bg-card px-6 py-3", fillHeight ? "min-h-0 flex-1" : "shrink-0")}
    >
      {ready ? (
        <MeasuredWaves
          lanes={lanes}
          view={view}
          offsetMs={offsetMs}
          ratio={ratio}
          look={look}
          marking={marking}
          onView={onView}
          onMarking={onMarking}
          onRemeasure={onRemeasure}
          controls={controls}
          fillHeight={fillHeight}
        />
      ) : (
        <>
          <div
            className={cn(
              "flex items-center justify-center rounded-sm border border-dashed text-sm text-muted-foreground",
              fillHeight && "min-h-0 flex-1",
            )}
            style={fillHeight ? { minHeight: FILL_MIN_HEIGHT + 2 } : { height: CANVAS_HEIGHT + 2 }}
          >
            Waveforms appear after measuring.
          </div>
          {controls(false)}
        </>
      )}
      {player.error !== null && (
        <p role="alert" className="text-xs text-destructive select-text">
          {player.error}
        </p>
      )}
    </section>
  );
}

function Nudge({ step, disabled, onClick }: { step: number; disabled: boolean; onClick: () => void }) {
  const label = `${step > 0 ? "Add" : "Subtract"} ${Math.abs(step)} ms`;
  const key = offsetKeyOf(step);
  return (
    <Button
      size="sm"
      variant="outline"
      className="h-7 px-2 text-xs tabular-nums"
      disabled={disabled}
      aria-label={label}
      title={key === null ? undefined : `${label} (key ${key})`}
      aria-keyshortcuts={key ?? undefined}
      onClick={onClick}
    >
      {step > 0 ? `+${step}` : `−${Math.abs(step)}`}
    </Button>
  );
}

/** The canvas of a measurement, its loading and its errors; the controls come from the dock. */
function MeasuredWaves({
  lanes,
  view,
  offsetMs,
  ratio,
  look,
  marking,
  onView,
  onMarking,
  onRemeasure,
  controls,
  fillHeight,
}: {
  lanes: DockLanes;
  view: View;
  offsetMs: number;
  ratio: number;
  fillHeight: boolean;
  look: { percent: number; referenceAlpha: number; otherAlpha: number; shape: Shape; fill: Fill; speech: SpeechMode };
  marking: Marking;
  onView: (view: View) => void;
  onMarking: (marking: Marking) => void;
  onRemeasure: (() => void) | null;
  controls: (loading: boolean) => ReactNode;
}) {
  const { reference, other, seq, speech } = lanes;
  const shownSpeech = look.speech === "off" ? NO_SPEECH : speech;
  const rowCount = shownSpeech.length;
  // The rows as drawn: the reference's at the top, the track to add's at the bottom.
  const topSpeech = useMemo(() => shownSpeech.filter((s) => s.side === "reference"), [shownSpeech]);
  const bottomSpeech = useMemo(() => shownSpeech.filter((s) => s.side === "other"), [shownSpeech]);
  // Gray out by all sources of a side together, in the track's own time.
  const [referenceSpeech, otherSpeech] = useMemo(
    () =>
      (["reference", "other"] as const).map((side) =>
        joinLines(speech.filter((s) => s.side === side).map((s) => s.lines)),
      ),
    [speech],
  );
  // The inside of the bordered area; the canvas is drawn exactly that big.
  const [measure, { width, height }] = useSize<HTMLDivElement>();
  const area = useRef<HTMLDivElement | null>(null);
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const press = useRef<Press | null>(null);
  const stamp = useSchemeStamp();
  const durationMs = reference.durationMs;
  const pixels = width * (typeof window === "undefined" ? 1 : window.devicePixelRatio || 1);

  const referenceSpan = { fromMs: view.fromMs, toMs: view.fromMs + view.spanMs };
  // The track to add as it is written: stretched (D174), then moved.
  const otherPlace = useMemo(() => ({ shiftMs: offsetMs, ratio }), [offsetMs, ratio]);
  const otherSpan = otherRange(view, otherPlace);
  const referencePeaks = useLanePeaks(reference, seq, referenceSpan, view.spanMs, pixels);
  const otherPeaks = useLanePeaks(other, seq, otherSpan, otherSpan.toMs - otherSpan.fromMs, pixels);
  const marked = view.spanMs <= ONSET_MAX_SPAN_MS && width > 0;
  const referenceOnsets = useOnsets(reference, seq, marked ? referenceSpan : null);
  const otherOnsets = useOnsets(other, seq, marked ? otherSpan : null);

  useEffect(() => {
    if (canvas.current === null || width <= 0 || height <= 0) return;
    const grayed = look.speech === "gray";
    const row = (place: Placement, color: string) => (s: DockSpeech): Row => ({ label: s.label, lines: s.lines, place, color });
    drawDock(
      canvas.current,
      width,
      height,
      [
        {
          overview: referencePeaks.overview,
          detail: referencePeaks.detail,
          peak: referencePeaks.peak,
          outline: false,
          place: IN_PLACE,
          color: token("--category-audio"),
          alpha: look.referenceAlpha / 100,
          onsets: referenceOnsets.curve,
          onsetEdge: "top",
          speech: grayed && referenceSpeech.length > 0 ? referenceSpeech : null,
        },
        {
          overview: otherPeaks.overview,
          detail: otherPeaks.detail,
          peak: otherPeaks.peak,
          outline: look.fill === "outline",
          place: otherPlace,
          color: token("--waveform-added"),
          alpha: look.otherAlpha / 100,
          onsets: otherOnsets.curve,
          onsetEdge: "bottom",
          speech: grayed && otherSpeech.length > 0 ? otherSpeech : null,
        },
      ],
      {
        top: topSpeech.map(row(IN_PLACE, token("--category-audio"))),
        bottom: bottomSpeech.map(row(otherPlace, token("--waveform-added"))),
      },
      view,
      look.percent,
      look.shape,
      marking,
    );
  }, [
    referencePeaks.overview,
    referencePeaks.detail,
    referencePeaks.peak,
    otherPeaks.overview,
    otherPeaks.detail,
    otherPeaks.peak,
    referenceOnsets.curve,
    otherOnsets.curve,
    view,
    otherPlace,
    look.percent,
    look.referenceAlpha,
    look.otherAlpha,
    look.shape,
    look.fill,
    look.speech,
    topSpeech,
    bottomSpeech,
    referenceSpeech,
    otherSpeech,
    marking,
    width,
    height,
    stamp,
  ]);

  // The wheel looks around, Ctrl+wheel zooms around the mouse. React listens to the wheel
  // passively, so the browser's own zoom could not be stopped there.
  useEffect(() => {
    const element = area.current;
    if (element === null) return;
    const wheel = (event: WheelEvent) => {
      const delta = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
      if (delta === 0) return;
      event.preventDefault();
      if (event.ctrlKey) {
        const box = element.getBoundingClientRect();
        const atMs = toMs(event.clientX - box.left, view, box.width);
        onView(zoomAround(view, atMs, delta > 0 ? WHEEL_ZOOM : 1 / WHEEL_ZOOM, durationMs));
      } else onView(panBy(view, Math.sign(delta) * WHEEL_SHARE, durationMs));
    };
    element.addEventListener("wheel", wheel, { passive: false });
    return () => element.removeEventListener("wheel", wheel);
  }, [view, durationMs, onView]);

  /** The reference's time under the mouse. */
  function timeAt(event: PointerEvent<HTMLCanvasElement>): number {
    const box = event.currentTarget.getBoundingClientRect();
    return toMs(event.clientX - box.left, view, box.width);
  }

  // A press marks once the mouse moved far enough; else it is a click (D145). Marking leaves the
  // offset alone, so it works while the track is written too.
  function down(event: PointerEvent<HTMLCanvasElement>) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    press.current = { pointer: event.pointerId, x: event.clientX, atMs: timeAt(event), marking: false };
  }

  function move(event: PointerEvent<HTMLCanvasElement>) {
    const start = press.current;
    if (start === null || start.pointer !== event.pointerId) return;
    if (!start.marking && Math.abs(event.clientX - start.x) < MARK_MIN_PX) return;
    start.marking = true;
    const mark = markOf(start.atMs, timeAt(event), durationMs);
    onMarking({ mark, cursorMs: mark.fromMs });
  }

  // A click on a line of subtitles marks that line; elsewhere it sets the line where playing starts.
  function up(event: PointerEvent<HTMLCanvasElement>) {
    const start = press.current;
    if (start === null || start.pointer !== event.pointerId) return;
    press.current = null;
    if (start.marking) return;
    const box = event.currentTarget.getBoundingClientRect();
    const row = rowAt(event.clientY - box.top, topSpeech.length, bottomSpeech.length, box.height, RULER_HEIGHT);
    if (row !== null) {
      const place = row.side === "top" ? IN_PLACE : otherPlace;
      const rows = row.side === "top" ? topSpeech : bottomSpeech;
      const line = lineAt(rows[row.index]?.lines ?? [], ownAt(start.atMs, place));
      if (line !== null) {
        const mark = markOf(placedAt(line[0], place), placedAt(line[1], place), durationMs);
        onMarking({ mark, cursorMs: mark.fromMs });
        return;
      }
    }
    onMarking({ mark: null, cursorMs: Math.round(Math.min(durationMs, Math.max(0, start.atMs))) });
  }

  // A press the system took away (the window lost the mouse) sets nothing.
  function cancel(event: PointerEvent<HTMLCanvasElement>) {
    if (press.current?.pointer === event.pointerId) press.current = null;
  }

  const error = referencePeaks.error ?? otherPeaks.error ?? referenceOnsets.error ?? otherOnsets.error;
  const loading = referencePeaks.loading || otherPeaks.loading || referenceOnsets.loading || otherOnsets.loading;
  const rangeText = `${formatClock(view.fromMs)} – ${formatClock(view.fromMs + view.spanMs)}`;

  return (
    <>
      <div
        ref={(element) => {
          area.current = element;
          measure(element);
        }}
        // The border sits here, so the canvas is exactly as big as measured. Filling, the waves
        // take what the dock has, but keep a least height (D175).
        className={cn("relative rounded-sm border bg-background", fillHeight && "min-h-0 flex-1")}
        style={fillHeight ? { minHeight: canvasHeight(rowCount, FILL_MIN_HEIGHT) + 2 } : { height: canvasHeight(rowCount) + 2 }}
      >
        <canvas
          ref={canvas}
          role="img"
          aria-label={`Waveforms of the reference and of the other release, moved by ${formatOffset(offsetMs)}, from ${rangeText}${rowCount > 0 ? `, with ${rowCount} rows of subtitle lines` : ""}${marking.mark !== null ? `, marked ${formatClock(marking.mark.fromMs)} – ${formatClock(marking.mark.toMs)}` : ""}`}
          className="absolute inset-0 block h-full w-full cursor-text rounded-sm"
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={cancel}
        />
        {view.spanMs > ONSET_MAX_SPAN_MS && (
          <span className="pointer-events-none absolute top-1 right-2 text-xs text-muted-foreground">
            Zoom to 2 min or closer to see the onsets
          </span>
        )}
        {error !== null && (
          <div className="absolute top-2 left-2 flex max-w-[80%] flex-wrap items-center gap-2 rounded-sm border bg-card px-2 py-1">
            <p role="alert" className="text-xs text-destructive select-text">
              {error}
            </p>
            {onRemeasure !== null && (
              <Button size="sm" variant="outline" className="h-7 px-2 text-xs" onClick={onRemeasure}>
                Measure again
              </Button>
            )}
          </div>
        )}
      </div>
      {controls(loading)}
    </>
  );
}
