/**
 * Ctrl+A in the window (D38, plan 6): in a text field it selects the field's text as usual;
 * elsewhere it selects no page text. Lists that use Ctrl+A themselves (file list, folder sidebar)
 * handle it first; the window only stops what is left.
 */

/** The parts of an element that decide whether Ctrl+A belongs to it. */
export type SelectAllTarget = { tagName?: string; type?: string; isContentEditable?: boolean } | null;

const TEXT_INPUT_TYPES = new Set(["", "text", "search", "email", "url", "tel", "password", "number"]);

/** True when Ctrl+A on `target` should select text: a text field, a text area, editable content. */
export function selectsText(target: SelectAllTarget): boolean {
  if (target === null) return false;
  if (target.isContentEditable) return true;
  const tag = target.tagName?.toUpperCase();
  if (tag === "TEXTAREA") return true;
  return tag === "INPUT" && TEXT_INPUT_TYPES.has((target.type ?? "").toLowerCase());
}
