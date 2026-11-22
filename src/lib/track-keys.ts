/** What a key does on a focused row of the track table (D23). */
export type RowAction =
  | "previous"
  | "next"
  | "first"
  | "last"
  | "toggleKeep"
  | "rename"
  | "language"
  | "moveUp"
  | "moveDown"
  | "toggleWhy";

type Key = { key: string; altKey: boolean; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean };

/**
 * The action a key stands for on a focused track row, or `null` for keys the row leaves to the
 * browser. Only for the row itself: fields and buttons in it keep their own keys.
 */
export function rowAction(event: Key): RowAction | null {
  const ctrl = event.ctrlKey || event.metaKey;
  if (event.shiftKey) return null;
  if (event.altKey) {
    if (ctrl) return null;
    if (event.key === "ArrowUp") return "moveUp";
    if (event.key === "ArrowDown") return "moveDown";
    return null;
  }
  if (ctrl) return event.key.toLowerCase() === "l" ? "language" : null;
  switch (event.key) {
    case "ArrowUp":
      return "previous";
    case "ArrowDown":
      return "next";
    case "Home":
      return "first";
    case "End":
      return "last";
    case " ":
      return "toggleKeep";
    case "F2":
      return "rename";
    case "Enter":
      return "toggleWhy";
    default:
      return null;
  }
}

/** The keys above, for `aria-keyshortcuts`. */
export const ROW_SHORTCUTS = "ArrowUp ArrowDown Home End Space F2 Control+L Alt+ArrowUp Alt+ArrowDown Enter";
