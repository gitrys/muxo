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
/** One Web Animations call: the keyframes and their timing. */
export interface RowAnimation {
  keyframes: Keyframe[];
  options: KeyframeAnimationOptions;
}

/** A row that moves `shift` px down (+) or up (−) from where it was to where it is. */
export function glide(shift: number): RowAnimation {
  return {
    keyframes: [{ transform: `translateY(${shift}px)` }, { transform: "translateY(0)" }],
    options: { duration: MOVE_MS, easing: EASING },
  };
}

/**
 * A new row: it fades in, only the start given, so the end is the row's own opacity (a removed
 * track stays dimmed). It also opens from the top with the duration and curve of `glide`, so its
 * lower edge moves exactly with the row below, which glides down by its height; the rows below
 * never pass over it (D99 addendum).
 *
 * Several new rows in a row open as one block (D157): the rows below glide by the whole block, so
 * a row `from`–`to` of the way down the block stays hidden until the block's edge reaches it and
 * is open once the edge has passed it (see `appearSpans`). The curve lies on the whole animation
 * and the keyframes in between are linear, so the edge keeps pace with the row below.
 */
export function appear(from = 0, to = 1): RowAnimation[] {
  const hidden = "inset(0 0 100% 0)";
  const shown = "inset(0)";
  const opening: Keyframe[] =
    from <= 0 && to >= 1
      ? [{ clipPath: hidden }, { clipPath: shown }]
      : [
          { clipPath: hidden, offset: 0 },
          ...(from > 0 ? [{ clipPath: hidden, offset: from }] : []),
          { clipPath: shown, offset: Math.min(to, 1) },
          ...(to < 1 ? [{ clipPath: shown, offset: 1 }] : []),
        ];
  return [
    { keyframes: [{ opacity: 0, offset: 0 }], options: { duration: FADE_MS, easing: EASING } },
    { keyframes: opening, options: { duration: MOVE_MS, easing: EASING } },
  ];
}

/** A row in page order after a change: where it is and whether it is new. */
export interface PlacedRow {
  key: string;
  top: number;
  height: number;
  added: boolean;
}

/**
 * For each new row, which part of its block it is, as `from` and `to` between 0 and 1: new rows
 * that follow each other in `rows` (page order) open as one block (D157). A row alone is 0–1.
 */
export function appearSpans(rows: readonly PlacedRow[]): Map<string, { from: number; to: number }> {
  const spans = new Map<string, { from: number; to: number }>();
  let block: PlacedRow[] = [];
  const close = () => {
    const first = block[0];
    const last = block[block.length - 1];
    if (first === undefined || last === undefined) return;
    const height = last.top + last.height - first.top;
    for (const row of block) {
      spans.set(
        row.key,
        height > 0
          ? { from: (row.top - first.top) / height, to: (row.top + row.height - first.top) / height }
          : { from: 0, to: 1 },
      );
    }
    block = [];
  };
  for (const row of rows) {
    if (row.added) block.push(row);
    else close();
  }
  close();
  return spans;
}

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

/**
 * Whether the animated area is on the page: a hidden ancestor (`display: none`) leaves it no box,
 * and every row would measure 0. The area itself is `display: contents` and never has a box, so
 * its parent is asked.
 */
export function isShown(area: HTMLElement): boolean {
  const parent = area.parentElement;
  return parent !== null && parent.getClientRects().length > 0;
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
