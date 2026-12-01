import { useEffect, useRef } from "react";
import { MOUSE_BACK, MOUSE_FORWARD } from "@/lib/mouse";

/** Marks a part with its own history for the side buttons (the folder sidebar, D37). */
export const OWN_MOUSE_HISTORY = "data-own-mouse-history";

/** True while a dialog or menu is open: the side buttons leave the press alone then. */
export function overlayOpen(): boolean {
  return document.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]') !== null;
}

/** True if the side buttons must leave this press alone: in such a part, or a dialog or menu open. */
function leftAlone(event: MouseEvent): boolean {
  const inOwn = event.target instanceof Element && event.target.closest(`[${OWN_MOUSE_HISTORY}]`) !== null;
  return inOwn || overlayOpen();
}

/**
 * The mouse's back and forward buttons anywhere in the window go back and forward through the links
 * followed (D80), except in a part with its own history and while a dialog or menu is open.
 */
export function useMouseHistory(onBack: () => void, onForward: () => void) {
  const latest = useRef({ onBack, onForward });
  useEffect(() => {
    latest.current = { onBack, onForward };
  });
  useEffect(() => {
    const side = (event: MouseEvent) => event.button === MOUSE_BACK || event.button === MOUSE_FORWARD;
    // Without this the webview might take the button as its own back or forward.
    const down = (event: MouseEvent) => {
      if (side(event) && !leftAlone(event)) event.preventDefault();
    };
    const up = (event: MouseEvent) => {
      if (!side(event) || leftAlone(event)) return;
      event.preventDefault();
      if (event.button === MOUSE_BACK) latest.current.onBack();
      else latest.current.onForward();
    };
    window.addEventListener("mousedown", down);
    window.addEventListener("mouseup", up);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("mouseup", up);
    };
  }, []);
}
