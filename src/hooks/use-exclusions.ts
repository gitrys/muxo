import { useCallback, useEffect, useState } from "react";
import { commands, type Exclusions } from "@/bindings";

/**
 * What the folder search leaves out (D31): the saved lists, the defaults for Reset, and saving.
 * Each change is saved at once; the backend returns the lists as kept (trimmed, no repeats).
 */
export function useExclusions() {
  const [saved, setSaved] = useState<Exclusions | null>(null);
  const [defaults, setDefaults] = useState<Exclusions | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    Promise.all([commands.exclusions(), commands.defaultExclusions()])
      .then(([current, standard]) => {
        if (!active) return;
        if (current.status === "ok") setSaved(current.data);
        else setError(current.error.message);
        if (standard.status === "ok") setDefaults(standard.data);
      })
      .catch((e: unknown) => {
        if (active) setError(`The exclusions could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  const save = useCallback(async (exclusions: Exclusions) => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setExclusions(exclusions);
      if (result.status === "ok") setSaved(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The exclusions could not be saved: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  return { saved, defaults, error, busy, save };
}
