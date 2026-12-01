import type { CueRow, Retime } from "@/bindings";

/**
 * Visual sync (D105): two scenes of the current row's subtitle, each a line put where it is
 * spoken. The window keeps which lines, where mpv stood for each scene and what was set; the
 * backend moves the cues (`retimeSubtitle`) and checks the line through the two points
 * (`retimeCheck`).
 */

export type SceneKey = "a" | "b";

export type Scene = {
  /** The cue's index; null: the default (first cue for A, last for B). */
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

/** The cue of a scene: the chosen one, else the first (A) or last (B) cue; null without cues. */
export function lineOf(visual: VisualSync, which: SceneKey, cues: CueRow[]): CueRow | null {
  const chosen = visual[which].line;
  if (chosen !== null) return cues.find((c) => c.index === chosen) ?? null;
  return (which === "a" ? cues[0] : cues[cues.length - 1]) ?? null;
}

/** Where mpv stands for a scene: as it was left, else at its line. */
export function positionOf(visual: VisualSync, which: SceneKey, cues: CueRow[]): number | null {
  return visual[which].pos ?? lineOf(visual, which, cues)?.startMs ?? null;
}

/** Another line for a scene: mpv goes there, and what was set no longer counts. */
export function pickLine(visual: VisualSync, which: SceneKey, cue: CueRow): VisualSync {
  return { ...visual, [which]: { line: cue.index, pos: cue.startMs, set: null }, active: which };
}

/** mpv stands at `pos` for a scene (a step, "Go to line"); that scene is the one shown. */
export function moveTo(visual: VisualSync, which: SceneKey, pos: number): VisualSync {
  return { ...visual, [which]: { ...visual[which], pos }, active: which };
}

/** "Set A here": the scene's line is spoken at `pos`. */
export function setHere(visual: VisualSync, which: SceneKey, pos: number): VisualSync {
  return { ...visual, [which]: { ...visual[which], pos, set: pos }, active: which };
}

/** The move the two set scenes make; null until both are set. */
export function pointsOf(visual: VisualSync, cues: CueRow[]): Retime | null {
  const a = lineOf(visual, "a", cues);
  const b = lineOf(visual, "b", cues);
  if (a === null || b === null || visual.a.set === null || visual.b.set === null) return null;
  return { kind: "points", a: { from: a.startMs, to: visual.a.set }, b: { from: b.startMs, to: visual.b.set } };
}

/**
 * The cues a search finds, at most `limit`: by text (any case), by number ("#212" or "212") or by
 * time ("23:29"); all for an empty search.
 */
export function findCues(cues: CueRow[], search: string, limit = 200): CueRow[] {
  const query = search.trim().toLowerCase();
  if (query === "") return cues.slice(0, limit);
  const number = /^#?\d+$/.test(query) ? Number(query.replace("#", "")) : null;
  return cues
    .filter((c) => c.index === number || c.start.includes(query) || c.text.toLowerCase().includes(query))
    .slice(0, limit);
}
