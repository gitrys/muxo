/**
 * Multi-selection of files, as in the old app (`use-queue-multi-select.ts`): Ctrl+click adds or
 * removes, Shift+click selects the range from the anchor, Ctrl+A selects all, Esc clears. It lives
 * next to the current file (the one the detail pane shows) and is not saved. Empty means only the
 * current file counts.
 */
export type MultiSelection = {
  ids: ReadonlySet<string>;
  /** Start of a Shift range: the last row clicked without Shift. */
  anchor: string | null;
};

export const EMPTY_SELECTION: MultiSelection = { ids: new Set(), anchor: null };

export type Modifiers = { ctrl: boolean; shift: boolean };

/**
 * Selection after choosing file `id` (click or arrow key). `current` is the file in the detail
 * pane, `order` the selectable files in screen order (for Shift ranges).
 */
export function nextSelection(
  prev: MultiSelection,
  current: string | null,
  id: string,
  mods: Modifiers,
  order: readonly string[],
): MultiSelection {
  if (mods.shift) {
    const from = prev.anchor ?? current ?? id;
    const a = order.indexOf(from);
    const b = order.indexOf(id);
    if (a < 0 || b < 0) return { ids: new Set([id]), anchor: id };
    return { ids: new Set(order.slice(Math.min(a, b), Math.max(a, b) + 1)), anchor: from };
  }
  if (mods.ctrl) {
    const ids = new Set(prev.ids.size > 0 ? prev.ids : current ? [current] : []);
    if (ids.has(id)) ids.delete(id);
    else ids.add(id);
    return { ids, anchor: id };
  }
  return { ids: new Set(), anchor: id };
}

/**
 * What a right-click or a drag on the row `id` acts on, as in Explorer: the selection when `id` is
 * part of it, else just `id`.
 */
export function pointerTargets(selection: MultiSelection, id: string): string[] {
  return selection.ids.size > 1 && selection.ids.has(id) ? [...selection.ids] : [id];
}

/**
 * What a key (Delete, Enter) acts on with the keyboard on the row `cursor`: the selected rows, else
 * that row. Ctrl+click on a selected row takes it out of the selection but leaves the keyboard on
 * it, so the row itself must not count while others are selected. Only rows in `order` count, so a
 * key never acts on rows a filter hides.
 */
export function keyboardTargets(selection: MultiSelection, cursor: string, order: readonly string[]): string[] {
  const selected = order.filter((id) => selection.ids.has(id));
  return selected.length > 0 ? selected : [cursor];
}

/** The selection without files that are no longer listed. */
export function pruneSelection(selection: MultiSelection, existing: ReadonlySet<string>): MultiSelection {
  const ids = [...selection.ids].filter((id) => existing.has(id));
  if (ids.length === selection.ids.size) return selection;
  return {
    ids: new Set(ids),
    anchor: selection.anchor !== null && existing.has(selection.anchor) ? selection.anchor : null,
  };
}

/**
 * The current file and the selection without the files that left the list (`removed`: listed
 * before, gone now). Kept in the state, not only filtered when shown: else files added again came
 * back selected, and the window thought something was still selected (ta_01, D35). Only files
 * that were listed are forgotten: a file just added may be chosen before the list with it arrives.
 */
export function forgetRemoved(
  current: string | null,
  selection: MultiSelection,
  removed: ReadonlySet<string>,
): { current: string | null; selection: MultiSelection } {
  if (removed.size === 0) return { current, selection };
  const ids = [...selection.ids].filter((id) => !removed.has(id));
  const anchor = selection.anchor !== null && removed.has(selection.anchor) ? null : selection.anchor;
  return {
    current: current !== null && removed.has(current) ? null : current,
    selection: ids.length === selection.ids.size && anchor === selection.anchor ? selection : { ids: new Set(ids), anchor },
  };
}

/** The paths listed in `before` that are not in `after`. */
export function removedPaths(before: readonly { path: string }[], after: readonly { path: string }[]): Set<string> {
  const now = new Set(after.map((f) => f.path));
  return new Set(before.map((f) => f.path).filter((path) => !now.has(path)));
}

/**
 * The row that takes the place of the removed ones (audit 2026-12-11, ta04 A3): the first row after the
 * last removed one that stays, else the last one before the first removed one; null when none stays.
 * Keyboard focus moves there after "Delete", so it does not fall back to the page.
 */
export function successorAfterRemoval(order: readonly string[], removed: readonly string[]): string | null {
  const gone = new Set(removed);
  const indices = order.flatMap((id, i) => (gone.has(id) ? [i] : []));
  if (indices.length === 0) return null;
  const after = order.slice(Math.max(...indices) + 1).find((id) => !gone.has(id));
  if (after !== undefined) return after;
  const before = order.slice(0, Math.min(...indices)).filter((id) => !gone.has(id));
  return before[before.length - 1] ?? null;
}
