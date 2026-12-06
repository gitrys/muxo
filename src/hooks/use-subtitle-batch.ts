import { useCallback, useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { commands, JOB_KINDS, SUBTITLE_EXTENSIONS, type Job_Serialize, type ProcessRequest } from "@/bindings";
import { isActiveJob, NO_INTENT, processSummary, rowKey, type EditorTab, type RowIntent } from "@/lib/subtitle-batch";
import { showToast } from "@/lib/toasts";

/**
 * The Subtitles tab's state in the window (D74): what is ticked per row, which rows are selected
 * and which one is open in the editor (D108), kept here so it survives switching tabs (not a
 * restart); and the intents it sends.
 * The subtitles themselves and their results are the backend's (file list, jobs).
 */
export function useSubtitleBatch() {
  const [intents, setIntents] = useState<ReadonlyMap<string, RowIntent>>(new Map());
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState<string | null>(null);

  const intentOf = useCallback((key: string) => intents.get(key) ?? NO_INTENT, [intents]);

  /** Changes the intent of the rows `keys`. */
  const setIntent = useCallback((keys: string[], change: Partial<RowIntent>) => {
    setIntents((current) => {
      const next = new Map(current);
      for (const key of keys) next.set(key, { ...(current.get(key) ?? NO_INTENT), ...change });
      return next;
    });
  }, []);

  const setSelectedKeys = useCallback((keys: string[], on: boolean) => {
    setSelected((current) => {
      const next = new Set(current);
      for (const key of keys) {
        if (on) next.add(key);
        else next.delete(key);
      }
      return next;
    });
  }, []);

  const clearSelection = useCallback(() => setSelected(new Set()), []);

  // The subtitle open in the editor (D108), apart from the ticked selection, and the editor's tab;
  // kept while another tab of Muxo is shown, not over a restart.
  const [editing, setEditing] = useState<string | null>(null);
  const [editorTab, setEditorTab] = useState<EditorTab>("timing");
  // Rows to bring into sight, asked for from elsewhere (Bulk edit, UI audit P9): the tab opens
  // their collapsed sections and clears it.
  const [reveal, setReveal] = useState<readonly string[] | null>(null);

  /** Queues the rows; a refused row keeps its ticks and is named in the message. */
  const process = useCallback(async (requests: ProcessRequest[]) => {
    setError(null);
    try {
      const result = await commands.processSubtitles(requests);
      if (result.status === "error") return setError(result.error.message);
      const refused = result.data.filter((r) => r.error !== null);
      // Ticks of queued rows are done with: the status column takes over.
      const queued = result.data.filter((r) => r.job !== null);
      setIntents((current) => {
        const next = new Map(current);
        for (const r of queued) {
          const key = rowKey(r.path, r.trackId);
          next.set(key, { ...(current.get(key) ?? NO_INTENT), hi: false, sync: false });
        }
        return next;
      });
      if (refused.length > 0) {
        showToast(
          `${refused.length === 1 ? "1 subtitle was" : `${refused.length} subtitles were`} not queued: ${refused
            .map((r) => r.error)
            .join(" · ")}`,
          "warning",
        );
      }
    } catch (e: unknown) {
      setError(`Processing could not start: ${String(e)}`);
    }
  }, []);

  /** Cancels the waiting and the running processing. */
  const stop = useCallback(async () => {
    setError(null);
    try {
      const result = await commands.stopSubtitleProcessing();
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Stopping failed: ${String(e)}`);
    }
  }, []);

  /** The subtitle files among `paths`, folders searched (with subfolders); null on failure. */
  const subtitleFilesIn = useCallback(async (paths: string[]): Promise<string[] | null> => {
    setError(null);
    try {
      const result = await commands.subtitleFiles(paths);
      if (result.status === "error") {
        setError(result.error.message);
        return null;
      }
      const { files, skipped } = result.data;
      if (skipped > 0) {
        showToast(`${skipped === 1 ? "1 file is" : `${skipped} files are`} no subtitle and ${skipped === 1 ? "was" : "were"} left out.`, "info");
      }
      if (files.length === 0) showToast("No subtitle files found.", "info");
      return files;
    } catch (e: unknown) {
      setError(`The subtitle files could not be read: ${String(e)}`);
      return null;
    }
  }, []);

  /** Subtitle files or a folder chosen in the system dialog, as subtitle files; null when cancelled. */
  const pick = useCallback(
    async (folder: boolean): Promise<string[] | null> => {
      setError(null);
      try {
        const picked = await open(
          folder
            ? { directory: true, multiple: false, title: "Add a folder of subtitles" }
            : {
                directory: false,
                multiple: true,
                title: "Add subtitles",
                filters: [{ name: "Subtitles", extensions: [...SUBTITLE_EXTENSIONS] }],
              },
        );
        if (picked === null) return null;
        return subtitleFilesIn(Array.isArray(picked) ? picked : [picked]);
      } catch (e: unknown) {
        setError(`The dialog could not be opened: ${String(e)}`);
        return null;
      }
    },
    [subtitleFilesIn],
  );

  return {
    intentOf,
    setIntent,
    selected,
    setSelectedKeys,
    clearSelection,
    editing,
    setEditing,
    editorTab,
    setEditorTab,
    reveal,
    setReveal,
    process,
    stop,
    subtitleFilesIn,
    pick,
    error,
    clearError: () => setError(null),
  };
}

export type SubtitleBatch = ReturnType<typeof useSubtitleBatch>;

/**
 * One message when the processing jobs seen running have all ended (D74), as the old app's
 * "Subtitles batch finished"; works on whatever tab is open. `onShow` opens the Subtitles tab from
 * the message ("Show"); `null` while that tab is shown, where the message needs no button.
 */
export function useSubtitlesProcessed(jobs: Job_Serialize[], onShow: (() => void) | null) {
  const watched = useRef<Set<number>>(new Set());
  // The latest, so a click on "Show" later jumps from where the user is then.
  const show = useRef(onShow);
  useEffect(() => {
    show.current = onShow;
  });
  useEffect(() => {
    const processing = jobs.filter((job) => job.kind === JOB_KINDS.subtitleProcess);
    for (const job of processing) if (isActiveJob(job)) watched.current.add(job.id);
    if (watched.current.size === 0) return;
    const mine = processing.filter((job) => watched.current.has(job.id));
    if (mine.some(isActiveJob)) return;
    watched.current = new Set();
    const summary = processSummary(mine);
    showToast(
      summary.text,
      summary.warning ? "warning" : "info",
      show.current === null ? undefined : { label: "Show", run: () => show.current?.() },
    );
  }, [jobs]);
}
