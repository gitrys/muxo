import { useCallback, useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands, events, type LibrarySnapshot_Serialize } from "@/bindings";

const EMPTY: LibrarySnapshot_Serialize = { files: [] };

function isSettled(snapshot: LibrarySnapshot_Serialize): boolean {
  return snapshot.files.every((file) => file.status.status !== "pending");
}

/**
 * The file list as the backend reports it. The frontend only sends intents (add a folder) and shows
 * the snapshots that arrive with the `LibraryChanged` event (AGENTS.md: the backend owns the state).
 */
export function useLibrary() {
  const [snapshot, setSnapshot] = useState<LibrarySnapshot_Serialize>(EMPTY);
  const [error, setError] = useState<string | null>(null);
  const [analysisMs, setAnalysisMs] = useState<number | null>(null);
  // Start of the last "add folder", to measure how long the analysis took.
  const analysisStart = useRef<number | null>(null);

  const apply = useCallback((next: LibrarySnapshot_Serialize) => {
    setSnapshot(next);
    if (analysisStart.current !== null && isSettled(next)) {
      setAnalysisMs(performance.now() - analysisStart.current);
      analysisStart.current = null;
    }
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    events.libraryChanged
      .listen((event) => {
        if (active) apply(event.payload);
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Updates from the backend are not received: ${String(e)}`);
      });

    commands
      .librarySnapshot()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") apply(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
        if (active) setError(`Backend not reachable: ${String(e)}`);
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [apply]);

  const addFolder = useCallback(async () => {
    setError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({ directory: true, multiple: true, title: "Add folder" });
    } catch (e: unknown) {
      setError(`The folder dialog could not be opened: ${String(e)}`);
      return;
    }
    if (selected === null) return;

    analysisStart.current = performance.now();
    setAnalysisMs(null);
    const paths = Array.isArray(selected) ? selected : [selected];
    try {
      const result = await commands.addPaths(paths);
      if (result.status === "error") {
        analysisStart.current = null;
        setError(result.error.message);
      }
    } catch (e: unknown) {
      analysisStart.current = null;
      setError(`Adding the folder failed: ${String(e)}`);
    }
  }, []);

  return { files: snapshot.files, error, analysisMs, addFolder };
}
