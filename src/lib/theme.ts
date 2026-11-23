import type { Theme } from "@/bindings";

/** Remembers the last theme in this browser profile, only to colour the first paint (D32). */
const CACHE_KEY = "muxo-theme";

/** Dark for "dark", light for "light", the system's choice for "system". */
export function isDark(theme: Theme, systemDark: boolean): boolean {
  return theme === "dark" || (theme === "system" && systemDark);
}

/** The theme of the last start, or "system"; the backend's setting replaces it once loaded. */
export function cachedTheme(): Theme {
  try {
    const value = window.localStorage.getItem(CACHE_KEY);
    return value === "light" || value === "dark" ? value : "system";
  } catch {
    return "system";
  }
}

export function cacheTheme(theme: Theme): void {
  try {
    window.localStorage.setItem(CACHE_KEY, theme);
  } catch {
    // Without storage the first paint follows the system; the setting applies right after.
  }
}

const darkQuery = () => window.matchMedia("(prefers-color-scheme: dark)");

/** Whether the system shows dark now. */
export function systemDark(): boolean {
  return darkQuery().matches;
}

/** Calls `onChange` whenever the system switches between light and dark; returns the unsubscribe. */
export function subscribeSystemDark(onChange: () => void): () => void {
  const query = darkQuery();
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

/**
 * Colours the page in `theme`; for "system" it follows the system, also when it changes later.
 * Returns a function that stops following.
 */
export function applyTheme(theme: Theme): () => void {
  const query = darkQuery();
  const apply = () => document.documentElement.classList.toggle("dark", isDark(theme, query.matches));
  apply();
  if (theme !== "system") return () => {};
  query.addEventListener("change", apply);
  return () => query.removeEventListener("change", apply);
}
