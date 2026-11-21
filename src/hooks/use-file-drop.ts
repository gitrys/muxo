import { useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";

/**
 * Files and folders dropped anywhere on the window. Tauri delivers the real paths (the webview's
 * own drag and drop would only give file names). `dragging` is true while something is held over
 * the window.
 */
export function useFileDrop(onDrop: (paths: string[]) => void) {
  const [dragging, setDragging] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (!active) return;
        const payload = event.payload;
        if (payload.type === "enter" || payload.type === "over") {
          setDragging(true);
        } else if (payload.type === "leave") {
          setDragging(false);
        } else {
          setDragging(false);
          onDrop(payload.paths);
        }
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Dropping files is not available: ${String(e)}`);
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [onDrop]);

  return { dragging, error };
}
