import { useCallback, useEffect, useState } from "react";
import { commands, type KeyStatus_Serialize } from "@/bindings";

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

  return { status, error, busy, saveKey, removeKey };
}
