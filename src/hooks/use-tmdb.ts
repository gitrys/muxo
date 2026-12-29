import { commands, type TmdbType } from "@/bindings";
import { unwrap } from "@/lib/backend";
import { useServiceKey, type KeyCommands } from "./use-service-key";

const TMDB: KeyCommands = {
  name: "TMDB",
  status: () => commands.tmdbStatus(),
  set: (key) => commands.setTmdbKey(key),
  remove: () => commands.removeTmdbKey(),
};

/** The TMDB key from the window's side (D29), see `useServiceKey`, and correcting matches. */
export function useTmdb() {
  return { ...useServiceKey(TMDB), ...matchActions };
}

/**
 * Correcting a file's TMDB match (6b): the search field's start, the search, and the choice
 * (the backend reads the chosen title from TMDB itself). Each throws the message to show.
 */
const matchActions = {
  queryOf: (path: string) => unwrap(() => commands.tmdbQueryOf(path), "The search could not be prepared"),
  search: (title: string, year: number | null) =>
    unwrap(() => commands.tmdbSearch(title, year), "The TMDB search failed"),
  choose: (path: string, kind: TmdbType, id: number) =>
    unwrap(() => commands.setTmdbMatch(path, kind, id), "The match could not be taken"),
  notFound: (path: string) => unwrap(() => commands.setTmdbNotFound(path), "The file could not be marked"),
  lookUpAgain: (path: string) => unwrap(() => commands.retryTmdbLookup(path), "The lookup could not start"),
  /** Takes the uncertain matches of these files as right (D185). */
  confirm: (paths: string[]) => unwrap(() => commands.confirmTmdbMatches(paths), "The match could not be confirmed"),
};
