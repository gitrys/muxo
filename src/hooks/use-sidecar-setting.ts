import { useCallback, useEffect, useState } from "react";
import { commands } from "@/bindings";

/** Whether subtitle files next to a video come with it (D34), saved on each change. */
export function useSidecarSetting() {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    commands
      .sidecarSubtitles()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setOn(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The subtitle setting could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  const set = useCallback(async (next: boolean) => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setSidecarSubtitles(next);
      if (result.status === "ok") setOn(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The subtitle setting could not be saved: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  return { on, error, busy, set };
}
