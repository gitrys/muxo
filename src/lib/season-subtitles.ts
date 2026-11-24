/**
 * Adding several subtitles to the episodes of a season at once (D60, issue #6), as the old app's
 * dialog did (`allocate-subtitles-modal.tsx`): each subtitle goes to the episode its name names
 * (the backend matches season and episode), the user can change that, then each episode takes its
 * subtitles the usual way (D34).
 */
import type { AddSubtitlesResult, LibraryFile_Serialize } from "@/bindings";
import { episodeCode, groupFiles, seasonLabel } from "./file-groups";

/** An episode as the dialog offers it; a locked one (waits for or is in a remux) takes none. */
export type SeasonEpisode = { path: string; label: string; locked: boolean };

export type Season = { id: string; title: string; episodes: SeasonEpisode[] };

/** The season with this section id (`season:<show>:<number>`) among `files`, or null. */
export function findSeason(
  files: LibraryFile_Serialize[],
  id: string,
  locked: (file: LibraryFile_Serialize) => boolean,
): Season | null {
  for (const show of groupFiles(files).series) {
    const season = show.seasons.find((s) => s.id === id);
    if (!season) continue;
    return {
      id,
      title: `${show.name} · ${seasonLabel(season.season)}`,
      episodes: season.files.map((file) => {
        const code = file.series === null ? null : episodeCode(file.series);
        return { path: file.path, label: code === null ? file.name : `${code} · ${file.name}`, locked: locked(file) };
      }),
    };
  }
  return null;
}

/** Whether a section id names a season (not a show or the movies). */
export function isSeasonId(id: string): boolean {
  return id.startsWith("season:");
}

/** The proposed episode of each subtitle (index into the episodes), none for a locked episode. */
export function initialAssignment(matches: (number | null)[], episodes: SeasonEpisode[]): (number | null)[] {
  return matches.map((index) => (index !== null && episodes[index] !== undefined && !episodes[index].locked ? index : null));
}

/** The subtitles per episode, in the order of the episodes; episodes without any left out. */
export function byEpisode(
  subtitles: string[],
  assignment: (number | null)[],
  episodes: SeasonEpisode[],
): { path: string; files: string[] }[] {
  return episodes
    .map((episode, index) => ({
      path: episode.path,
      files: subtitles.filter((_, i) => assignment[i] === index),
    }))
    .filter((group) => group.files.length > 0);
}

/** A file name split so the episode code ("S02E03", "2x03") can be marked, as in the old app. */
export function episodeCodeParts(name: string): { text: string; code: boolean }[] {
  const parts: { text: string; code: boolean }[] = [];
  const pattern = /s\d{1,2}e\d{1,3}(?:-?e\d{1,3})*|\b\d{1,2}x\d{2,3}\b/gi;
  let last = 0;
  for (const match of name.matchAll(pattern)) {
    const at = match.index;
    if (at > last) parts.push({ text: name.slice(last, at), code: false });
    parts.push({ text: match[0], code: true });
    last = at + match[0].length;
  }
  if (last < name.length) parts.push({ text: name.slice(last), code: false });
  return parts;
}

/** The results of all episodes as one, for one message. */
export function mergeAdded(results: AddSubtitlesResult[]): AddSubtitlesResult {
  return {
    added: results.reduce((sum, r) => sum + r.added, 0),
    failed: results.flatMap((r) => r.failed),
  };
}
