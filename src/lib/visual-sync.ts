import type { CueRow, Retime, VisualLines_Serialize } from "@/bindings";

/**
 * Visual sync (D105): two scenes of the current row's subtitle, each a line put where it is
 * spoken. The window keeps which lines, where mpv stood for each scene and what was set; the
 * backend moves the cues (`retimeSubtitle`) and checks the line through the two points
 * (`retimeCheck`).
 */

export type SceneKey = "a" | "b";

export type Scene = {
  /** The cue's index; null: the default (`defaultLine`). */
  line: number | null;
  /** Where mpv stood for this scene, in ms; null: at the line. */
  pos: number | null;
  /** Where the line is spoken, as set ("Set A here"); null: not set yet. */
  set: number | null;
};

export type VisualSync = {
  /** The row this belongs to; another row starts anew. */
  rowKey: string;
  a: Scene;
  b: Scene;
  /** The scene mpv shows. */
  active: SceneKey;
  /** mpv shows the subtitle moved as the two points say. */
  preview: boolean;
};

const EMPTY: Scene = { line: null, pos: null, set: null };

export function startVisual(rowKey: string): VisualSync {
  return { rowKey, a: EMPTY, b: EMPTY, active: "a", preview: false };
}

/**
 * The line a scene starts on (setting "Visual sync", D105 addendum): A on the `fromStart`-th
 * cue, B on the `fromEnd`-th from the end. A subtitle with fewer cues, or numbers that would put
 * B before A, starts on the first and the last cue. Null without cues.
 */
export function defaultLine(cues: CueRow[], which: SceneKey, lines: VisualLines_Serialize): CueRow | null {
  if (cues.length === 0) return null;
  const a = Math.min(Math.max(lines.fromStart, 1), cues.length) - 1;
  const b = cues.length - Math.min(Math.max(lines.fromEnd, 1), cues.length);
  const [first, last] = a < b ? [a, b] : [0, cues.length - 1];
  return cues[which === "a" ? first : last];
}

/** The cue of a scene: the chosen one, else its default line; null without cues. */
export function lineOf(visual: VisualSync, which: SceneKey, cues: CueRow[], lines: VisualLines_Serialize): CueRow | null {
  const chosen = visual[which].line;
  if (chosen !== null) return cues.find((c) => c.index === chosen) ?? null;
  return defaultLine(cues, which, lines);
}

/** Where mpv stands for a scene: as it was left, else at its line. */
export function positionOf(
  visual: VisualSync,
  which: SceneKey,
  cues: CueRow[],
  lines: VisualLines_Serialize,
): number | null {
  return visual[which].pos ?? lineOf(visual, which, cues, lines)?.startMs ?? null;
}

/** Another line for a scene: mpv goes there, and what was set no longer counts. */
export function pickLine(visual: VisualSync, which: SceneKey, cue: CueRow): VisualSync {
  return { ...visual, [which]: { line: cue.index, pos: cue.startMs, set: null }, active: which };
}

/** mpv stands at `pos` for a scene (a step, "Go to line"); that scene is the one shown. */
export function moveTo(visual: VisualSync, which: SceneKey, pos: number): VisualSync {
  return { ...visual, [which]: { ...visual[which], pos }, active: which };
}

/**
 * Where a step of `ms` (±1 s, ±0.1 s) puts a scene standing at `pos`: counted by Muxo, never below
 * 0 (D186). mpv shows the frame there, but the scene keeps the time asked for, so steps add up
 * exactly instead of drifting by mpv's frames.
 */
export function steppedPos(pos: number, ms: number): number {
  return Math.max(0, pos + ms);
}

/** About one frame (24 fps and more): mpv standing this close to a scene stands on it. */
export const FRAME_SLACK_MS = 50;

/**
 * Where "Set A here" sets a scene standing at `pos` while mpv stands at `mpv` (D186): the scene's
 * own time when mpv only shows the frame there; mpv's when it stands elsewhere (moved or paused in
 * mpv itself).
 */
export function setPos(pos: number | null, mpv: number): number {
  return pos !== null && Math.abs(mpv - pos) <= FRAME_SLACK_MS ? pos : mpv;
}

/** "Set A here": the scene's line is spoken at `pos`. */
export function setHere(visual: VisualSync, which: SceneKey, pos: number): VisualSync {
  return { ...visual, [which]: { ...visual[which], pos, set: pos }, active: which };
}

/** The move the two set scenes make; null until both are set. */
export function pointsOf(visual: VisualSync, cues: CueRow[], lines: VisualLines_Serialize): Retime | null {
  const a = lineOf(visual, "a", cues, lines);
  const b = lineOf(visual, "b", cues, lines);
  if (a === null || b === null || visual.a.set === null || visual.b.set === null) return null;
  return { kind: "points", a: { from: a.startMs, to: visual.a.set }, b: { from: b.startMs, to: visual.b.set } };
}

/**
 * The cues a search finds, at most `limit`: by text (any case), by number ("#212" or "212") or by
 * time ("23:29"). An empty search lists every cue, so the list can open at the chosen line wherever
 * it is (plan 17d).
 */
export function findCues(cues: CueRow[], search: string, limit = 200): CueRow[] {
  const query = search.trim().toLowerCase();
  if (query === "") return cues;
  const number = /^#?\d+$/.test(query) ? Number(query.replace("#", "")) : null;
  return cues
    .filter((c) => c.index === number || c.start.includes(query) || c.text.toLowerCase().includes(query))
    .slice(0, limit);
}
