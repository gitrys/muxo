/**
 * The browser's own right-click menu (Back, Refresh, Save as, Print, Inspect …) makes no sense in
 * a desktop program (D94). It stays only where it helps: in text fields (cut, copy, paste) and on
 * text that is meant to be selected (`select-text`, e.g. error messages: copy). Muxo's own menus
 * (file list, folder sidebar, subtitle rows, track rows) open by themselves and are not affected.
 */
export const BROWSER_MENU_PLACES = [
  "textarea",
  "input:not([type=checkbox],[type=radio],[type=range],[type=button],[type=submit],[type=reset],[type=file],[type=color])",
  "[contenteditable='']",
  "[contenteditable='true']",
  ".select-text",
].join(", ");

/** Whether a right-click on `target` keeps the browser's menu; anything else gets none. */
export function keepsBrowserMenu(target: { closest(selectors: string): unknown } | null): boolean {
  return target !== null && target.closest(BROWSER_MENU_PLACES) !== null;
}
