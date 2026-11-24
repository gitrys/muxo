/**
 * What the folder sidebar shows (D37), without the window: filtering and sorting the entries,
 * names and labels, the path above, typing to jump. The backend lists and checks the folders.
 */
import type { EntryKind, FolderEntry, FolderSidebar_Serialize, SortMode, TrashResult } from "@/bindings";

/** The kinds the filter can hide; folders always show, to move around (as in the backend). */
export const FILTERABLE_KINDS: EntryKind[] = ["video", "subtitle", "archive", "other"];

export const DEFAULT_WIDTH = 280;
export const MIN_WIDTH = 220;
export const MAX_WIDTH = 560;

export function clampWidth(width: number): number {
  return Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, Math.round(width)));
}

/**
 * Remembers whether the sidebar was open and how wide, in this browser profile, only for the
 * first paint, like the theme (D32): the saved setting arrives from the backend a moment later
 * and replaces it. Without it the sidebar would jump open after the start (D37).
 */
const LOOK_KEY = "muxo-folder-sidebar";

export type CachedLook = { open: boolean; width: number };

export function cachedLook(): CachedLook {
  try {
    const raw = window.localStorage.getItem(LOOK_KEY);
    const value: unknown = raw === null ? null : JSON.parse(raw);
    if (
      typeof value === "object" &&
      value !== null &&
      "open" in value &&
      "width" in value &&
      typeof value.open === "boolean" &&
      typeof value.width === "number" &&
      Number.isFinite(value.width)
    ) {
      return { open: value.open, width: clampWidth(value.width) };
    }
  } catch {
    // No storage, or a value that cannot be read: the defaults, until the backend answers.
  }
  return { open: false, width: DEFAULT_WIDTH };
}

export function cacheLook(look: CachedLook): void {
  try {
    window.localStorage.setItem(LOOK_KEY, JSON.stringify({ open: look.open, width: look.width }));
  } catch {
    // Without storage the first paint shows the defaults; the setting applies right after.
  }
}

/** The look before the backend answers: the defaults, with open and width from the last start. */
export function initialSidebar(): FolderSidebar_Serialize {
  return {
    visibleKinds: FILTERABLE_KINDS,
    sort: "name",
    activeFavorite: null,
    ...cachedLook(),
  };
}

/** The entries to show: of the visible kinds, matching the name filter, in the chosen order. */
export function visibleEntries(
  entries: FolderEntry[],
  kinds: EntryKind[],
  filter: string,
  sort: SortMode,
): FolderEntry[] {
  const needle = filter.trim().toLowerCase();
  const shown = entries.filter(
    (entry) =>
      (entry.kind === "directory" || kinds.includes(entry.kind)) &&
      (needle === "" || entry.name.toLowerCase().includes(needle)),
  );
  if (sort === "name") return shown; // The backend lists folders first, then by name.
  // Newest first; folders stay on top, and the backend's order breaks ties (a stable sort).
  return [...shown].sort(
    (a, b) =>
      Number(b.kind === "directory") - Number(a.kind === "directory") ||
      (b.modifiedMs ?? 0) - (a.modifiedMs ?? 0),
  );
}

/** "movie.de.srt" → "SRT"; without an ending → "FILE". At most four letters. */
export function extensionLabel(name: string): string {
  const dot = name.lastIndexOf(".");
  if (dot <= 0 || dot === name.length - 1) return "FILE";
  return name.slice(dot + 1).toUpperCase().slice(0, 4);
}

/** Characters kept at the end of a long name, so "….de.forced.srt" stays readable. */
export const NAME_TAIL = 16;

/** A long name split so the head can shrink with an ellipsis while the tail stays whole. */
export function splitForMiddleTruncation(name: string, tail = NAME_TAIL): { head: string; tail: string } {
  if (name.length <= tail) return { head: "", tail: name };
  return { head: name.slice(0, name.length - tail), tail: name.slice(name.length - tail) };
}

/** "1.4 GB", "820 KB", "12 B"; nothing for an unknown size. */
export function formatSize(bytes: number | null): string {
  if (bytes === null || bytes <= 0) return "";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = unit === 0 || value >= 100 ? 0 : 1;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

/** The parts of a path inside a favorite (either separator). */
export function pathParts(relPath: string): string[] {
  return relPath.split(/[\\/]+/).filter(Boolean);
}

/** The folder above; "" is the favorite itself. */
export function parentPath(relPath: string): string {
  return pathParts(relPath).slice(0, -1).join("/");
}

/** The folders above `relPath`, from the favorite itself ("") down to the parent. */
export function ancestorPaths(relPath: string): string[] {
  const parts = pathParts(relPath);
  return parts.map((_, depth) => parts.slice(0, depth).join("/"));
}

/** A folder inside `relPath`. The backend writes it back in its own form. */
export function childPath(relPath: string, name: string): string {
  return [...pathParts(relPath), name].join("/");
}

/** The path above as clickable parts: the favorite first ("" opens it), then each folder. */
export function breadcrumb(label: string, relPath: string): Array<{ label: string; relPath: string }> {
  const parts = pathParts(relPath);
  return [
    { label, relPath: "" },
    ...parts.map((part, index) => ({ label: part, relPath: parts.slice(0, index + 1).join("/") })),
  ];
}

/** "Movies 4K" → "M4", "Incoming" → "IN": short, and still tells the favorites apart. */
export function favoriteInitials(label: string): string {
  const words = label.trim().split(/\s+/).filter(Boolean);
  if (words.length >= 2) return (words[0][0] + words[1][0]).toUpperCase();
  return (words[0] ?? "?").slice(0, 2).toUpperCase();
}

/** How long typed letters add up before a new search starts. */
export const TYPE_AHEAD_MS = 1000;

/**
 * Where typing jumps (idea 5 of D37), like in Explorer: the first name starting with `typed`,
 * searched from the current row on. The same letter again goes on to the next such name.
 * -1 when none fits.
 */
export function typeAheadIndex(names: string[], typed: string, current: number): number {
  const query = typed.toLowerCase();
  if (query === "" || names.length === 0) return -1;
  const repeated = [...query].every((c) => c === query[0]);
  // One letter, or the same one again: go on past the current row.
  const needle = repeated ? query[0] : query;
  const start = repeated ? current + 1 : Math.max(current, 0);
  for (let step = 0; step < names.length; step += 1) {
    const index = (start + step + names.length) % names.length;
    if (names[index].toLowerCase().startsWith(needle)) return index;
  }
  return -1;
}

/**
 * Numbers the requests for folders, so only the answer to the newest one is shown (D37): a slow
 * drive answering late must not replace the folder clicked since.
 */
export function createRequestGate() {
  let latest = 0;
  return {
    next: () => {
      latest += 1;
      return latest;
    },
    isCurrent: (request: number) => request === latest,
  };
}

/** The sidebar's answer to moving entries to the Recycle Bin (D58), as the old app said it. */
export function trashMessage(result: TrashResult): { text: string; tone: "info" | "warning" } {
  const moved = result.trashed.length;
  const parts: string[] = [];
  if (moved > 0) {
    parts.push(
      `${moved === 1 ? "Moved to the Recycle Bin" : `${moved} items moved to the Recycle Bin`}. Restore from there if needed.`,
    );
  }
  if (result.failed.length > 0) {
    const reasons = result.failed.map((f) => `${f.relPath || "the favorite folder"} (${f.reason})`).join("; ");
    parts.push(
      `${result.failed.length === 1 ? "Not moved" : `${result.failed.length} items not moved`}: ${reasons}.`,
    );
  }
  return { text: parts.join(" "), tone: result.failed.length > 0 ? "warning" : "info" };
}

/** Opens like a folder: a folder, a ZIP archive (D59), RAR and 7z when 7-Zip is there (D61). */
export function opensLikeFolder(entry: Pick<FolderEntry, "kind" | "name">, sevenZip = false): boolean {
  if (entry.kind === "directory") return true;
  if (entry.kind !== "archive") return false;
  return /\.zip$/i.test(entry.name) || (sevenZip && /\.(rar|7z)$/i.test(entry.name));
}

/** Why an archive does not open, for its tooltip; null for one that does. */
export function archiveHint(entry: Pick<FolderEntry, "kind" | "name">, sevenZip = false): string | null {
  if (entry.kind !== "archive" || opensLikeFolder(entry, sevenZip)) return null;
  return /\.(rar|7z)$/i.test(entry.name)
    ? "RAR and 7z open with 7-Zip, which was not found (Settings › Tools)"
    : "This archive type can't be opened";
}
