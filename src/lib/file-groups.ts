import type { LibraryFile_Serialize, SeriesInfo_Serialize } from "@/bindings";

type File = LibraryFile_Serialize;

export type SeasonGroup = {
  /** Section id for collapsing, e.g. `season:test show:2`. */
  id: string;
  season: number;
  files: File[];
};

export type SeriesGroup = {
  /** Section id for collapsing, e.g. `series:test show`. */
  id: string;
  name: string;
  seasons: SeasonGroup[];
  count: number;
};

export type FileGroups = {
  movies: File[];
  series: SeriesGroup[];
};

export const MOVIES_SECTION = "movies";

// Natural order: "Episode 2" before "Episode 10"; case and accents do not decide alone.
const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/**
 * True if the file name contains every word of the search, in any order and ignoring case, so
 * "show s01" finds "Test Show - S01E01.mkv". An empty search matches all.
 */
export function matchesQuery(file: File, query: string): boolean {
  const name = file.name.toLocaleLowerCase();
  return query
    .toLocaleLowerCase()
    .split(/\s+/)
    .filter((word) => word !== "")
    .every((word) => name.includes(word));
}

/** "Season 02", or "Specials" for season 0. */
export function seasonLabel(season: number): string {
  return season === 0 ? "Specials" : `Season ${String(season).padStart(2, "0")}`;
}

/** "S02E02-E03", "S01E05", or null when only the season is known. */
export function episodeCode(series: SeriesInfo_Serialize): string | null {
  if (series.episode === null) return null;
  const pad = (n: number) => String(n).padStart(2, "0");
  const code = `S${pad(series.season)}E${pad(series.episode)}`;
  return series.lastEpisode === null ? code : `${code}-E${pad(series.lastEpisode)}`;
}

const EPISODE_TOKEN = /s\d{1,2}[ ._-]?e\d{1,4}(?:[ ._-]?-?[ ._-]?e\d{1,4})*/i;

/**
 * The name of a file in a season's group (G11, D206): the part after the episode code, since the
 * heading names the show and the row shows the code already. "Another.Show.S01E02.Pilot.mkv" →
 * "Pilot.mkv". The whole name when it has no code or nothing after it.
 */
export function episodeRowName(name: string): string {
  const match = EPISODE_TOKEN.exec(name);
  if (match === null) return name;
  const after = name.slice(match.index + match[0].length);
  // Only the extension after the code (".mkv"): nothing to show in place of the name.
  if (/^\.[a-z0-9]{1,5}$/i.test(after)) return name;
  const rest = after.replace(/^[\s._-]+/, "");
  return rest === "" ? name : rest;
}

function byName(a: File, b: File): number {
  return collator.compare(a.name, b.name);
}

function byEpisode(a: File, b: File): number {
  const ea = a.series?.episode ?? Number.POSITIVE_INFINITY;
  const eb = b.series?.episode ?? Number.POSITIVE_INFINITY;
  return ea !== eb ? ea - eb : byName(a, b);
}

/**
 * Movies (by name) and series (by name), each series in seasons (by number) and episodes (by
 * number; files without one last). The shown name of a series is the first spelling with capital
 * letters, so "another.show.s01e02" does not rename "Another Show".
 */
export function groupFiles(files: File[]): FileGroups {
  const movies = files.filter((f) => f.series === null).sort(byName);
  const shows = new Map<string, { name: string; seasons: Map<number, File[]> }>();

  for (const file of files) {
    const info = file.series;
    if (info === null) continue;
    let show = shows.get(info.key);
    if (!show) {
      show = { name: info.name, seasons: new Map() };
      shows.set(info.key, show);
    } else if (show.name === show.name.toLocaleLowerCase() && info.name !== info.name.toLocaleLowerCase()) {
      show.name = info.name;
    }
    const season = show.seasons.get(info.season) ?? [];
    season.push(file);
    show.seasons.set(info.season, season);
  }

  const series = [...shows.entries()]
    .map(([key, show]): SeriesGroup => {
      const seasons = [...show.seasons.entries()]
        .sort(([a], [b]) => a - b)
        .map(([season, seasonFiles]) => ({
          id: `season:${key}:${season}`,
          season,
          files: [...seasonFiles].sort(byEpisode),
        }));
      return {
        id: `series:${key}`,
        name: show.name,
        seasons,
        count: seasons.reduce((sum, s) => sum + s.files.length, 0),
      };
    })
    .sort((a, b) => collator.compare(a.name, b.name));

  return { movies, series };
}

/** Paths in screen order, leaving out files in collapsed sections. */
export function visibleOrder(groups: FileGroups, collapsed: ReadonlySet<string>): string[] {
  const order: string[] = [];
  if (!collapsed.has(MOVIES_SECTION)) order.push(...groups.movies.map((f) => f.path));
  for (const show of groups.series) {
    if (collapsed.has(show.id)) continue;
    for (const season of show.seasons) {
      if (!collapsed.has(season.id)) order.push(...season.files.map((f) => f.path));
    }
  }
  return order;
}

/** Opens the series and all its seasons ("Expand all" in the list menu); other sections stay. */
export function expandSeries(collapsed: ReadonlySet<string>, show: SeriesGroup): ReadonlySet<string> {
  const next = new Set(collapsed);
  next.delete(show.id);
  for (const season of show.seasons) next.delete(season.id);
  return next;
}

/** Closes all seasons of the series and leaves it open, so its seasons show ("Collapse all"). */
export function collapseSeasons(collapsed: ReadonlySet<string>, show: SeriesGroup): ReadonlySet<string> {
  const next = new Set(collapsed);
  next.delete(show.id);
  for (const season of show.seasons) next.add(season.id);
  return next;
}

/**
 * The collapsed ids worth keeping (D160): the movies and the series and seasons that exist. Pass
 * the groups of all files, not only the shown ones, so sections hidden by the search, a filter or
 * "Hide done" keep their state. `extra`: sections of the list besides those (the subtitles
 * without a video in the Subtitles tab, UI audit P9).
 */
export function keptCollapsed(collapsed: ReadonlySet<string>, all: FileGroups, extra: readonly string[] = []): string[] {
  const existing = new Set<string>([MOVIES_SECTION, ...extra]);
  for (const show of all.series) {
    existing.add(show.id);
    for (const season of show.seasons) existing.add(season.id);
  }
  return [...collapsed].filter((id) => existing.has(id));
}

/**
 * `collapsed` with the sections that hold `path` opened, so a file chosen from elsewhere (the
 * Online subtitles tab opened for a file, D71) is in sight; the same set when they are open.
 */
export function revealed(collapsed: ReadonlySet<string>, groups: FileGroups, path: string): ReadonlySet<string> {
  const holding = groups.movies.some((f) => f.path === path)
    ? [MOVIES_SECTION]
    : groups.series.flatMap((show) =>
        show.seasons
          .filter((season) => season.files.some((f) => f.path === path))
          .flatMap((season) => [show.id, season.id]),
      );
  if (!holding.some((id) => collapsed.has(id))) return collapsed;
  const next = new Set(collapsed);
  for (const id of holding) next.delete(id);
  return next;
}

/** The series a section id belongs to: the series itself or the series of a season. */
export function seriesOf(groups: FileGroups, id: string): SeriesGroup | undefined {
  return groups.series.find((show) => show.id === id || show.seasons.some((season) => season.id === id));
}
