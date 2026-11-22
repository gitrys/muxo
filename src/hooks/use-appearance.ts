import { useCallback, useEffect, useState } from "react";
import { commands, type Appearance } from "@/bindings";
import { applyTheme, cacheTheme, cachedTheme } from "@/lib/theme";

/**
 * The look of the app (D32): theme and how removed tracks show. Loaded from and saved to the
 * backend; the page follows the theme at once.
 */
export function useAppearance() {
  const [appearance, setAppearance] = useState<Appearance | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    commands
      .appearance()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setAppearance(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (active) setError(`The appearance could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  // Until the setting is read, the theme of the last start (main.tsx painted with it).
  const theme = appearance?.theme ?? cachedTheme();
  useEffect(() => {
    cacheTheme(theme);
    return applyTheme(theme);
  }, [theme]);

  const save = useCallback(async (next: Appearance) => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setAppearance(next);
      if (result.status === "ok") setAppearance(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The appearance could not be saved: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  return { appearance, error, busy, save };
}
