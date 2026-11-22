import { useCallback, useEffect, useState } from "react";
import { commands, type TmdbLimits } from "@/bindings";

/**
 * How long TMDB answers are cached and how fast Muxo asks (D30): the saved limits, the defaults
 * for Reset, and saving (the backend checks the ranges).
 */
export function useTmdbLimits() {
  const [saved, setSaved] = useState<TmdbLimits | null>(null);
  const [defaults, setDefaults] = useState<TmdbLimits | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    Promise.all([commands.tmdbLimits(), commands.defaultTmdbLimits()])
      .then(([current, standard]) => {
        if (!active) return;
        if (current.status === "ok") setSaved(current.data);
        else setError(current.error.message);
        if (standard.status === "ok") setDefaults(standard.data);
      })
      .catch((e: unknown) => {
        if (active) setError(`The TMDB limits could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  /** Resolves to true when the limits were taken. */
  const save = useCallback(async (limits: TmdbLimits): Promise<boolean> => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setTmdbLimits(limits);
      if (result.status === "ok") {
        setSaved(result.data);
        return true;
      }
      setError(result.error.message);
      return false;
    } catch (e: unknown) {
      setError(`The TMDB limits could not be saved: ${String(e)}`);
      return false;
    } finally {
      setBusy(false);
    }
  }, []);

  return { saved, defaults, error, busy, save };
}
