/**
 * The parts of the original-language dialog (D48) that need no window: the languages of the
 * profiles as quick choices, filtering and sorting of the TMDB results, and the search for any
 * other language.
 */
import type { LanguageName, RuleSet_Serialize, TmdbOption_Serialize, TmdbType } from "@/bindings";

/** The original languages of the profiles, in profile order, each once (ignoring case). */
export function profileLanguages(rules: RuleSet_Serialize | null): string[] {
  const seen = new Set<string>();
  const codes: string[] = [];
  for (const profile of rules?.profiles ?? []) {
    for (const code of profile.originalLanguages) {
      if (seen.has(code.toLowerCase())) continue;
      seen.add(code.toLowerCase());
      codes.push(code);
    }
  }
  return codes;
}

export type ResultFilter = "all" | TmdbType;
export type ResultSort = "match" | "year" | "title";

export function resultCounts(results: readonly TmdbOption_Serialize[]): Record<ResultFilter, number> {
  return {
    all: results.length,
    movie: results.filter((r) => r.type === "movie").length,
    tv: results.filter((r) => r.type === "tv").length,
  };
}

/**
 * The results shown: of the chosen type, best match first (a missing similarity counts as 0),
 * newest first, or by title; equal ones keep TMDB's order.
 */
export function shownResults(
  results: readonly TmdbOption_Serialize[],
  filter: ResultFilter,
  sort: ResultSort,
): TmdbOption_Serialize[] {
  const kept = results
    .map((result, index) => ({ result, index }))
    .filter(({ result }) => filter === "all" || result.type === filter);
  const by = {
    match: (a: TmdbOption_Serialize, b: TmdbOption_Serialize) => (b.similarity ?? 0) - (a.similarity ?? 0),
    year: (a: TmdbOption_Serialize, b: TmdbOption_Serialize) => (b.year ?? -Infinity) - (a.year ?? -Infinity),
    title: (a: TmdbOption_Serialize, b: TmdbOption_Serialize) => a.title.localeCompare(b.title),
  }[sort];
  return kept.sort((a, b) => by(a.result, b.result) || a.index - b.index).map(({ result }) => result);
}

/**
 * Languages for "Other language": a code typed in full first, then names starting with the text,
 * then names containing it. Empty text: all, by name.
 */
export function searchLanguages(all: readonly LanguageName[], text: string, limit = 50): LanguageName[] {
  const query = text.trim().toLowerCase();
  if (query === "") return all.slice(0, limit);
  const code = all.filter((l) => l.code === query);
  const starts = all.filter((l) => l.code !== query && l.name.toLowerCase().startsWith(query));
  const contains = all.filter(
    (l) => l.code !== query && !l.name.toLowerCase().startsWith(query) && l.name.toLowerCase().includes(query),
  );
  return [...code, ...starts, ...contains].slice(0, limit);
}

/**
 * The name of a language tag for the window: "English", "Portuguese (BR)" with region or script;
 * the tag itself for a language the list does not know.
 */
export function languageLabel(names: ReadonlyMap<string, string>, code: string | null): string {
  if (code === null) return "no language";
  const [primary, ...rest] = code.split("-");
  const name = names.get(primary.toLowerCase());
  if (name === undefined) return code;
  return rest.length === 0 ? name : `${name} (${rest.join("-")})`;
}
