import type { LibraryFile_Serialize, Track_Serialize } from "@/bindings";
import { describeMatch, tmdbOfFile, tmdbUncertain } from "@/lib/tmdb-match";

/** Always offered as quick choices, after the languages of the file. */
export const COMMON_LANGUAGES = ["en", "de"];

/** The language of an audio track as typed into the picker: the IETF tag, else the legacy code. */
function audioLanguage(track: Track_Serialize): string | null {
  const code = track.languageIetf ?? track.language;
  if (!code || code.toLowerCase() === "und") return null;
  return code;
}

function unique(codes: string[]): string[] {
  const seen = new Set<string>();
  return codes.filter((code) => {
    const key = code.toLowerCase();
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/** Audio languages of an analysed file, in track order; none for other states. */
export function audioLanguagesOf(file: LibraryFile_Serialize): string[] {
  if (file.status.status !== "ready") return [];
  return unique(
    file.status.tracks
      .filter((track) => track.kind === "audio")
      .map(audioLanguage)
      .filter((code): code is string => code !== null),
  );
}

/** Quick choices for one file: its audio languages, then the common ones. */
export function choicesForFile(file: LibraryFile_Serialize): string[] {
  return unique([...audioLanguagesOf(file), ...COMMON_LANGUAGES]);
}

/**
 * Quick choices for several files: the audio languages all analysed ones share, then the common
 * ones. Files that are not analysed yet do not narrow the list.
 */
export function choicesForFiles(files: LibraryFile_Serialize[]): string[] {
  const analysed = files.filter((file) => file.status.status === "ready").map(audioLanguagesOf);
  const [first, ...rest] = analysed;
  const shared = (first ?? []).filter((code) =>
    rest.every((codes) => codes.some((other) => other.toLowerCase() === code.toLowerCase())),
  );
  return unique([...shared, ...COMMON_LANGUAGES]);
}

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
