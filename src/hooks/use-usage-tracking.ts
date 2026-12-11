import { useEffect, useRef } from "react";
import { controlLabel, parseUsage, recordFlow, recordUse, USAGE_KEY, type UsageStore, type UsageWay } from "@/lib/usage";

/** Whether this build records usage (W2, D211): the development build only. */
export const USAGE_TRACKING = import.meta.env.DEV;

export function readUsage(): UsageStore {
  return parseUsage(localStorage.getItem(USAGE_KEY), Date.now());
}

function writeUsage(change: (store: UsageStore) => UsageStore) {
  try {
    localStorage.setItem(USAGE_KEY, JSON.stringify(change(readUsage())));
  } catch (e) {
    console.warn("Usage could not be kept", e);
  }
}

export function clearUsage() {
  localStorage.removeItem(USAGE_KEY);
}

/**
 * Counts each control used on the current tab, by click, key or right-click, and each move between
 * tabs (W2, D211). Only in the development build; nothing leaves this PC.
 */
export function useUsageTracking(tab: string) {
  const current = useRef(tab);
  useEffect(() => {
    if (!USAGE_TRACKING) return;
    const before = current.current;
    current.current = tab;
    if (before !== tab) writeUsage((store) => recordFlow(store, before, tab));
  }, [tab]);

  useEffect(() => {
    if (!USAGE_TRACKING) return;
    const used = (way: UsageWay, label: string | null) => {
      if (label !== null) writeUsage((store) => recordUse(store, current.current, label, way, Date.now()));
    };
    // `detail` 0: the click came from Enter or Space, not the mouse.
    const onClick = (event: MouseEvent) =>
      used(event.detail === 0 ? "key" : "click", controlLabel(event.target as Element | null));
    // A right-click counts on the control, or on the row it was made on (G23: "⋯" or right-click).
    const onMenu = (event: MouseEvent) => {
      const target = event.target as Element | null;
      used("right-click", controlLabel(target) ?? (target?.closest("[role='row'], tr, [data-row-key], [role='option']") ? "a row" : "elsewhere"));
    };
    document.addEventListener("click", onClick, true);
    document.addEventListener("contextmenu", onMenu, true);
    return () => {
      document.removeEventListener("click", onClick, true);
      document.removeEventListener("contextmenu", onMenu, true);
    };
  }, []);
}
