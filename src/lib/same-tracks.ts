import type { EditsApplied, LayoutCheck_Serialize, LibraryFile_Serialize } from "@/bindings";
import { groupFiles, seasonLabel } from "@/lib/file-groups";
import { joinAll, type ListJoin } from "@/lib/short-list";

type File = LibraryFile_Serialize;

/** A file the changes can go to (D62). */
export type ApplyRow = {
  path: string;
  name: string;
  /** Changes the user made there, which the applied ones replace. */
  ownChanges: number;
  /** Waits for or is in a remux: its tracks cannot be changed now. */
  locked: boolean;
};

/** The files with the same tracks in the order of the file list, by movies and by season. */
export type ApplyGroup = { id: string; title: string; rows: ApplyRow[] };

export type ApplyChoices = {
  groups: ApplyGroup[];
  /** The other files and why the changes do not fit them. */
  different: { path: string; name: string; reason: string }[];
};

/**
 * What the dialog offers: the files the backend found with the same tracks, grouped as in the file
 * list (movies, then each series by season), and the others with the backend's reason.
 */
export function applyChoices(
  files: File[],
  checks: LayoutCheck_Serialize[],
  isLocked: (file: File) => boolean,
): ApplyChoices {
  const byPath = new Map(files.map((f) => [f.path, f]));
  const fitting: File[] = [];
  const different: ApplyChoices["different"] = [];
  for (const check of checks) {
    const file = byPath.get(check.path);
    if (file === undefined) continue;
    if (check.difference === null) fitting.push(file);
    else different.push({ path: file.path, name: file.name, reason: check.difference });
  }
  const row = (file: File): ApplyRow => ({
    path: file.path,
    name: file.name,
    ownChanges: file.status.status === "ready" ? file.status.proposal.editCount : 0,
    locked: isLocked(file),
  });
  const grouped = groupFiles(fitting);
  const groups: ApplyGroup[] = [];
  if (grouped.movies.length > 0) groups.push({ id: "movies", title: "Movies", rows: grouped.movies.map(row) });
  for (const series of grouped.series) {
    for (const season of series.seasons) {
      groups.push({ id: season.id, title: `${series.name} · ${seasonLabel(season.season)}`, rows: season.files.map(row) });
    }
  }
  return { groups, different };
}

/** Every file the changes can go to now; the dialog starts with all of them chosen. */
export function selectable(choices: ApplyChoices): string[] {
  return choices.groups.flatMap((g) => g.rows.filter((r) => !r.locked).map((r) => r.path));
}

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** One message about what applying did, e.g. "Applied 3 changes to 5 files." */
export function describeApplied(result: EditsApplied, changes: number, join: ListJoin = joinAll): string {
  const parts: string[] = [];
  if (result.applied > 0) {
    parts.push(`Applied ${plural(changes, "change", "changes")} to ${plural(result.applied, "file", "files")}.`);
  }
  if (result.skipped.length > 0) {
    const list = join(result.skipped.map((s) => `${fileName(s.path)} (${s.reason})`));
    parts.push(`Left out: ${list}`);
  }
  return parts.length === 0 ? "No files changed." : parts.join(" ");
}
