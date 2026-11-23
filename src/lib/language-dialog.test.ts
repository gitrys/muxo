import { describe, expect, it } from "vitest";
import type { LanguageName, Profile_Serialize, RuleSet_Serialize, TmdbOption_Serialize } from "@/bindings";
import { languageLabel, profileLanguages, resultCounts, searchLanguages, shownResults } from "./language-dialog";

const profile = (name: string, originalLanguages: string[]) => ({ name, originalLanguages }) as Profile_Serialize;

describe("profileLanguages", () => {
  it("takes the profiles' original languages in order, each once", () => {
    const rules = {
      profiles: [profile("English", ["en"]), profile("German", ["de", "EN"]), profile("Other", []), profile("Japanese", ["ja"])],
    } as RuleSet_Serialize;
    expect(profileLanguages(rules)).toEqual(["en", "de", "ja"]);
    expect(profileLanguages(null)).toEqual([]);
  });
});

const option = (id: number, type: "movie" | "tv", title: string, year: number | null, similarity: number | null) =>
  ({ id, type, title, year, similarity, originalLanguage: "en", poster: null }) as TmdbOption_Serialize;

const results = [
  option(1, "movie", "The Retirement Plan", 2023, 0.79),
  option(2, "movie", "Retirement Plan", 2024, 1),
  option(3, "tv", "My Dangerous Mafia Retirement Plan", 2016, 0.44),
  option(4, "tv", "Another Plan", null, null),
];

describe("TMDB results", () => {
  it("counts per type and filters", () => {
    expect(resultCounts(results)).toEqual({ all: 4, movie: 2, tv: 2 });
    expect(shownResults(results, "tv", "match").map((r) => r.id)).toEqual([3, 4]);
  });

  it("sorts by match, year or title", () => {
    expect(shownResults(results, "all", "match").map((r) => r.id)).toEqual([2, 1, 3, 4]);
    expect(shownResults(results, "all", "year").map((r) => r.id)).toEqual([2, 1, 3, 4]);
    expect(shownResults(results, "all", "title").map((r) => r.id)).toEqual([4, 3, 2, 1]);
  });
});

const languages: LanguageName[] = [
  { code: "de", name: "German" },
  { code: "en", name: "English" },
  { code: "ja", name: "Japanese" },
  { code: "ka", name: "Georgian" },
  { code: "nb", name: "Norwegian Bokmål" },
];

describe("searchLanguages", () => {
  it("puts a full code first, then names starting with the text, then names containing it", () => {
    expect(searchLanguages(languages, "ge").map((l) => l.code)).toEqual(["de", "ka"]);
    expect(searchLanguages(languages, "JA").map((l) => l.code)).toEqual(["ja"]);
    expect(searchLanguages(languages, "man").map((l) => l.code)).toEqual(["de"]);
    expect(searchLanguages(languages, "", 2)).toHaveLength(2);
  });

  it("names a code from the list, else keeps it", () => {
    const names = new Map(languages.map((l) => [l.code, l.name]));
    expect(languageLabel(names, "EN")).toBe("English");
    expect(languageLabel(names, "de-CH")).toBe("German (CH)");
    expect(languageLabel(names, "pt-BR")).toBe("pt-BR");
    expect(languageLabel(names, null)).toBe("no language");
  });
});
