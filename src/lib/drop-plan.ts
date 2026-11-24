/**
 * What a drop from the folder sidebar does (D43), as in the old app: videos and folders go into
 * the file list wherever they land; subtitles go to the file they land on (a row of the list or
 * the open file in the details), never to the list as such. On a season heading they go to its
 * episodes, through the dialog that assigns them (D60).
 */
import type { DragItem } from "./app-drag";

export type DropTarget =
  | { kind: "list" }
  /** A listed file; `locked` while it waits for or is in a remux (it takes no subtitles then). */
  | { kind: "file"; path: string; locked: boolean }
  /** A season heading of the list (D60): its id as in `groupFiles`. */
  | { kind: "season"; id: string };

export type DropPlan = {
  /** Videos and folders to add to the list. */
  addPaths: string[];
  /** The file the subtitles go to; null when none do. */
  subtitlesTo: string | null;
  subtitles: string[];
  /** Subtitles for the episodes of a season (D60), assigned in a dialog; null when none. */
  toSeason: { id: string; subtitles: string[] } | null;
};

export function dropPlan(items: DragItem[], target: DropTarget): DropPlan {
  const addPaths = items.filter((item) => item.kind !== "subtitle").map((item) => item.path);
  const subtitles = items.filter((item) => item.kind === "subtitle").map((item) => item.path);
  const takesSubtitles = target.kind === "file" && !target.locked && subtitles.length > 0;
  return {
    addPaths,
    subtitlesTo: takesSubtitles ? target.path : null,
    subtitles: takesSubtitles ? subtitles : [],
    toSeason: target.kind === "season" && subtitles.length > 0 ? { id: target.id, subtitles } : null,
  };
}

/** The frame around the place a drop lands on (the list, a file row, the details). */
export const DROP_FRAME = "outline-2 outline-dashed -outline-offset-2 outline-primary";

/** Whether the drop does anything; else the cursor says "not allowed". */
export function acceptsDrop(plan: DropPlan): boolean {
  return plan.addPaths.length > 0 || plan.subtitlesTo !== null || plan.toSeason !== null;
}

/** The text next to the pointer: the name of one entry, else how many of what. */
export function describeDrag(items: DragItem[]): string {
  if (items.length === 1) return items[0].name;
  const kinds = new Set(items.map((item) => item.kind));
  if (kinds.size > 1) return `${items.length} items`;
  const kind = items[0]?.kind;
  return `${items.length} ${kind === "subtitle" ? "subtitles" : kind === "video" ? "videos" : "folders"}`;
}
