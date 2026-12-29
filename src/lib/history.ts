import type { HistoryStepped } from "@/bindings";
import { actionOf, HISTORY_SHORTCUTS, type HistoryAction, type KeyLike } from "@/lib/shortcuts";
import { joinAll, type ListJoin } from "@/lib/short-list";
import { selectsText, type SelectAllTarget } from "@/lib/select-all";

/** Undo and redo of the user's changes (D63, issue #14), across all files, as in the old app. */
export type { HistoryAction };

/**
 * What a key does in the Main tab: undo, redo or nothing. A text field keeps its own Ctrl+Z, and
 * nothing happens while a dialog or a menu is open or another handler took the key already.
 */
export function historyKeyAction(
  event: KeyLike & { defaultPrevented: boolean },
  target: SelectAllTarget,
  overlayOpen: boolean,
): HistoryAction | null {
  if (event.defaultPrevented || overlayOpen || selectsText(target)) return null;
  return actionOf(HISTORY_SHORTCUTS, event);
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** The message after an undo or a redo, e.g. "Undone: Change audio track 2 · a.mkv". */
export function describeStepped(stepped: HistoryStepped, action: HistoryAction, join: ListJoin = joinAll): string {
  const done = `${action === "undo" ? "Undone" : "Redone"}: ${stepped.label}`;
  if (stepped.skipped.length === 0) return done;
  const list = join(stepped.skipped.map((s) => `${fileName(s.path)} (${s.reason})`));
  return `${done}. Left out: ${list}`;
}
