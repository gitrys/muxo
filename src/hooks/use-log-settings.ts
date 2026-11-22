import { useCallback, useEffect, useState } from "react";
import { commands, type LogLevel, type LogSettings_Serialize } from "@/bindings";

/** The log file (D33): its level, where it is, and opening its folder. */
export function useLogSettings() {
  const [settings, setSettings] = useState<LogSettings_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    commands
      .logSettings()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setSettings(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The log settings could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  const setLevel = useCallback(async (level: LogLevel) => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setLogLevel(level);
      if (result.status === "ok") setSettings((current) => (current === null ? current : { ...current, level: result.data }));
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The log level could not be saved: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  const openFolder = useCallback(async () => {
    setError(null);
    try {
      const result = await commands.openLogFolder();
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`The log folder could not be opened: ${String(e)}`);
    }
  }, []);

  return { settings, error, busy, setLevel, openFolder };
}
