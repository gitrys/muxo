import type { AppTab } from "@/components/app-tabs";
import type { SettingsPage } from "@/components/settings/settings-view";
import type { TrackReveal } from "@/lib/linked";

/**
 * Jumps inside the app (D80): a link takes the user to another part (a settings page, the tools)
 * and remembers where they came from, so the mouse's back button or "Back to …" leads there again,
 * and the forward button back to where the link went. Only jumps by a link count; a tab chosen by
 * hand starts anew (`EMPTY_HISTORY`).
 */

/** A dialog that was open where a link was followed, opened again on the way back. */
export type OpenDialog = { kind: "language"; paths: string[] } | { kind: "sync"; path: string; trackId: number };

/**
 * A place in the app. `anchor` is the section a link opens (framed for a moment); `track` the row
 * shown and framed in the track table, open or not. The Subtitles, Online subtitles and Audio sync
 * tabs keep their own state, so the tab alone is the place (D80 addendum).
 */
export type Place =
  | {
      tab: "main";
      view: "files";
      path: string | null;
      track: TrackReveal | null;
      dialog: OpenDialog | null;
      /** The series or season shown instead of one file (D126); wins over `path` while it is listed. */
      group: string | null;
    }
  | { tab: "main"; view: "tools"; anchor: string | null }
  | { tab: "subtitles" }
  | { tab: "online" }
  | { tab: "audio" }
  | { tab: "settings"; page: SettingsPage; anchor: string | null };

export type NavHistory = { back: Place[]; forward: Place[] };

export const EMPTY_HISTORY: NavHistory = { back: [], forward: [] };

/**
 * Where the user is now, as a place to come back to. The tab decides first: Main keeps its view
 * (files or tools) while another tab is shown, and that view is not where the user is then.
 */
export function placeHere(
  tab: AppTab,
  view: "files" | "tools",
  settingsPage: SettingsPage,
  selectedPath: string | null,
  selectedGroup: string | null = null,
): Place {
  if (tab === "settings") return { tab: "settings", page: settingsPage, anchor: null };
  if (tab === "subtitles" || tab === "online" || tab === "audio") return { tab };
  if (view === "tools") return { tab: "main", view: "tools", anchor: null };
  return { tab: "main", view: "files", path: selectedPath, track: null, dialog: null, group: selectedGroup };
}

/**
 * Where "Show in Main" shows a track (UI audit P8): in the series or season Main shows, when the
 * file is one of it, with its episode open; else the file alone, as before.
 */
export function placeForTrack(
  path: string,
  track: TrackReveal,
  shown: { id: string; paths: readonly string[] } | null,
): Extract<Place, { view: "files" }> {
  const group = shown !== null && shown.paths.includes(path) ? shown.id : null;
  return { tab: "main", view: "files", path, track, dialog: null, group };
}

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

/**
 * How "Back to …" names a place; `fileName` names a listed file, `groupName` a listed series or
 * season (`null`: no longer listed).
 */
export function placeName(
  place: Place,
  fileName: (path: string) => string | null,
  groupName: (id: string) => string | null = () => null,
): string {
  if (place.tab === "settings") return "Settings";
  if (place.tab === "subtitles") return "Subtitles";
  if (place.tab === "online") return "Online subtitles";
  if (place.tab === "audio") return "Audio sync";
  if (place.view === "tools") return "Tools";
  const group = place.group !== null ? groupName(place.group) : null;
  return group ?? (place.path !== null ? fileName(place.path) : null) ?? "Main";
}

/** The anchor of a settings page's head, framed when a link opens the page as a whole. */
export const PAGE_HEAD = "settings-page-head";

/** Anchors of settings sections links open (`SettingsSection` `id`). */
export const TMDB_KEY = "tmdb-key";
export const SERVER_LIST = "server-list";
export const HI_RULES = "hi-rules";
export const SYNC_SETTINGS = "sync-settings";
export const SUBDL_KEY = "subdl-key";
export const OPENSUBTITLES_KEY = "opensubtitles-key";
export const OPENSUBTITLES_ACCOUNT = "opensubtitles-account";
export const SUBSOURCE_KEY = "subsource-key";
export const JIMAKU_KEY = "jimaku-key";

/** The anchor of a card in the Tools view (a package such as `mkvtoolnix`, or `mpv`, `7zip`). */
export function toolCard(tool: string): string {
  return `tool-card-${tool}`;
}
