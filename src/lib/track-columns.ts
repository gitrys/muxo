import type { FlagStyle, TrackFlag } from "@/bindings";

/**
 * The columns of the track table from one list (audit 2026-12-11 ta05 D14, D206): the grid, the
 * flag grids and the table's least width are built from these numbers, so a change of a column
 * (like "Enabled" leaving, W1) is one change here. In rem.
 */

/** Position, action, ID, type (codec and channels below), language ("was …" below). */
const FIXED_REM = [3, 6.5, 2, 9, 8.75];
/** The title takes what is left, at least this. */
const TITLE_MIN_REM = 14;
/** "Why". */
const WHY_REM = 4;
/** The gap between all columns (`gap-x-2`). */
export const COLUMN_GAP_REM = 0.5;
/** `px-4` on both sides of the head and the rows. */
const PADDING_REM = 2;
/** Room after the flags before "Why" (D39). */
const FLAG_ROOM_REM = 1;

/** The flags the table shows, in its order. "Enabled" is not one of them: a kept track is always on (W1, D206). */
export const SHOWN_FLAGS: readonly TrackFlag[] = ["default", "forced", "hearingImpaired", "commentary", "original"];

/** A flag as a letter: one box of 1rem each, 0.5rem apart (24 px, D39). */
const LETTER_REM = 1;
const LETTER_GAP_REM = 0.5;

/** A flag as a word: one place per flag, sized to the word (D42), 0.25rem apart. */
const WORD_REM: Partial<Record<TrackFlag, number>> = {
  default: 3.25,
  forced: 3,
  hearingImpaired: 2.5,
  commentary: 3,
  original: 3.5,
};
const WORD_GAP_REM = 0.25;

const rem = (n: number) => `${n}rem`;

/** The width of the flags in one style, without the room after them. */
function flagsWidth(style: FlagStyle): number {
  const n = SHOWN_FLAGS.length;
  if (style === "words") {
    return SHOWN_FLAGS.reduce((sum, flag) => sum + (WORD_REM[flag] ?? 0), 0) + (n - 1) * WORD_GAP_REM;
  }
  return n * LETTER_REM + (n - 1) * LETTER_GAP_REM;
}

/** The grid of the head and the rows. */
export function tableColumns(style: FlagStyle): string {
  return [...FIXED_REM.map(rem), `minmax(${rem(TITLE_MIN_REM)},1fr)`, rem(flagsWidth(style) + FLAG_ROOM_REM), rem(WHY_REM)].join(
    " ",
  );
}

/**
 * The table's least width: the columns, their gaps and the padding. Fixed instead of `min-w-max`,
 * so the title takes what is left and not the width of the longest title: every file shows its
 * columns in the same places (D39).
 */
export function tableMinWidth(style: FlagStyle): string {
  const columns = [...FIXED_REM, TITLE_MIN_REM, flagsWidth(style) + FLAG_ROOM_REM, WHY_REM];
  return rem(columns.reduce((a, b) => a + b, 0) + (columns.length - 1) * COLUMN_GAP_REM + PADDING_REM);
}

/** The grid of the flags inside their column, for the head and the rows. */
export function flagColumns(style: FlagStyle): { gridTemplateColumns: string; columnGap: string } {
  return style === "words"
    ? { gridTemplateColumns: SHOWN_FLAGS.map((flag) => rem(WORD_REM[flag] ?? 0)).join(" "), columnGap: rem(WORD_GAP_REM) }
    : { gridTemplateColumns: `repeat(${SHOWN_FLAGS.length},${rem(LETTER_REM)})`, columnGap: rem(LETTER_GAP_REM) };
}
