/**
 * Rows that change place glide there instead of jumping (D99). A row is any element with a
 * `data-motion` key inside the animated area; it is found again by that key, not by its element,
 * because a track that changes between kept and removed is a new element in another group.
 */

/** How long a row glides to its new place. */
export const MOVE_MS = 200;
/** How long a new row fades in. */
export const FADE_MS = 150;
/** Fast at first, slow at the end: the row arrives softly. */
export const EASING = "cubic-bezier(0.2, 0, 0, 1)";
/** Shifts smaller than this (sub-pixel rounding) do not move. */
const MIN_SHIFT = 1;

/** The top of each row on the screen, by its `data-motion` key. */
export type RowTops = ReadonlyMap<string, number>;

/**
 * What has to move after a change: for each row that is there before and after, how far up (+)
 * or down (−) it has to start so it seems to stay where it was; and the rows that are new. Rows
 * that are gone have nothing left to show.
 */
export function rowShifts(before: RowTops, after: RowTops): { moved: [string, number][]; added: string[] } {
  const moved: [string, number][] = [];
  const added: string[] = [];
  for (const [key, top] of after) {
    const was = before.get(key);
    if (was === undefined) added.push(key);
    else if (Math.abs(was - top) >= MIN_SHIFT) moved.push([key, was - top]);
  }
  return { moved, added };
}

/** The rows inside `area`, by key. */
export function motionRows(area: HTMLElement): Map<string, HTMLElement> {
  const rows = new Map<string, HTMLElement>();
  for (const row of area.querySelectorAll<HTMLElement>("[data-motion]")) {
    const key = row.dataset.motion;
    if (key) rows.set(key, row);
  }
  return rows;
}

/** Where each row is on the screen now, a running glide included. */
export function rowTops(rows: ReadonlyMap<string, HTMLElement>): Map<string, number> {
  const tops = new Map<string, number>();
  for (const [key, row] of rows) tops.set(key, row.getBoundingClientRect().top);
  return tops;
}

/** Whether the system asks for less motion (Windows "Animation effects" off, GNOME "Reduce animation"). */
export function systemReducesMotion(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
