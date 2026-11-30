import { describe, expect, it } from "vitest";
import { BROWSER_MENU_PLACES, keepsBrowserMenu } from "./browser-menu";

/** An element as `closest` sees it: the selectors it or one of its parents matches. */
function element(matches: (selectors: string) => boolean) {
  return { closest: (selectors: string) => (matches(selectors) ? {} : null) };
}

describe("keepsBrowserMenu", () => {
  it("keeps it in text fields and on selectable text", () => {
    expect(BROWSER_MENU_PLACES).toContain("textarea");
    expect(BROWSER_MENU_PLACES).toContain(".select-text");
    expect(BROWSER_MENU_PLACES).toMatch(/input:not\(\[type=checkbox\]/);
    expect(keepsBrowserMenu(element((s) => s === BROWSER_MENU_PLACES))).toBe(true);
  });

  it("drops it everywhere else, and without a target", () => {
    expect(keepsBrowserMenu(element(() => false))).toBe(false);
    expect(keepsBrowserMenu(null)).toBe(false);
  });
});
