import type { LibraryFile_Serialize, Track_Serialize } from "@/bindings";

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
