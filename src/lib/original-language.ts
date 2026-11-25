import type { LibraryFile_Serialize } from "@/bindings";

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

/** As the backend tells it (D84); before the analysis without anything given: not known yet. */
export function languageSource(file: LibraryFile_Serialize): LanguageSource {
  const original = file.facts.original;
  if (original === null) return { code: null, source: "not known yet", uncertain: false };
  return { code: original.code, source: original.reason, uncertain: original.uncertain };
}
