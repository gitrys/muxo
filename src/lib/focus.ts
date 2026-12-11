// Shared focus styles (audit 2026-12-11, ta04 A1/A2; style guide 11.1). One focus style for the whole app:
// a 2 px ring in full `--ring` colour, which `contrast.test.ts` checks at 3:1 against the background.

/** Focus ring for buttons, chips, switches and other single controls. */
export const FOCUS_RING = "outline-hidden focus-visible:ring-2 focus-visible:ring-ring";

/** Focus ring drawn inside the element, for rows of a list that sit edge to edge. */
export const FOCUS_RING_INSET = "outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring";

/**
 * Highlighted entry of a context or "⋯" menu. Radix moves focus to the entry under the mouse as well, so a
 * strong ring would follow every hover. The accent tint alone is ~1.1:1 against the menu, so a slim bar in
 * --primary on the left (like the selected row in the result list, 3:1 in every scheme) marks the entry
 * Enter will trigger. A stronger tint would push the text under 4.5:1 in Solarized dark. The entry must be `relative`.
 */
export const MENU_ITEM_HIGHLIGHT =
  "focus:bg-accent focus:text-accent-foreground focus:before:absolute focus:before:inset-y-1 focus:before:left-0 focus:before:w-1 focus:before:rounded-pill focus:before:bg-primary focus:before:content-['']";
