import type { CueRow } from "@/bindings";

/**
 * Moving the cues by hand (D104): the numbers the "Manual sync" panel shows. The cues themselves
 * are moved by the backend (`retimeSubtitle`); this only says what will happen.
 */

/** `ms` as an SRT time, "HH:MM:SS,mmm"; below 0 counts as 0, as the backend writes it. */
export function srtTime(ms: number): string {
  const v = Math.max(0, Math.round(ms));
  const pad = (n: number, width: number) => String(n).padStart(width, "0");
  return `${pad(Math.floor(v / 3_600_000), 2)}:${pad(Math.floor((v % 3_600_000) / 60_000), 2)}:${pad(Math.floor((v % 60_000) / 1000), 2)},${pad(v % 1000, 3)}`;
}

/** "Play 2 s and back", "Play 2.5 s and back" (D106). */
export function playLabel(ms: number): string {
  const seconds = ms / 1000;
  return `Play ${Number.isInteger(seconds) ? seconds : seconds.toFixed(1)} s and back`;
}

/** "+1.500 s", "−0.100 s", "0.000 s". */
export function shiftText(ms: number): string {
  if (ms === 0) return "0.000 s";
  return `${ms > 0 ? "+" : "−"}${(Math.abs(ms) / 1000).toFixed(3)} s`;
}

/** The first, a middle and the last cue, before and after a shift by `ms` (fewer when there are fewer). */
export function shiftSamples(cues: CueRow[], ms: number): { index: number; before: string; after: string }[] {
  if (cues.length === 0) return [];
  const picks = [...new Set([0, Math.floor((cues.length - 1) / 2), cues.length - 1])];
  return picks.map((i) => {
    const cue = cues[i];
    return { index: cue.index, before: srtTime(cue.startMs), after: srtTime(cue.startMs + ms) };
  });
}

/**
 * Seconds as typed ("1.5", "-0,25", "+2", "−0.1") in whole ms; null for anything else. Larger
 * than a day is a typing slip.
 */
export function parseShift(text: string): number | null {
  const normalized = text.trim().replace(",", ".").replace("−", "-");
  if (!/^[+-]?(\d+(\.\d*)?|\.\d+)$/.test(normalized)) return null;
  const ms = Math.round(Number(normalized) * 1000);
  return Number.isFinite(ms) && Math.abs(ms) <= 86_400_000 ? ms : null;
}
