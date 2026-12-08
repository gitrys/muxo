import { useEffect, useRef } from "react";
import { audioSyncKeyAction, keyRepeats } from "@/lib/audio-sync";
import type { AudioSyncAction } from "@/lib/shortcuts";

/**
 * The keys of the Audio sync tab (D147), as in the user's two-mpv test script: Space, the arrows,
 * 1/2/3, L and ; : , . [ ]. Only while the tab is shown; text fields, dialogs, menus and focused
 * controls keep their keys (`audioSyncKeyAction`), but not a panel marked `data-keeps-keys`.
 */
export function useAudioSyncKeys(enabled: boolean, onKey: (action: AudioSyncAction) => void) {
  const act = useRef(onKey);
  useEffect(() => {
    act.current = onKey;
  }, [onKey]);
  useEffect(() => {
    if (!enabled) return;
    const onKeyDown = (event: KeyboardEvent) => {
      const element = event.target instanceof HTMLElement ? event.target : null;
      const target =
        element === null
          ? null
          : {
              tagName: element.tagName,
              type: element instanceof HTMLInputElement ? element.type : undefined,
              isContentEditable: element.isContentEditable,
              role: element.getAttribute("role"),
            };
      // A panel marked `data-keeps-keys` (the look behind “View”, D176) leaves the keys to the tab.
      const overlayOpen =
        document.querySelector('[role="dialog"]:not([data-keeps-keys]), [role="alertdialog"], [role="menu"]') !== null;
      const action = audioSyncKeyAction(event, target, overlayOpen);
      if (action === null) return;
      // Space and the arrows would scroll the page too.
      event.preventDefault();
      if (event.repeat && !keyRepeats(action)) return;
      act.current(action);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [enabled]);
}
