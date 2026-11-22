import { useCallback, useEffect, useState } from "react";
import { commands, type KeyStatus_Serialize, type TmdbType } from "@/bindings";

/**
 * The TMDB key from the window's side (D29): where it is (keyring, session, none), saving a new
 * one (the backend checks it with TMDB first) and removing it. The key itself never comes back
 * from the backend.
 */
export function useTmdb() {
  const [status, setStatus] = useState<KeyStatus_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    commands
      .tmdbStatus()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setStatus(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The TMDB key status could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  /** Resolves to true when the key was taken. */
  const saveKey = useCallback(async (key: string): Promise<boolean> => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setTmdbKey(key);
      if (result.status === "ok") {
        setStatus(result.data);
        return true;
      }
      setError(result.error.message);
      return false;
    } catch (e: unknown) {
      setError(`The TMDB key could not be saved: ${String(e)}`);
      return false;
    } finally {
      setBusy(false);
    }
  }, []);

  const removeKey = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.removeTmdbKey();
      if (result.status === "ok") setStatus(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The TMDB key could not be removed: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  return { status, error, busy, saveKey, removeKey, ...matchActions };
}

type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: { message: string } };

/** Resolves to the data, or throws the backend's message (for the search panel to show). */
async function run<T>(call: () => Promise<Outcome<T>>, failed: string): Promise<T> {
  // A call that could not reach the backend at all becomes an error like the backend's own.
  const result = await call().catch(
    (e: unknown): Outcome<T> => ({ status: "error", error: { message: `${failed}: ${String(e)}` } }),
  );
  if (result.status === "error") throw new Error(result.error.message);
  return result.data;
}

/**
 * Correcting a file's TMDB match (6b): the search field's start, the search, and the choice
 * (the backend reads the chosen title from TMDB itself). Each throws the message to show.
 */
const matchActions = {
  queryOf: (path: string) => run(() => commands.tmdbQueryOf(path), "The search could not be prepared"),
  search: (title: string, year: number | null) =>
    run(() => commands.tmdbSearch(title, year), "The TMDB search failed"),
  choose: (path: string, kind: TmdbType, id: number) =>
    run(() => commands.setTmdbMatch(path, kind, id), "The match could not be taken"),
  notFound: (path: string) => run(() => commands.setTmdbNotFound(path), "The file could not be marked"),
  lookUpAgain: (path: string) => run(() => commands.retryTmdbLookup(path), "The lookup could not start"),
};
