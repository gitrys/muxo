import type { SettingsPage } from "@/components/settings/settings-view";

/**
 * Jumps inside the app (D80): a link takes the user to another part (a settings page, the tools)
 * and remembers where they came from, so the mouse's back button or "Back to …" leads there again,
 * and the forward button back to where the link went. Only jumps by a link count; a tab chosen by
 * hand starts anew (`EMPTY_HISTORY`).
 */

/** A dialog that was open where a link was followed, opened again on the way back. */
export type OpenDialog = { kind: "language"; paths: string[] } | { kind: "sync"; path: string; trackId: number };

/**
 * A place in the app. `anchor` is the section a link opens (framed for a moment); `trackId` the row
 * shown and framed again in the track table.
 */
export type Place =
  | { tab: "main"; view: "files"; path: string | null; trackId: number | null; dialog: OpenDialog | null }
  | { tab: "main"; view: "tools"; anchor: string | null }
  | { tab: "settings"; page: SettingsPage; anchor: string | null };

export type NavHistory = { back: Place[]; forward: Place[] };

export const EMPTY_HISTORY: NavHistory = { back: [], forward: [] };

/** At most this many places to go back to; the oldest goes first. */
export const HISTORY_LIMIT = 20;

/** The history after a link was followed from `from`: forward is gone, as in a browser. */
export function jumped(history: NavHistory, from: Place): NavHistory {
  return { back: [...history.back, from].slice(-HISTORY_LIMIT), forward: [] };
}

/** The last place of a list, the one a step leads to; `undefined` for none. */
export function lastPlace(places: readonly Place[]): Place | undefined {
  return places.length === 0 ? undefined : places[places.length - 1];
}

/** One step back from `current`, or `null` if there is nowhere to go. */
export function wentBack(history: NavHistory, current: Place): { history: NavHistory; to: Place } | null {
  const to = lastPlace(history.back);
  if (to === undefined) return null;
  return { history: { back: history.back.slice(0, -1), forward: [...history.forward, current] }, to };
}

/** One step forward from `current`, after going back; `null` if there is nowhere to go. */
export function wentForward(history: NavHistory, current: Place): { history: NavHistory; to: Place } | null {
  const to = lastPlace(history.forward);
  if (to === undefined) return null;
  return { history: { back: [...history.back, current], forward: history.forward.slice(0, -1) }, to };
}

/** How "Back to …" names a place; `fileName` names a listed file (`null`: no longer listed). */
export function placeName(place: Place, fileName: (path: string) => string | null): string {
  if (place.tab === "settings") return "Settings";
  if (place.view === "tools") return "Tools";
  return (place.path !== null ? fileName(place.path) : null) ?? "Main";
}

/** The anchor of a settings page's head, framed when a link opens the page as a whole. */
export const PAGE_HEAD = "settings-page-head";

/** Anchors of settings sections links open (`SettingsSection` `id`). */
export const TMDB_KEY = "tmdb-key";
export const SERVER_LIST = "server-list";
export const HI_RULES = "hi-rules";
export const SYNC_SETTINGS = "sync-settings";

/** The anchor of a card in the Tools view (a package such as `mkvtoolnix`, or `mpv`, `7zip`). */
export function toolCard(tool: string): string {
  return `tool-card-${tool}`;
}
