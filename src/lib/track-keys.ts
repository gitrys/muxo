import { TRACK_ROW_SHORTCUTS, actionOf, ariaShortcuts, type KeyLike, type RowAction } from "./shortcuts";

export type { RowAction } from "./shortcuts";

/**
 * The action a key stands for on a focused track row, or `null` for keys the row leaves to the
 * browser. Only for the row itself: fields and buttons in it keep their own keys. The keys are
 * those of the shortcut list (D32).
 */
export function rowAction(event: KeyLike): RowAction | null {
  return actionOf(TRACK_ROW_SHORTCUTS, event);
}

/** The keys above, for `aria-keyshortcuts`. */
export const ROW_SHORTCUTS = ariaShortcuts(TRACK_ROW_SHORTCUTS);
