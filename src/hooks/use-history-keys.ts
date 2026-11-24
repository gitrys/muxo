import { useEffect, useRef } from "react";
import { historyKeyAction, type HistoryAction } from "@/lib/history";

/**
 * Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z in the Main tab (D63, asked for in #14): undo and redo of the
 * user's changes. Off in other tabs; text fields, dialogs and menus keep the keys.
 */
export function useHistoryKeys(enabled: boolean, onStep: (action: HistoryAction) => void) {
  const step = useRef(onStep);
  useEffect(() => {
    step.current = onStep;
  }, [onStep]);
  useEffect(() => {
    if (!enabled) return;
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target instanceof HTMLElement ? event.target : null;
      const overlayOpen = document.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]') !== null;
      const action = historyKeyAction(event, target, overlayOpen);
      if (action === null) return;
      event.preventDefault();
      // Holding the keys repeats them; one step per press is enough.
      if (!event.repeat) step.current(action);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [enabled]);
}
