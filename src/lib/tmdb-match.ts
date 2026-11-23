import type { LibraryFile_Serialize, TmdbFound_Serialize, TmdbMatch_Serialize, TmdbType } from "@/bindings";

/** Where a file's TMDB answer is kept (D29): its series' for an episode, its own for a film. */
export type FileTmdb = {
  answer: TmdbFound_Serialize | null;
  /** The series name when the answer is the series'. */
  series: string | null;
};

export function tmdbOfFile(file: LibraryFile_Serialize): FileTmdb {
  return file.series === null
    ? { answer: file.tmdb, series: null }
    : { answer: file.seriesTmdb, series: file.series.name };
}

/** TMDB's match for the file is uncertain and was not chosen by hand: worth a look (ta_01). */
export function tmdbUncertain(file: LibraryFile_Serialize): boolean {
  const { answer } = tmdbOfFile(file);
  return answer !== null && !answer.byHand && answer.found !== null && answer.found.uncertain;
}

const TYPE_LABEL: Record<TmdbType, string> = { movie: "Movie", tv: "Series" };

/** "Inception (2010) · Movie". */
export function describeMatch(match: { title: string; year: number | null; type: TmdbType }): string {
  const year = match.year === null ? "" : ` (${match.year})`;
  return `${match.title}${year} · ${TYPE_LABEL[match.type]}`;
}

/** The language of a match for the list: "EN", or "no language". */
export function matchLanguage(match: Pick<TmdbMatch_Serialize, "originalLanguage">): string {
  return match.originalLanguage === null ? "no language" : match.originalLanguage.toUpperCase();
}

/**
 * How well a result's title matches, as the old app showed it: 80 % on is good, 60 % fair.
 * The similarity comes as null when it was no number (JSON has no NaN); that counts as 0.
 */
export type MatchTone = "good" | "fair" | "poor";

export function matchTone(similarity: number | null): MatchTone {
  const value = similarity ?? 0;
  if (value >= 0.8) return "good";
  if (value >= 0.6) return "fair";
  return "poor";
}

export function percentOf(similarity: number | null): number {
  return Math.round(Math.min(1, Math.max(0, similarity ?? 0)) * 100);
}

/** A year typed in the search: four digits, else none. */
export function yearOf(text: string): number | null {
  const digits = text.trim();
  return /^\d{4}$/.test(digits) ? Number(digits) : null;
}

/** TMDB's image server; the backend sends only checked paths like `/abc.jpg` (D40). */
const POSTER_BASE = "https://image.tmdb.org/t/p/";

/** The address of a poster in a size TMDB offers: w92 for a list, w342 for the preview. */
export function posterUrl(path: string | null | undefined, size: "w92" | "w342"): string | null {
  return path ? `${POSTER_BASE}${size}${path}` : null;
}
