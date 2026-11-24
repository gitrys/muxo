import type { Theme } from "@/bindings";
import { applyLookTo, parseLook, type Look } from "@/themes";

/** Remembers the last theme in this browser profile, only to colour the first paint (D32). */
const CACHE_KEY = "muxo-theme";
/** The same for the colour scheme and the Custom choices (D70, D71), as JSON. */
const LOOK_CACHE_KEY = "muxo-look";

/** The look of the last start, or the default; the backend's setting replaces it once loaded. */
export function cachedLook(): Look {
  try {
    const value = window.localStorage.getItem(LOOK_CACHE_KEY);
    return parseLook(value === null ? null : JSON.parse(value));
  } catch {
    // No storage, or no valid JSON in it.
    return parseLook(null);
  }
}

export function cacheLook(look: Look): void {
  try {
    window.localStorage.setItem(LOOK_CACHE_KEY, JSON.stringify(look));
  } catch {
    // Without storage the first paint shows the default look; the setting applies right after.
  }
}

/** Shows `look` on the page (D70, D71); light or dark stays with applyTheme. */
export function applyLook(look: Look): void {
  applyLookTo(document.documentElement, look);
}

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
