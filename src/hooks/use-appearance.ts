import { useEffect, useSyncExternalStore } from "react";
import { commands, type Appearance } from "@/bindings";
import {
  applyScheme,
  applyTheme,
  cacheScheme,
  cacheTheme,
  cachedScheme,
  cachedTheme,
  isDark,
  subscribeSystemDark,
  systemDark,
} from "@/lib/theme";
import { useBackendValue } from "./use-backend-value";

/**
 * The look of the app (D32, D70): theme, colour scheme and how removed tracks show. Loaded from
 * and saved to the backend; the page follows theme and scheme at once.
 */
export function useAppearance() {
  const appearance = useBackendValue(commands.appearance, "The appearance");

  // Until the setting is read, the theme and scheme of the last start (main.tsx painted with them).
  const theme = appearance.value?.theme ?? cachedTheme();
  useEffect(() => {
    cacheTheme(theme);
    return applyTheme(theme);
  }, [theme]);
  const scheme = appearance.value?.scheme ?? cachedScheme();
  useEffect(() => {
    cacheScheme(scheme);
    applyScheme(scheme);
  }, [scheme]);
  // What shows now: for "system" it follows the system, also when it changes later.
  const dark = isDark(theme, useSyncExternalStore(subscribeSystemDark, systemDark));

  const save = (next: Appearance) => appearance.save(() => commands.setAppearance(next));
  return {
    appearance: appearance.value,
    error: appearance.error,
    busy: appearance.busy,
    dark,
    save,
    /** The header's switch (D49): the opposite of what shows now; "System" stays in the settings. */
    toggleDark: () => {
      if (appearance.value) void save({ ...appearance.value, theme: dark ? "light" : "dark" });
    },
  };
}
