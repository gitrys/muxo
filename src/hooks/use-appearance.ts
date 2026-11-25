import { useEffect, useRef, useSyncExternalStore } from "react";
import { commands, type Appearance } from "@/bindings";
import {
  applyLook,
  applyTheme,
  cacheLook,
  cacheTheme,
  cachedLook,
  cachedTheme,
  isDark,
  subscribeSystemDark,
  systemDark,
} from "@/lib/theme";
import { setLinkFrames } from "@/lib/linked";
import { ZOOM, nextZoom, type ZoomDirection } from "@/lib/zoom";
import { resolveLook } from "@/themes";
import { useBackendValue } from "./use-backend-value";

/**
 * The look of the app (D32, D76, D77, D78): theme, colour scheme or Custom look, interface zoom
 * and how removed tracks show. Loaded from and saved to the backend; the page follows theme and
 * look at once, the backend applies the zoom.
 */
export function useAppearance() {
  const appearance = useBackendValue(commands.appearance, "The appearance");

  // Until the setting is read, the theme and scheme of the last start (main.tsx painted with them).
  const theme = appearance.value?.theme ?? cachedTheme();
  useEffect(() => {
    cacheTheme(theme);
    return applyTheme(theme);
  }, [theme]);
  // Field by field, so the effect runs when the look changes, not on every render.
  const { scheme, font, radius, pills } = appearance.value ? resolveLook(appearance.value) : cachedLook();
  useEffect(() => {
    const look = { scheme, font, radius, pills };
    cacheLook(look);
    applyLook(look);
  }, [scheme, font, radius, pills]);
  // Whether link targets are framed (D80); on until the setting is read.
  const highlightLinks = appearance.value?.highlightLinks ?? true;
  useEffect(() => setLinkFrames(highlightLinks), [highlightLinks]);
  // What shows now: for "system" it follows the system, also when it changes later.
  const dark = isDark(theme, useSyncExternalStore(subscribeSystemDark, systemDark));

  const save = (next: Appearance) => appearance.save(() => commands.setAppearance(next));

  // The zoom last asked for until the backend's answer shows it, so quick steps (wheel notches,
  // held keys) each go one further instead of repeating the step of the value shown (D78).
  const pendingZoom = useRef<number | null>(null);
  const shownZoom = appearance.value?.zoom;
  useEffect(() => {
    if (pendingZoom.current === shownZoom) pendingZoom.current = null;
  }, [shownZoom]);
  /** One zoom step, or back to 100 %; returns the zoom asked for, or null before the setting is read. */
  const changeZoom = (change: ZoomDirection | "reset"): number | null => {
    const current = appearance.value;
    if (!current) return null;
    const from = pendingZoom.current ?? current.zoom;
    const next = change === "reset" ? ZOOM.default : nextZoom(from, change);
    if (next !== from) {
      pendingZoom.current = next;
      void save({ ...current, zoom: next }).then((saved) => {
        // Refused: the value shown is what counts again.
        if (!saved && pendingZoom.current === next) pendingZoom.current = null;
      });
    }
    return next;
  };

  return {
    appearance: appearance.value,
    error: appearance.error,
    busy: appearance.busy,
    dark,
    save,
    changeZoom,
    /** The header's switch (D49): the opposite of what shows now; "System" stays in the settings. */
    toggleDark: () => {
      if (appearance.value) void save({ ...appearance.value, theme: dark ? "light" : "dark" });
    },
  };
}
