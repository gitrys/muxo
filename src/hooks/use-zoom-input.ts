import { useEffect, useRef, useState } from "react";
import { createWheelStepper, zoomKeyOf, type ZoomDirection } from "@/lib/zoom";

/** How long (ms) the zoom indicator stays after the last step. */
const INDICATOR_HIDE_MS = 1500;

export interface ZoomIndicatorState {
  /** Zoom of the last wheel or key step (also one tried at a limit); null before the first. */
  zoom: number | null;
  visible: boolean;
}

/**
 * Ctrl + mouse wheel and Ctrl + plus / minus / 0 anywhere in the window change the interface zoom (D72) through
 * `changeZoom` (useAppearance). Returns what the zoom indicator shows: the zoom after each step, also at a limit
 * (so it is clear why nothing changes), hidden INDICATOR_HIDE_MS after the last one.
 */
export function useZoomInput(changeZoom: (change: ZoomDirection | "reset") => number | null): ZoomIndicatorState {
  const change = useRef(changeZoom);
  useEffect(() => {
    change.current = changeZoom;
  });
  const [indicator, setIndicator] = useState<ZoomIndicatorState>({ zoom: null, visible: false });

  useEffect(() => {
    const step = createWheelStepper();
    let hideTimer: ReturnType<typeof setTimeout> | null = null;
    const show = (zoom: number | null) => {
      if (zoom === null) return;
      setIndicator({ zoom, visible: true });
      if (hideTimer !== null) clearTimeout(hideTimer);
      hideTimer = setTimeout(() => {
        hideTimer = null;
        setIndicator((current) => ({ ...current, visible: false }));
      }, INDICATOR_HIDE_MS);
    };
    const onWheel = (event: WheelEvent) => {
      if (!event.ctrlKey && !event.metaKey) return;
      // Ctrl + wheel never scrolls in Muxo: it only zooms.
      event.preventDefault();
      const direction = step(event.deltaY, event.deltaMode, event.timeStamp);
      if (direction) show(change.current(direction));
    };
    const onKey = (event: KeyboardEvent) => {
      const zoom = zoomKeyOf(event);
      if (!zoom) return;
      event.preventDefault();
      show(change.current(zoom));
    };
    // passive: false, or Chromium ignores preventDefault on window wheel listeners. Keys in the capture phase, so
    // the file list or the track table (which handle their own keys) cannot swallow them first.
    window.addEventListener("wheel", onWheel, { passive: false });
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("wheel", onWheel);
      window.removeEventListener("keydown", onKey, true);
      if (hideTimer !== null) clearTimeout(hideTimer);
    };
  }, []);

  return indicator;
}
