import { useEffect } from "react";
import { commands, type Appearance } from "@/bindings";
import { applyTheme, cacheTheme, cachedTheme } from "@/lib/theme";
import { useBackendValue } from "./use-backend-value";

/**
 * The look of the app (D32): theme and how removed tracks show. Loaded from and saved to the
 * backend; the page follows the theme at once.
 */
export function useAppearance() {
  const appearance = useBackendValue(commands.appearance, "The appearance");

  // Until the setting is read, the theme of the last start (main.tsx painted with it).
  const theme = appearance.value?.theme ?? cachedTheme();
  useEffect(() => {
    cacheTheme(theme);
    return applyTheme(theme);
  }, [theme]);

  return {
    appearance: appearance.value,
    error: appearance.error,
    busy: appearance.busy,
    save: (next: Appearance) => appearance.save(() => commands.setAppearance(next)),
  };
}
