/**
 * Interface zoom (D78): steps and what Ctrl + mouse wheel and Ctrl + plus / minus / 0 mean. The backend
 * keeps and applies the value (`zoom` of the appearance) and gives its limits (`ZOOM_LIMITS`, D86); the
 * step of the keys and the wheel is the window's own.
 */

import { ZOOM_LIMITS } from "@/bindings";
import type { KeyLike } from "./shortcuts";

export const ZOOM = { ...ZOOM_LIMITS, step: 5 } as const;

export type ZoomDirection = "in" | "out";

/**
 * The zoom one step in or out, on the step grid (105 → 110 in, 103 → 100 out) and inside the limits. At a limit it
 * stays there.
 */
export function nextZoom(current: number, direction: ZoomDirection): number {
  const steps = current / ZOOM.step;
  const next = direction === "in" ? (Math.floor(steps) + 1) * ZOOM.step : (Math.ceil(steps) - 1) * ZOOM.step;
  return Math.max(ZOOM.min, Math.min(ZOOM.max, next));
}

/** "max" / "min" at a limit, so the indicator says why nothing changes. */
export function zoomLimit(zoom: number): "max" | "min" | null {
  return zoom >= ZOOM.max ? "max" : zoom <= ZOOM.min ? "min" : null;
}

/**
 * Ctrl + plus / minus / 0 (D78, keys approved by the user). By `key`, so the main keys and the number pad act the
 * same, and Ctrl + "=" (plus without Shift on a US keyboard) zooms in too. Shift may be held (US plus is Shift + "=");
 * Alt not, so AltGr combinations (Ctrl + Alt on Windows) never zoom.
 */
export function zoomKeyOf(event: KeyLike): ZoomDirection | "reset" | null {
  if (!(event.ctrlKey || event.metaKey) || event.altKey) return null;
  if (event.key === "+" || event.key === "=") return "in";
  if (event.key === "-") return "out";
  if (event.key === "0") return "reset";
  return null;
}

/**
 * A mouse wheel notch reports about 100 px (scaled by the zoom), so one event of at least this size is exactly one
 * step at every zoom level.
 */
const NOTCH_MIN_PX = 50;
/** Touchpad gestures send many small deltas; they are summed up to one step per this many pixels. */
const SMALL_DELTAS_PER_STEP_PX = 100;
/** A pause this long (ms) starts a new sum, so a leftover of an earlier gesture adds no step later. */
const SUM_RESET_MS = 300;

/**
 * Turns Ctrl + wheel events into zoom steps, as in the old app: one step per notch, small deltas summed up. Wheel up
 * (negative deltaY) zooms in; deltaMode 1/2 (lines/pages) always counts as one notch.
 */
export function createWheelStepper() {
  let sum = 0;
  let lastTime = Number.NEGATIVE_INFINITY;

  return (deltaY: number, deltaMode: number, timeStamp: number): ZoomDirection | null => {
    if (deltaY === 0 || !Number.isFinite(deltaY)) return null;
    const direction: ZoomDirection = deltaY < 0 ? "in" : "out";
    const pausedOrTurned = timeStamp - lastTime > SUM_RESET_MS || Math.sign(sum) !== Math.sign(deltaY);
    lastTime = timeStamp;
    if (deltaMode !== 0 || Math.abs(deltaY) >= NOTCH_MIN_PX) {
      sum = 0;
      return direction;
    }
    sum = pausedOrTurned ? deltaY : sum + deltaY;
    if (Math.abs(sum) < SMALL_DELTAS_PER_STEP_PX) return null;
    sum = 0;
    return direction;
  };
}
