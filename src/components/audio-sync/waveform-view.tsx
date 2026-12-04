import { useEffect, useRef, useState, type PointerEvent } from "react";
import { ChevronLeft, ChevronRight, LoaderCircle, ZoomIn, ZoomOut } from "lucide-react";
import { commands, type AlignPoint } from "@/bindings";
import { Button } from "@/components/ui/button";
import { formatOffset } from "@/lib/audio-sync";
import {
  bucketsFor,
  centerOn,
  clampView,
  dragOffset,
  formatClock,
  otherRange,
  OVERVIEW_BUCKETS,
  overviewSuffices,
  panBy,
  toMs,
  toPx,
  zoomAround,
  ZOOMS,
  type View,
} from "@/lib/audio-view";
import { messageOf, unwrap } from "@/lib/backend";
import { cn } from "@/lib/utils";
import { useWidth } from "./use-width";

/** An audio track of a measurement: its file, its id and how long it is. */
export type Lane = { path: string; track: number; durationMs: number };

/** A stretch of a track's own time. */
type Span = { fromMs: number; toMs: number };
/** Peaks of a stretch of a lane, drawn by their own time so stale ones still sit right. */
type Drawn = { lane: string; span: Span; min: (number | null)[]; max: (number | null)[] };

const LANE_HEIGHT = 64;
/** The strip under the reference with the measured windows. */
const MARKS_HEIGHT = 6;
/** Peaks of a closer view are asked for once it stood still this long (a drag moves it). */
const SETTLE_MS = 120;

function laneKey(lane: Lane, seq: number): string {
  return JSON.stringify([lane.path, lane.track, seq]);
}

/**
 * The peaks of `span` of `lane` in `buckets` slices (none while `span` is null), asked for after
 * `delayMs`; only the answer for the latest request counts. The last peaks of this lane stay to
 * be drawn while newer ones load.
 */
function usePeaks(lane: Lane, seq: number, span: Span | null, buckets: number, delayMs: number) {
  const which = laneKey(lane, seq);
  const fromMs = span === null ? null : Math.floor(span.fromMs);
  const toMs = span === null ? null : Math.ceil(span.toMs);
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
          setDrawn({ lane: which, span: { fromMs, toMs }, min: peaks.min, max: peaks.max });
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
    loading: span !== null && !done,
    error: done ? loaded.error : null,
  };
}

/** The peaks a lane shows: the closer ones when the view needs them, the overview meanwhile. */
function useLanePeaks(lane: Lane, seq: number, span: Span, spanMs: number, widthPx: number) {
  const buckets = bucketsFor(widthPx, spanMs);
  const overviewBuckets = Math.max(1, Math.min(OVERVIEW_BUCKETS, Math.floor(lane.durationMs * 8)));
  const shown = widthPx > 0;
  const overview = usePeaks(lane, seq, shown ? { fromMs: 0, toMs: lane.durationMs } : null, overviewBuckets, 0);
  const closer = shown && !overviewSuffices(spanMs, buckets, lane.durationMs);
  const detail = usePeaks(lane, seq, closer ? span : null, buckets, SETTLE_MS);
  return {
    drawn: (closer ? detail.drawn : null) ?? overview.drawn,
    loading: overview.loading || detail.loading,
    error: overview.error ?? detail.error,
  };
}

/** A token of the colour scheme as a canvas colour, with `alpha` if given. */
function token(name: string, alpha?: number): string {
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return alpha === undefined ? `hsl(${value})` : `hsl(${value} / ${alpha})`;
}

/** Counts changes of the colour scheme (classes on <html>), so the canvases draw anew. */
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
 * Draws one lane: `drawn` (in the track's own time) moved by `shiftMs` onto the reference's time
 * of `view`; outside the track a shade, and under the reference the measured windows.
 */
function drawLane(
  canvas: HTMLCanvasElement,
  widthCss: number,
  drawn: Drawn | null,
  view: View,
  shiftMs: number,
  durationMs: number,
  marks: readonly AlignPoint[] | null,
) {
  const ratio = window.devicePixelRatio || 1;
  const width = Math.max(1, Math.round(widthCss * ratio));
  const height = Math.round(LANE_HEIGHT * ratio);
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
  const context = canvas.getContext("2d");
  if (context === null) return;
  context.clearRect(0, 0, width, height);
  const plot = marks === null ? height : height - MARKS_HEIGHT * ratio;
  const middle = plot / 2;

  const start = toPx(shiftMs, view, width);
  const end = toPx(shiftMs + durationMs, view, width);
  context.fillStyle = token("--muted", 0.7);
  if (start > 0) context.fillRect(0, 0, Math.min(start, width), plot);
  if (end < width) context.fillRect(Math.max(end, 0), 0, width - Math.max(end, 0), plot);
  context.fillStyle = token("--border");
  context.fillRect(0, Math.floor(middle), width, Math.max(1, Math.round(ratio / 2)));

  if (drawn !== null) {
    context.fillStyle = token("--category-audio");
    const count = drawn.max.length;
    const length = drawn.span.toMs - drawn.span.fromMs;
    for (let i = 0; i < count; i++) {
      const high = drawn.max[i];
      const low = drawn.min[i];
      if (high === null || high === undefined || low === null || low === undefined) continue;
      const x0 = toPx(drawn.span.fromMs + (length * i) / count + shiftMs, view, width);
      const x1 = toPx(drawn.span.fromMs + (length * (i + 1)) / count + shiftMs, view, width);
      if (x1 < 0 || x0 > width) continue;
      const top = middle - high * middle * 0.95;
      const bottom = middle - low * middle * 0.95;
      context.fillRect(Math.floor(x0), top, Math.max(1, Math.ceil(x1) - Math.floor(x0)), Math.max(1, bottom - top));
    }
  }

  if (marks !== null) {
    const on = token("--success");
    const off = token("--muted-foreground");
    for (const mark of marks) {
      const x = toPx(mark.atMs, view, width);
      if (x < -2 * ratio || x > width + 2 * ratio) continue;
      context.fillStyle = mark.used ? on : off;
      context.fillRect(Math.round(x - ratio), plot + ratio, Math.max(2, Math.round(2 * ratio)), (MARKS_HEIGHT - 1) * ratio);
    }
  }
}

type Drag = { kind: "pan" | "offset"; pointer: number; x: number; view: View; offsetMs: number };

/**
 * The waveforms of the reference and of the track to add (D143), on the reference's time; the
 * second one moved by `offsetMs`. Dragging it changes the offset like typing does; dragging the
 * reference, the slider and the buttons look around; Ctrl+wheel zooms around the mouse.
 */
export function WaveformView({
  reference,
  other,
  seq,
  points,
  offsetMs,
  view,
  tempo,
  disabled,
  onView,
  onOffset,
  onRemeasure,
}: {
  reference: Lane;
  other: Lane;
  /** The measurement the lanes come from: its decoded tracks are drawn. */
  seq: number;
  points: readonly AlignPoint[];
  offsetMs: number;
  view: View;
  tempo: boolean;
  /** Moving the track is off (while it is written). */
  disabled: boolean;
  onView: (view: View) => void;
  onOffset: (offsetMs: number) => void;
  /** Measures again, when the decoded tracks are gone; `null` while that is not possible. */
  onRemeasure: (() => void) | null;
}) {
  const [measure, width] = useWidth<HTMLDivElement>();
  const lanes = useRef<HTMLDivElement | null>(null);
  const referenceCanvas = useRef<HTMLCanvasElement | null>(null);
  const otherCanvas = useRef<HTMLCanvasElement | null>(null);
  const drag = useRef<Drag | null>(null);
  const [dragging, setDragging] = useState<Drag["kind"] | null>(null);
  const stamp = useSchemeStamp();
  const durationMs = reference.durationMs;
  const pixels = width * (typeof window === "undefined" ? 1 : window.devicePixelRatio || 1);

  const referenceSpan = { fromMs: view.fromMs, toMs: view.fromMs + view.spanMs };
  const referencePeaks = useLanePeaks(reference, seq, referenceSpan, view.spanMs, pixels);
  const otherPeaks = useLanePeaks(other, seq, otherRange(view, offsetMs), view.spanMs, pixels);

  useEffect(() => {
    if (referenceCanvas.current !== null && width > 0)
      drawLane(referenceCanvas.current, width, referencePeaks.drawn, view, 0, reference.durationMs, points);
  }, [referencePeaks.drawn, view, reference.durationMs, points, width, stamp]);
  useEffect(() => {
    if (otherCanvas.current !== null && width > 0)
      drawLane(otherCanvas.current, width, otherPeaks.drawn, view, offsetMs, other.durationMs, null);
  }, [otherPeaks.drawn, view, offsetMs, other.durationMs, width, stamp]);

  // Ctrl+wheel zooms around the mouse. React listens to the wheel passively, so the browser's own
  // zoom could not be stopped there.
  useEffect(() => {
    const element = lanes.current;
    if (element === null) return;
    const wheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      const box = element.getBoundingClientRect();
      const atMs = toMs(event.clientX - box.left, view, box.width);
      onView(zoomAround(view, atMs, event.deltaY > 0 ? 1.25 : 0.8, durationMs));
    };
    element.addEventListener("wheel", wheel, { passive: false });
    return () => element.removeEventListener("wheel", wheel);
  }, [view, durationMs, onView]);

  function down(kind: Drag["kind"], event: PointerEvent<HTMLCanvasElement>) {
    if (event.button !== 0 || (kind === "offset" && disabled)) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { kind, pointer: event.pointerId, x: event.clientX, view, offsetMs };
    setDragging(kind);
  }

  function move(event: PointerEvent<HTMLCanvasElement>) {
    const start = drag.current;
    if (start === null || start.pointer !== event.pointerId) return;
    const dx = event.clientX - start.x;
    if (start.kind === "offset") onOffset(dragOffset(start.offsetMs, dx, width, start.view.spanMs));
    else onView(panBy(start.view, width > 0 ? -dx / width : 0, durationMs));
  }

  function up(event: PointerEvent<HTMLCanvasElement>) {
    if (drag.current?.pointer !== event.pointerId) return;
    drag.current = null;
    setDragging(null);
  }

  const center = view.fromMs + view.spanMs / 2;
  const wholeMs = Math.min(durationMs, view.spanMs);
  const error = referencePeaks.error ?? otherPeaks.error;
  const rangeText = `${formatClock(view.fromMs)} – ${formatClock(view.fromMs + view.spanMs)}`;

  return (
    <div className="flex flex-col gap-2 py-3">
      <div className="flex flex-wrap items-center gap-1.5">
        {ZOOMS.map((zoom) => {
          const spanMs = zoom.spanMs === null ? durationMs : Math.min(zoom.spanMs, durationMs);
          return (
            <Button
              key={zoom.label}
              size="sm"
              variant={wholeMs === spanMs ? "secondary" : "outline"}
              className="h-7 px-2 text-xs"
              aria-pressed={wholeMs === spanMs}
              onClick={() => onView(centerOn(center, zoom.spanMs, durationMs))}
            >
              {zoom.label}
            </Button>
          );
        })}
        <span className="mx-1 h-4 w-px bg-border" aria-hidden />
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2"
          aria-label="Zoom out"
          onClick={() => onView(zoomAround(view, center, 2, durationMs))}
        >
          <ZoomOut aria-hidden />
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2"
          aria-label="Zoom in"
          onClick={() => onView(zoomAround(view, center, 0.5, durationMs))}
        >
          <ZoomIn aria-hidden />
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2"
          aria-label="Earlier"
          onClick={() => onView(panBy(view, -0.5, durationMs))}
        >
          <ChevronLeft aria-hidden />
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2"
          aria-label="Later"
          onClick={() => onView(panBy(view, 0.5, durationMs))}
        >
          <ChevronRight aria-hidden />
        </Button>
        <span className="ml-auto flex items-center gap-2 text-xs text-muted-foreground tabular-nums">
          {(referencePeaks.loading || otherPeaks.loading) && (
            <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-label="Loading the waveforms" />
          )}
          {rangeText}
        </span>
      </div>

      <div ref={lanes} className="flex flex-col gap-1">
        <div ref={measure} className="flex flex-col gap-0.5">
          <span className="text-xs text-muted-foreground">Reference</span>
          <canvas
            ref={referenceCanvas}
            role="img"
            aria-label={`Waveform of the reference from ${rangeText}, with the measured windows below it`}
            className={cn("block w-full rounded-sm border", dragging === "pan" ? "cursor-grabbing" : "cursor-grab")}
            style={{ height: LANE_HEIGHT }}
            onPointerDown={(event) => down("pan", event)}
            onPointerMove={move}
            onPointerUp={up}
            onPointerCancel={up}
          />
        </div>
        <div className="flex flex-col gap-0.5">
          <span className="text-xs text-muted-foreground">
            Track to add, moved by <span className="tabular-nums">{formatOffset(offsetMs)}</span>
          </span>
          <canvas
            ref={otherCanvas}
            role="img"
            aria-label={`Waveform of the track to add from ${rangeText}, moved by ${formatOffset(offsetMs)}`}
            className={cn("block w-full rounded-sm border", disabled ? "cursor-not-allowed" : "cursor-ew-resize")}
            style={{ height: LANE_HEIGHT }}
            onPointerDown={(event) => down("offset", event)}
            onPointerMove={move}
            onPointerUp={up}
            onPointerCancel={up}
          />
        </div>
      </div>

      <input
        type="range"
        aria-label="Place in the reference"
        className="w-full accent-primary"
        min={0}
        max={Math.max(0, durationMs - view.spanMs)}
        step={Math.max(1, Math.round(view.spanMs / 20))}
        value={view.fromMs}
        disabled={view.spanMs >= durationMs}
        onChange={(event) => onView(clampView({ fromMs: Number(event.target.value), spanMs: view.spanMs }, durationMs))}
      />

      {error !== null && (
        <div className="flex flex-wrap items-center gap-2">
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
      {tempo && (
        <p className="text-xs text-warning">
          The tracks run at different speeds: with one offset they line up at one place only.
        </p>
      )}
      <p className="text-xs text-muted-foreground">
        Drag the lower track to move it; drag the upper one or use the slider to look around. Ctrl+wheel zooms.
      </p>
    </div>
  );
}
