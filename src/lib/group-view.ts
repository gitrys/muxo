/**
 * A series or season shown on the right instead of one file (D126): which files it holds, what
 * its head counts, which of its files the remux button takes, and which episodes start open.
 */
import type { LibraryFile_Serialize } from "@/bindings";
import { type SeasonGroup, type SeriesGroup, groupFiles, seasonLabel } from "@/lib/file-groups";
import type { Work } from "@/lib/work";

type File = LibraryFile_Serialize;

export type ShownGroup =
  | { kind: "season"; id: string; series: SeriesGroup; season: SeasonGroup }
  | { kind: "series"; id: string; series: SeriesGroup };

/**
 * The series or season `id` among all listed files, so search, the quick filter and hidden done
 * files leave out none of its episodes; `null` once none of its files is listed.
 */
export function findGroup(files: File[], id: string): ShownGroup | null {
  for (const series of groupFiles(files).series) {
    if (series.id === id) return { kind: "series", id, series };
    const season = series.seasons.find((s) => s.id === id);
    if (season !== undefined) return { kind: "season", id, series, season };
  }
  return null;
}

/** The seasons the group shows: one for a season, all of them for a series. */
export function groupSeasons(group: ShownGroup): SeasonGroup[] {
  return group.kind === "season" ? [group.season] : group.series.seasons;
}

/** Its files in screen order. */
export function groupFilesOf(group: ShownGroup): File[] {
  return groupSeasons(group).flatMap((season) => season.files);
}

/** "Show · Season 09", or the show's name for a whole series. */
export function groupTitle(group: ShownGroup): string {
  return group.kind === "season" ? `${group.series.name} · ${seasonLabel(group.season.season)}` : group.series.name;
}

export type GroupCounts = { episodes: number; review: number; done: number };

/** What the head says: episodes, how many need review (D41) and how many are done. */
export function groupCounts(files: File[], work: Work): GroupCounts {
  return {
    episodes: files.length,
    review: files.filter((f) => f.facts.needsReview && work.of(f.path)?.state !== "done").length,
    done: files.filter((f) => work.of(f.path)?.state === "done").length,
  };
}

/** The group's files the backend calls ready to remux, in the backend's order. */
export function readyIn(group: ShownGroup, ready: readonly string[]): string[] {
  const paths = new Set(groupFilesOf(group).map((f) => f.path));
  return ready.filter((path) => paths.has(path));
}

/**
 * The episodes open at first: those that need review and are not done, and `shown`, the episode
 * whose track "Show in Main" shows (UI audit P8).
 */
export function initiallyOpen(files: File[], work: Work, shown: string | null = null): Set<string> {
  return new Set(
    files
      .filter((f) => f.path === shown || (f.facts.needsReview && work.of(f.path)?.state !== "done"))
      .map((f) => f.path),
  );
}

/**
 * The seasons of a series open at first: those with an episode open at first ([`initiallyOpen`]),
 * so the rest of a long series stays short.
 */
export function initiallyOpenSeasons(group: ShownGroup, work: Work, shown: string | null = null): Set<string> {
  return new Set(
    groupSeasons(group)
      .filter((season) => initiallyOpen(season.files, work, shown).size > 0)
      .map((season) => season.id),
  );
}
