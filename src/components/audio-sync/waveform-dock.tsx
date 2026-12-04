import { useEffect, useRef, useState, type PointerEvent, type ReactNode } from "react";
import { LoaderCircle } from "lucide-react";
import { commands, type OnsetCurve } from "@/bindings";
import { SegmentedControl } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import { formatOffset } from "@/lib/audio-sync";
import {
  bucketsFor,
  centerOn,
  clampView,
  DEFAULT_HEIGHT_PERCENT,
  dragOffset,
  ENVELOPE_GAIN,
  envelope,
  formatClock,
  formatSpan,
  MAX_HEIGHT_PERCENT,
  MIN_HEIGHT_PERCENT,
  covers,
  ONSET_MAX_SPAN_MS,
  onsetMarks,
  onsetsLoad,
  otherRange,
  OVERVIEW_BUCKETS,
  overviewSuffices,
  panBy,
  peakOf,
  peaksLoad,
  peaksServe,
  rulerTicks,
  scaledHeight,
  sliderFromSpan,
  spanFromSlider,
  toMs,
  toPx,
  ZOOM_STEPS,
  zoomAround,
  type Load,
  type Span,
  type View,
} from "@/lib/audio-view";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";
import { useWidth } from "./use-width";

/** An audio track of a measurement: its file, its id and how long it is. */
export type Lane = { path: string; track: number; durationMs: number };
/** The two tracks of a measurement; `seq` names the measurement whose decoded tracks are drawn. */
export type DockLanes = { reference: Lane; other: Lane; seq: number };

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
type Shape = "envelope" | "peaks";
type Fill = "filled" | "outline";
/** Onsets of a stretch of a lane, in its own time. */
type DrawnOnsets = { lane: string; curve: OnsetCurve };

/** The canvas: onsets of the reference at the top, of the track to add above the ruler. */
const CANVAS_HEIGHT = 168;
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
 * One track to draw: its peaks moved by `shiftMs` (the closer ones, and the overview wherever they
 * do not reach yet), its colour and opacity, its onsets.
 */
type Layer = {
  overview: Drawn | null;
  detail: Drawn | null;
  /** Only the contour, so the track below shows through. */
  outline: boolean;
  peak: number;
  shiftMs: number;
  color: string;
  alpha: number;
  onsets: OnsetCurve | null;
  onsetEdge: "top" | "bottom";
};

/** Draws both tracks over each other on the reference's time of `view`, their onsets and the ruler. */
function drawDock(
  canvas: HTMLCanvasElement,
  widthCss: number,
  layers: readonly Layer[],
  view: View,
  percent: number,
  shape: Shape,
) {
  const ratio = window.devicePixelRatio || 1;
  const width = Math.max(1, Math.round(widthCss * ratio));
  const height = Math.round(CANVAS_HEIGHT * ratio);
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) return;
  context.clearRect(0, 0, width, height);
  const zone = ONSET_ZONE * ratio;
  const rulerTop = height - RULER_HEIGHT * ratio;
  // The waves fill what the onset zones leave between them.
  const middle = rulerTop / 2;
  const half = rulerTop / 2 - zone;
  const line = Math.max(1, Math.round(ratio / 2));

  context.fillStyle = token("--border");
  context.fillRect(0, Math.floor(middle), width, line);

  /**
   * Draws `drawn` of `layer`, leaving out the slices that lie wholly within `skip`: filled, the
   * envelope over faint peaks or the peaks alone; outlined, only the contour of either.
   */
  const drawPeaks = (layer: Layer, drawn: Drawn, skip: Span | null) => {
    const count = drawn.max.length;
    const length = drawn.span.toMs - drawn.span.fromMs;
    const top = new Path2D();
    const bottom = new Path2D();
    let joined = false;
    for (let i = 0; i < count; i++) {
      const high = drawn.max[i];
      const low = drawn.min[i];
      const loud = drawn.envelope[i];
      const startMs = drawn.span.fromMs + (length * i) / count;
      const endMs = drawn.span.fromMs + (length * (i + 1)) / count;
      const x0 = toPx(startMs + layer.shiftMs, view, width);
      const x1 = toPx(endMs + layer.shiftMs, view, width);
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
      const peakTop = middle - scaledHeight(high, layer.peak, percent) * half;
      const peakBottom = middle - scaledHeight(low, layer.peak, percent) * half;
      const reach = scaledHeight((loud ?? 0) * ENVELOPE_GAIN, layer.peak, percent) * half;
      const [upper, lower] = shape === "envelope" ? [middle - reach, middle + reach] : [peakTop, peakBottom];
      if (layer.outline) {
        const x = (x0 + x1) / 2;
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
      if (shape === "envelope") {
        context.globalAlpha = layer.alpha * FAINT_PEAKS;
        context.fillRect(left, peakTop, wide, Math.max(1, peakBottom - peakTop));
        context.globalAlpha = layer.alpha;
      }
      context.fillRect(left, upper, wide, Math.max(1, lower - upper));
    }
    if (layer.outline) {
      context.stroke(top);
      context.stroke(bottom);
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
    context.fillStyle = layer.color;
    for (const mark of onsetMarks(layer.onsets, view, layer.shiftMs, width)) {
      const size = Math.max(ratio, mark.strength * (zone - ratio));
      context.fillRect(mark.x, layer.onsetEdge === "top" ? 0 : rulerTop - size, markWidth, size);
    }
  }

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
}

type Drag = { pointer: number; x: number; spanMs: number; offsetMs: number };

/** A labelled slider of the dock. */
function Slider({
  name,
  nameClass,
  grow,
  shown,
  ...input
}: {
  name: string;
  nameClass?: string;
  /** Takes the room the row has left. */
  grow?: boolean;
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
    <label className={cn("flex items-center gap-1.5 text-xs text-muted-foreground", grow && "min-w-48 flex-1")}>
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
 * The waveform dock of the "Audio sync" tab (D143): the reference and the track to add over each
 * other on the reference's time, the second one moved by `offsetMs`, each scaled to its own
 * loudest sample and with its own opacity; their onsets as marks at the top and the bottom.
 * Dragging moves the track to add like typing the offset; the wheel looks around, Ctrl+wheel
 * zooms around the mouse. Before a measurement it holds its place with a note.
 */
export function WaveformDock({
  lanes,
  view,
  offsetMs,
  disabled,
  onView,
  onOffset,
  onRemeasure,
}: {
  lanes: DockLanes | null;
  /** Where the dock looks; `null` before a measurement. */
  view: View | null;
  offsetMs: number;
  /** Moving the track is off (while it is written). */
  disabled: boolean;
  onView: (view: View) => void;
  onOffset: (offsetMs: number) => void;
  /** Measures again, when the decoded tracks are gone; `null` while that is not possible. */
  onRemeasure: (() => void) | null;
}) {
  const [percent, setPercent] = useState(DEFAULT_HEIGHT_PERCENT);
  const [referenceAlpha, setReferenceAlpha] = useState(90);
  const [otherAlpha, setOtherAlpha] = useState(60);
  // The envelope and an outlined track to add keep the two apart at close views (D143 addendum).
  const [shape, setShape] = useState<Shape>("envelope");
  const [fill, setFill] = useState<Fill>("outline");
  const look = { percent, referenceAlpha, otherAlpha, shape, fill };

  const durationMs = lanes?.reference.durationMs ?? 0;
  const ready = lanes !== null && view !== null;
  const off = !ready;

  const controls = (loading: boolean) => (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-1.5">
      <Slider
        name="Height"
        label="Height of the waveforms"
        className="w-20 accent-primary"
        min={MIN_HEIGHT_PERCENT}
        max={MAX_HEIGHT_PERCENT}
        step={10}
        value={percent}
        disabled={off}
        shown={`${percent}%`}
        onValue={setPercent}
      />
      <Slider
        name="Zoom"
        label="Zoom"
        className="w-24 accent-primary"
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
      <Slider
        name="Position"
        label="Place in the reference"
        grow
        className="min-w-0 flex-1 accent-primary"
        min={0}
        max={ready ? Math.max(0, durationMs - view.spanMs) : 0}
        step={ready ? Math.max(1, Math.round(view.spanMs / 20)) : 1}
        value={ready ? view.fromMs : 0}
        disabled={!ready || view.spanMs >= durationMs}
        onValue={(value) => ready && onView(clampView({ fromMs: value, spanMs: view.spanMs }, durationMs))}
      />
      <Slider
        name="Reference"
        nameClass="text-category-audio"
        label="Opacity of the reference"
        className="w-16 accent-category-audio"
        min={0}
        max={100}
        step={5}
        value={referenceAlpha}
        disabled={off}
        onValue={setReferenceAlpha}
      />
      <Slider
        name="Track to add"
        nameClass="text-waveform-added"
        label="Opacity of the track to add"
        className="w-16 accent-waveform-added"
        min={0}
        max={100}
        step={5}
        value={otherAlpha}
        disabled={off}
        onValue={setOtherAlpha}
      />
      <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
        Shape
        <SegmentedControl<Shape>
          label="Shape of the waveforms"
          value={shape}
          disabled={off}
          options={[
            { value: "envelope", label: "Envelope", title: "Loudness over 10 ms, the peaks faint behind it" },
            { value: "peaks", label: "Peaks", title: "Lowest and highest sample of each column" },
          ]}
          onChange={setShape}
        />
      </span>
      <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <span className="text-waveform-added">Track to add</span>
        <SegmentedControl<Fill>
          label="Track to add drawn as"
          value={fill}
          disabled={off}
          options={[
            { value: "filled", label: "Filled" },
            { value: "outline", label: "Outline", title: "Only its contour, so the reference shows through" },
          ]}
          onChange={setFill}
        />
      </span>
      <span className="ml-auto flex items-center gap-1.5">
        <span className="flex w-4 justify-center">
          {loading && <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-label="Loading the waveforms" />}
        </span>
        {[-100, -10].map((step) => (
          <Nudge key={step} step={step} disabled={off || disabled} onClick={() => onOffset(offsetMs + step)} />
        ))}
        <span className="min-w-20 text-center text-sm font-semibold tabular-nums" aria-label="Offset of the track to add">
          {ready ? formatOffset(offsetMs) : "–"}
        </span>
        {[10, 100].map((step) => (
          <Nudge key={step} step={step} disabled={off || disabled} onClick={() => onOffset(offsetMs + step)} />
        ))}
      </span>
    </div>
  );

  return (
    <section aria-label="Waveforms" className="flex shrink-0 flex-col gap-2 border-t bg-card px-6 py-3">
      {ready ? (
        <MeasuredWaves
          lanes={lanes}
          view={view}
          offsetMs={offsetMs}
          disabled={disabled}
          look={look}
          onView={onView}
          onOffset={onOffset}
          onRemeasure={onRemeasure}
          controls={controls}
        />
      ) : (
        <>
          <div
            className="flex items-center justify-center rounded-sm border border-dashed text-sm text-muted-foreground"
            style={{ height: CANVAS_HEIGHT + 2 }}
          >
            Waveforms appear after measuring.
          </div>
          {controls(false)}
        </>
      )}
    </section>
  );
}

function Nudge({ step, disabled, onClick }: { step: number; disabled: boolean; onClick: () => void }) {
  return (
    <Button
      size="sm"
      variant="outline"
      className="h-7 px-2 text-xs tabular-nums"
      disabled={disabled}
      aria-label={`${step > 0 ? "Add" : "Subtract"} ${Math.abs(step)} ms`}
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
  disabled,
  look,
  onView,
  onOffset,
  onRemeasure,
  controls,
}: {
  lanes: DockLanes;
  view: View;
  offsetMs: number;
  disabled: boolean;
  look: { percent: number; referenceAlpha: number; otherAlpha: number; shape: Shape; fill: Fill };
  onView: (view: View) => void;
  onOffset: (offsetMs: number) => void;
  onRemeasure: (() => void) | null;
  controls: (loading: boolean) => ReactNode;
}) {
  const { reference, other, seq } = lanes;
  const [measure, width] = useWidth<HTMLDivElement>();
  const area = useRef<HTMLDivElement | null>(null);
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const drag = useRef<Drag | null>(null);
  const [dragging, setDragging] = useState(false);
  const stamp = useSchemeStamp();
  const durationMs = reference.durationMs;
  const pixels = width * (typeof window === "undefined" ? 1 : window.devicePixelRatio || 1);

  const referenceSpan = { fromMs: view.fromMs, toMs: view.fromMs + view.spanMs };
  const otherSpan = otherRange(view, offsetMs);
  const referencePeaks = useLanePeaks(reference, seq, referenceSpan, view.spanMs, pixels);
  const otherPeaks = useLanePeaks(other, seq, otherSpan, view.spanMs, pixels);
  const marked = view.spanMs <= ONSET_MAX_SPAN_MS && width > 0;
  const referenceOnsets = useOnsets(reference, seq, marked ? referenceSpan : null);
  const otherOnsets = useOnsets(other, seq, marked ? otherSpan : null);

  useEffect(() => {
    if (canvas.current === null || width <= 0) return;
    drawDock(
      canvas.current,
      width,
      [
        {
          overview: referencePeaks.overview,
          detail: referencePeaks.detail,
          peak: referencePeaks.peak,
          outline: false,
          shiftMs: 0,
          color: token("--category-audio"),
          alpha: look.referenceAlpha / 100,
          onsets: referenceOnsets.curve,
          onsetEdge: "top",
        },
        {
          overview: otherPeaks.overview,
          detail: otherPeaks.detail,
          peak: otherPeaks.peak,
          outline: look.fill === "outline",
          shiftMs: offsetMs,
          color: token("--waveform-added"),
          alpha: look.otherAlpha / 100,
          onsets: otherOnsets.curve,
          onsetEdge: "bottom",
        },
      ],
      view,
      look.percent,
      look.shape,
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
    offsetMs,
    look.percent,
    look.referenceAlpha,
    look.otherAlpha,
    look.shape,
    look.fill,
    width,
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

  function down(event: PointerEvent<HTMLCanvasElement>) {
    if (event.button !== 0 || disabled) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { pointer: event.pointerId, x: event.clientX, spanMs: view.spanMs, offsetMs };
    setDragging(true);
  }

  function move(event: PointerEvent<HTMLCanvasElement>) {
    const start = drag.current;
    if (start === null || start.pointer !== event.pointerId) return;
    onOffset(dragOffset(start.offsetMs, event.clientX - start.x, width, start.spanMs));
  }

  function up(event: PointerEvent<HTMLCanvasElement>) {
    if (drag.current?.pointer !== event.pointerId) return;
    drag.current = null;
    setDragging(false);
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
        // The border sits here, so the canvas is exactly as wide as measured.
        className="relative rounded-sm border bg-background"
        style={{ height: CANVAS_HEIGHT + 2 }}
      >
        <canvas
          ref={canvas}
          role="img"
          aria-label={`Waveforms of the reference and of the track to add, moved by ${formatOffset(offsetMs)}, from ${rangeText}`}
          className={cn(
            "absolute inset-0 block h-full w-full rounded-sm",
            disabled ? "cursor-not-allowed" : dragging ? "cursor-grabbing" : "cursor-ew-resize",
          )}
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={up}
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
