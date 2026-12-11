/**
 * How a row in a list shows its state (style guide 2.3; audit 2026-12-11 ta05 D3, G13, D209):
 * the same in every list, so a selection made with Ctrl+click looks like one everywhere. Rows
 * with `ROW_SHOWN_IN_DETAILS` need `relative`.
 */

/** Under the mouse, not selected. */
export const ROW_HOVER = "hover:bg-accent";
/** Selected (one of a multi-selection, or the chosen row); stays tinted under the mouse. */
export const ROW_SELECTED = "bg-primary/10 hover:bg-primary/15";
/** The row the details beside the list show: selected plus a slim bar on the left. */
export const ROW_SHOWN_IN_DETAILS = `${ROW_SELECTED} before:absolute before:inset-y-1.5 before:left-0 before:w-[3px] before:rounded-full before:bg-primary before:content-['']`;
