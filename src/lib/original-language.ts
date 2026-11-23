import type { LibraryFile_Serialize } from "@/bindings";
import { describeMatch, tmdbOfFile, tmdbUncertain } from "@/lib/tmdb-match";

/**
 * The setting several files share: their common value (`null`: all automatic), or `undefined`
 * when they differ.
 */
export function sharedSetting(files: LibraryFile_Serialize[]): string | null | undefined {
  const values = new Set(files.map((file) => file.originalLanguage));
  if (values.size !== 1) return undefined;
  return [...values][0] ?? null;
}

/** The original language a file has now and where it comes from, for the chip in the details (D40). */
export type LanguageSource = {
  /** The code, e.g. "en"; null when none is known. */
  code: string | null;
  /** Where it comes from, e.g. "TMDB: Inception (2010)" or "set by you". */
  source: string;
  /** From an uncertain TMDB match that was not chosen by hand. */
  uncertain: boolean;
};

export function languageSource(file: LibraryFile_Serialize): LanguageSource {
  const uncertain = tmdbUncertain(file);
  // Analysed: the proposal says what it uses and why, as the backend decided it.
  if (file.status.status === "ready") {
    const { proposal } = file.status;
    return { code: proposal.originalLanguage, source: proposal.originalLanguageReason, uncertain };
  }
  if (file.originalLanguage !== null) return { code: file.originalLanguage, source: "set by you", uncertain: false };
  if (file.seriesLanguage !== null) {
    return { code: file.seriesLanguage, source: "set by you for the series", uncertain: false };
  }
  const found = tmdbOfFile(file).answer?.found ?? null;
  if (found !== null) return { code: found.originalLanguage, source: `TMDB: ${describeMatch(found)}`, uncertain };
  return { code: null, source: "not known yet", uncertain: false };
}
