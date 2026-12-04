import type { KeyboardEvent } from "react";
import type { AlignResult_Serialize } from "@/bindings";
import { formatOffset } from "@/lib/audio-sync";
import { chartScale, formatClock, pointLabel, type ChartPoint } from "@/lib/audio-view";
import { cn } from "@/lib/utils";
import { useWidth } from "./use-width";

const LEFT = 64;
const RIGHT = 8;
const TOP = 8;
const BOTTOM = 20;

/** "12:31" for the axis: the clock without its milliseconds. */
function axisClock(ms: number): string {
  return formatClock(ms).replace(/\.\d+$/, "");
}

/**
 * The offset each measured window found, over the reference's time (D143): flat for a constant
 * offset, sloped for another speed, broken for another cut. The line the result comes from is
 * solid, the offset in the field dashed. A point (a button) shows its place in the waveforms.
 */
export function OffsetChart({
  result,
  fieldOffsetMs,
  height,
  onPick,
}: {
  result: AlignResult_Serialize;
  fieldOffsetMs: number | null;
  /** In CSS pixels, axis included. */
  height: number;
  onPick: (atMs: number) => void;
}) {
  const [measure, width] = useWidth<HTMLDivElement>();
  const scale = chartScale(result, fieldOffsetMs);
  const plotWidth = Math.max(1, width - LEFT - RIGHT);
  const plotHeight = height - TOP - BOTTOM;
  const x = (atMs: number) => LEFT + (atMs / scale.durationMs) * plotWidth;
  const y = (offsetMs: number) => TOP + ((scale.highMs - offsetMs) / (scale.highMs - scale.lowMs)) * plotHeight;
  const middle = (scale.lowMs + scale.highMs) / 2;
  const lineClass = result.verdict === "constant" ? "stroke-success" : "stroke-warning";

  function keyDown(event: KeyboardEvent, atMs: number) {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      onPick(atMs);
    }
  }

  function mark(point: ChartPoint) {
    const px = x(point.atMs);
    if (point.clipped !== null) {
      // An outlier at the edge, pointing where it lies.
      const edge = point.clipped === "above" ? TOP + 1 : TOP + plotHeight - 1;
      const tip = point.clipped === "above" ? -6 : 6;
      return (
        <path
          d={`M ${px - 4} ${edge} L ${px + 4} ${edge} L ${px} ${edge + tip} Z`}
          className="fill-muted-foreground"
        />
      );
    }
    return (
      <circle
        cx={px}
        cy={y(point.offsetMs)}
        r={4}
        className={cn(
          point.used ? "fill-success stroke-success" : "fill-card stroke-muted-foreground",
          !point.sure && "opacity-50",
        )}
        strokeWidth={1.5}
      />
    );
  }

  return (
    <div className="flex flex-col gap-1 pb-3">
      <span className="text-xs font-medium text-muted-foreground">Offset over time</span>
      <div ref={measure} className="w-full" style={{ height }}>
        {width > 0 && (
          <svg
            width={width}
            height={height}
            className="block overflow-visible text-[10px]"
            role="group"
            aria-label="Offset each measured window found, over the reference's time"
          >
            <defs>
              <clipPath id="offset-chart-plot">
                <rect x={LEFT} y={TOP} width={plotWidth} height={plotHeight} />
              </clipPath>
            </defs>
            <rect x={LEFT} y={TOP} width={plotWidth} height={plotHeight} className="fill-none stroke-border" />
            {[scale.highMs, middle, scale.lowMs].map((ms) => (
              <text
                key={ms}
                x={LEFT - 6}
                y={y(ms)}
                textAnchor="end"
                dominantBaseline="middle"
                className="fill-muted-foreground tabular-nums"
              >
                {formatOffset(Math.round(ms))}
              </text>
            ))}
            <text x={LEFT} y={height - 4} className="fill-muted-foreground tabular-nums">
              0:00
            </text>
            <text x={LEFT + plotWidth} y={height - 4} textAnchor="end" className="fill-muted-foreground tabular-nums">
              {axisClock(scale.durationMs)}
            </text>
            <g clipPath="url(#offset-chart-plot)">
              {scale.line !== null && (
                <line
                  x1={x(0)}
                  y1={y(scale.line.startMs)}
                  x2={x(scale.durationMs)}
                  y2={y(scale.line.endMs)}
                  className={lineClass}
                  strokeWidth={1.5}
                />
              )}
              {scale.fieldMs !== null && (
                <line
                  x1={x(0)}
                  y1={y(scale.fieldMs)}
                  x2={x(scale.durationMs)}
                  y2={y(scale.fieldMs)}
                  className="stroke-primary"
                  strokeWidth={1}
                  strokeDasharray="4 3"
                />
              )}
            </g>
            {scale.points.map((point) => (
              <g
                key={point.atMs}
                role="button"
                tabIndex={0}
                aria-label={`${pointLabel(point)}. Show it in the waveforms.`}
                className="cursor-pointer outline-none [&:focus-visible_.ring]:opacity-100"
                onClick={() => onPick(point.atMs)}
                onKeyDown={(event) => keyDown(event, point.atMs)}
              >
                <title>{pointLabel(point)}</title>
                {/* A wider target than the mark, and the focus ring. */}
                <circle
                  cx={x(point.atMs)}
                  cy={point.clipped === null ? y(point.offsetMs) : point.clipped === "above" ? TOP + 4 : TOP + plotHeight - 4}
                  r={8}
                  className="ring fill-transparent stroke-ring opacity-0"
                  strokeWidth={2}
                />
                {mark(point)}
              </g>
            ))}
          </svg>
        )}
      </div>
      <p className="flex flex-wrap gap-x-4 gap-y-0.5 text-xs text-muted-foreground">
        <span>
          <span className="text-success" aria-hidden>
            ●
          </span>{" "}
          on the line
        </span>
        <span>
          <span aria-hidden>○</span> off the line or unsure
        </span>
        {scale.line !== null && <span>— measured</span>}
        <span>
          <span className="text-primary" aria-hidden>
            - -
          </span>{" "}
          in the field
        </span>
        <span>Choose a point to see it in the waveforms.</span>
      </p>
    </div>
  );
}
