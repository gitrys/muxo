import { useCallback, useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  commands,
  events,
  SUBTITLE_EXTENSIONS,
  VIDEO_EXTENSIONS,
  type AddPathsResult,
  type AddSubtitlesResult,
  type ExtractMode,
  type LibrarySnapshot_Serialize,
  type MoveDirection,
  type TrackChange_Deserialize,
  type TrackEdit_Deserialize,
} from "@/bindings";
import { mergeAdded } from "@/lib/season-subtitles";
import { describeStepped, type HistoryAction } from "@/lib/history";
import { describeApplied } from "@/lib/same-tracks";
import { inTurn } from "@/lib/backend";
import type { SubtitleRef } from "@/lib/subtitle-batch";
import { showToast } from "@/lib/toasts";
import { type NoHiPlan, type NoHiRefusal, noHiText } from "@/lib/bulk-tracks";

const EMPTY: LibrarySnapshot_Serialize = {
  files: [],
  warning: null,
  rulesNotice: null,
  newUnnamed: [],
  history: { undo: null, redo: null },
  addedSubtitles: [],
  looseSubtitles: [],
};

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** One sentence about what adding did, e.g. "Added 3 files. 1 was already listed." */
export function describeAdded(result: AddPathsResult): string {
  const parts: string[] = [];
  if (result.added > 0) parts.push(`Added ${plural(result.added, "file", "files")}.`);
  if (result.alreadyListed > 0) {
    parts.push(`${plural(result.alreadyListed, "file was", "files were")} already listed.`);
  }
  const excluded = [
    result.excludedFiles > 0 ? plural(result.excludedFiles, "file", "files") : null,
    result.excludedFolders > 0 ? plural(result.excludedFolders, "folder", "folders") : null,
  ].filter((part) => part !== null);
  if (excluded.length > 0) parts.push(`Left out by the exclusions: ${excluded.join(" and ")}.`);
  if (result.skipped.length > 0) {
    const list = result.skipped.map((s) => `${s.path} (${s.reason})`).join("; ");
    parts.push(`${plural(result.skipped.length, "path", "paths")} could not be read: ${list}`);
  }
  if (parts.length === 0) return "No video files found.";
  return parts.join(" ");
}

/** What adding subtitle files did (D34), e.g. "Added 2 subtitles. Not added: x.srt (reason)." */
export function describeSubtitlesAdded(result: AddSubtitlesResult): string {
  const parts: string[] = [];
  if (result.added > 0) parts.push(`Added ${plural(result.added, "subtitle", "subtitles")}.`);
  if (result.failed.length > 0) {
    const list = result.failed.map((f) => `${fileName(f.path)} (${f.reason})`).join("; ");
    parts.push(`Not added: ${list}`);
  }
  return parts.length === 0 ? "No subtitles added." : parts.join(" ");
}

/**
 * What failed of an action on `total` subtitles (D117): for one subtitle its message alone, as
 * before; else "Removing failed for 2 of 3 subtitles: a.srt (reason); b.srt (reason)".
 */
export function describeFailed(action: string, failed: { item: SubtitleRef; message: string }[], total: number): string {
  const first = failed[0];
  if (total === 1 && first !== undefined) return first.message;
  const list = failed.map((f) => `${f.item.name} (${f.message})`).join("; ");
  return `${action} failed for ${failed.length} of ${plural(total, "subtitle", "subtitles")}: ${list}`;
}

/** The note after "Restore original" put `n` subtitles back (D103, D117). */
export function describeRestored(n: number): string {
  return n === 1 ? "Restored the subtitle as it was added." : `Restored ${n} subtitles as they were added.`;
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** One sentence about what re-analysing did: `queued` of the `requested` files are analysed again. */
export function describeReanalysed(queued: number, requested: number): string {
  if (queued === 0) {
    return "Nothing to re-analyse: the files wait for an analysis already or were not found.";
  }
  const sentence = `Re-analysing ${plural(queued, "file", "files")}.`;
  const skipped = requested - queued;
  if (skipped <= 0) return sentence;
  return `${sentence} ${plural(skipped, "file was", "files were")} skipped: waiting for an analysis or not found.`;
}

/**
 * The file list as the backend reports it. The frontend only sends intents (add, re-analyse,
 * remove, reveal) and shows the snapshots that arrive with the `LibraryChanged` event (AGENTS.md:
 * the backend owns the state).
 */
export function useLibrary() {
  const [snapshot, setSnapshot] = useState<LibrarySnapshot_Serialize>(EMPTY);
  const [error, setError] = useState<string | null>(null);

  const apply = useCallback((next: LibrarySnapshot_Serialize) => setSnapshot(next), []);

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

  /** Adds files and folders: from the dialogs and from drag and drop. */
  /** Resolves to the first file taken into the list, for the window to show (ta_01); else null. */
  const addPaths = useCallback(async (paths: string[]): Promise<string | null> => {
    if (paths.length === 0) return null;
    setError(null);
    try {
      const result = await commands.addPaths(paths);
      if (result.status === "ok") {
        showToast(describeAdded(result.data), result.data.skipped.length > 0 ? "warning" : "info");
        return result.data.firstAdded;
      }
      setError(result.error.message);
    } catch (e: unknown) {
      setError(`Adding failed: ${String(e)}`);
    }
    return null;
  }, []);

  const pick = useCallback(
    async (options: Parameters<typeof open>[0]): Promise<string | null> => {
      setError(null);
      let selected: string | string[] | null;
      try {
        selected = await open(options);
      } catch (e: unknown) {
        setError(`The dialog could not be opened: ${String(e)}`);
        return null;
      }
      if (selected === null) return null;
      return addPaths(Array.isArray(selected) ? selected : [selected]);
    },
    [addPaths],
  );

  const addFolder = useCallback(
    () => pick({ directory: true, multiple: true, title: "Add folder" }),
    [pick],
  );
  const addFiles = useCallback(
    () =>
      pick({
        multiple: true,
        title: "Add files",
        filters: [{ name: "Videos", extensions: [...VIDEO_EXTENSIONS] }],
      }),
    [pick],
  );

  const removeFiles = useCallback(async (paths: string[]) => {
    setError(null);
    try {
      const result = await commands.removeFiles(paths);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Removing failed: ${String(e)}`);
    }
  }, []);

  /** Takes the done files out of the list ("Clear done", Inventar 1.4); the files on disk stay. */
  const clearDone = useCallback(async (paths: string[]) => {
    if (paths.length === 0) return;
    setError(null);
    try {
      const result = await commands.removeFiles(paths);
      if (result.status === "ok") {
        showToast(
          `Removed ${plural(result.data, "done file", "done files")} from the list. The files on disk stay.`,
        );
      } else {
        setError(result.error.message);
      }
    } catch (e: unknown) {
      setError(`Removing failed: ${String(e)}`);
    }
  }, []);

  const reanalyzeFiles = useCallback(async (paths: string[]) => {
    if (paths.length === 0) return;
    setError(null);
    try {
      const result = await commands.reanalyzeFiles(paths);
      if (result.status === "ok") {
        showToast(describeReanalysed(result.data, paths.length), result.data === 0 ? "warning" : "info");
      } else {
        setError(result.error.message);
      }
    } catch (e: unknown) {
      setError(`Re-analysing failed: ${String(e)}`);
    }
  }, []);

  /** Resolves to an error message for the picker, or `null` when the language was set. */
  const setOriginalLanguage = useCallback(async (paths: string[], language: string | null) => {
    try {
      const result = await commands.setOriginalLanguage(paths, language);
      return result.status === "ok" ? null : result.error.message;
    } catch (e: unknown) {
      return `Setting the original language failed: ${String(e)}`;
    }
  }, []);

  /** Like `setOriginalLanguage`, for every episode of a series. */
  const setSeriesOriginalLanguage = useCallback(async (seriesKey: string, language: string | null) => {
    try {
      const result = await commands.setSeriesOriginalLanguage(seriesKey, language);
      return result.status === "ok" ? null : result.error.message;
    } catch (e: unknown) {
      return `Setting the original language failed: ${String(e)}`;
    }
  }, []);

  /**
   * One change of the user to a track (D23); the new proposal arrives with `LibraryChanged`.
   * Resolves to the error message, or `null`. A typed value (language, name) shows its message at
   * its field; for a switch it goes to the window's error line.
   */
  const editTrack = useCallback(
    async (path: string, trackId: number, change: TrackChange_Deserialize): Promise<string | null> => {
      setError(null);
      let message: string | null = null;
      try {
        const result = await commands.editTrack(path, trackId, change);
        if (result.status === "error") message = result.error.message;
      } catch (e: unknown) {
        message = `Changing the track failed: ${String(e)}`;
      }
      const typed = change.flag === "language" || change.flag === "name";
      if (message !== null && !typed) setError(message);
      return message;
    },
    [],
  );

  /** Moves a kept track one place within its kind; a failure goes to the window's error line. */
  const moveTrack = useCallback(async (path: string, trackId: number, direction: MoveDirection) => {
    setError(null);
    try {
      const result = await commands.moveTrack(path, trackId, direction);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Moving the track failed: ${String(e)}`);
    }
  }, []);

  /** Drops the user's changes to a track, or to the whole file (`trackId` null). */
  const revertEdits = useCallback(async (path: string, trackId: number | null) => {
    setError(null);
    try {
      const result = await commands.revertEdits(path, trackId);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Reverting the changes failed: ${String(e)}`);
    }
  }, []);

  /**
   * Plays `path` with its subtitle track `trackId` in mpv (D64) and the audio track
   * `audioTrackId` (D100; null: the file's default); a failure goes to the error line.
   */
  const playWithSubtitle = useCallback(async (path: string, trackId: number, audioTrackId: number | null = null) => {
    setError(null);
    try {
      const result = await commands.playWithSubtitle({ path, trackId, audioTrackId });
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`mpv could not be started: ${String(e)}`);
    }
  }, []);

  /**
   * Exports a subtitle track as SRT where the user chooses in a save dialog, which starts next to
   * the video with a free name from the backend; or adds it without HI as a track, which needs
   * no place (D65, D96). The job reports when it is done; a cancelled dialog does nothing.
   */
  const extractSubtitle = useCallback(async (path: string, trackId: number, mode: ExtractMode) => {
    setError(null);
    try {
      let target: string | null = null;
      if (mode !== "addNoHi") {
        const suggested = await commands.subtitleExportPath(path, trackId, mode);
        if (suggested.status === "error") return setError(suggested.error.message);
        target = await save({
          title: "Export subtitle",
          defaultPath: suggested.data,
          filters: [{ name: "SubRip subtitle", extensions: ["srt"] }],
        });
        if (target === null) return;
      }
      const result = await commands.extractSubtitle(path, trackId, mode, target);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Exporting the subtitle failed: ${String(e)}`);
    }
  }, []);

  /**
   * Adds the subtitle tracks of a bulk editor row without HI as tracks (D66, D164): one job each,
   * as at a single track; one note says in how many episodes they run and what was left out.
   */
  const addWithoutHi = useCallback(async (plan: NoHiPlan) => {
    setError(null);
    const refused: NoHiRefusal[] = [];
    for (const target of plan.targets) {
      try {
        const result = await commands.extractSubtitle(target.path, target.trackId, "addNoHi", null);
        if (result.status === "error") refused.push({ target, reason: result.error.message });
      } catch (e: unknown) {
        refused.push({ target, reason: `Adding the subtitle failed: ${String(e)}` });
      }
    }
    const note = noHiText(plan, refused);
    showToast(note.text, note.warning ? "warning" : "info");
  }, []);

  /** Syncs an added subtitle to an audio track (D68); resolves to the job id, or null on failure. */
  const syncSubtitle = useCallback(
    async (path: string, trackId: number, audioTrackId: number, engine: string): Promise<number | null> => {
      setError(null);
      try {
        const result = await commands.syncSubtitle({ path, trackId, audioTrackId, engine });
        if (result.status === "ok") return result.data;
        setError(result.error.message);
      } catch (e: unknown) {
        setError(`The sync could not start: ${String(e)}`);
      }
      return null;
    },
    [],
  );

  /** Drops the user's changes to several files as one step of the history (D63). */
  const revertAllEdits = useCallback(async (paths: string[]) => {
    setError(null);
    try {
      const result = await commands.revertAllEdits(paths);
      if (result.status === "error") setError(result.error.message);
      else if (result.data.skipped.length > 0) showToast(describeLeftOut(result.data.skipped), "warning");
    } catch (e: unknown) {
      setError(`Reverting the changes failed: ${String(e)}`);
    }
  }, []);

  /**
   * Undoes or redoes the last change (D63), with a message; resolves to the files it changed, so
   * the window can show the first one, or `null` when nothing happened.
   */
  const stepHistory = useCallback(async (action: HistoryAction): Promise<string[] | null> => {
    setError(null);
    try {
      const result = await (action === "undo" ? commands.undoChange() : commands.redoChange());
      if (result.status === "error") {
        setError(result.error.message);
        return null;
      }
      showToast(describeStepped(result.data, action), result.data.skipped.length > 0 ? "warning" : "info");
      return result.data.paths;
    } catch (e: unknown) {
      setError(`${action === "undo" ? "Undo" : "Redo"} failed: ${String(e)}`);
      return null;
    }
  }, []);

  /**
   * Several changes to tracks of several files as one step of the history (D128), from the bulk
   * editor; the new proposals arrive with `LibraryChanged`. Files left out are named in a warning
   * after `text`, which says what was changed.
   */
  const editTracks = useCallback(async (edits: TrackEdit_Deserialize[], text: string) => {
    if (edits.length === 0) return;
    setError(null);
    try {
      const result = await commands.editTracks(edits);
      if (result.status === "error") setError(result.error.message);
      else if (result.data.skipped.length > 0) showToast(`${text}. ${describeLeftOut(result.data.skipped)}`, "warning");
    } catch (e: unknown) {
      setError(`Changing the tracks failed: ${String(e)}`);
    }
  }, []);

  /** Applies the changes to `source` (`changes` of them) to `targets` with the same tracks (D62). */
  const applyEdits = useCallback(async (source: string, targets: string[], changes: number) => {
    setError(null);
    try {
      const result = await commands.applyEdits(source, targets);
      if (result.status === "ok") {
        showToast(describeApplied(result.data, changes), result.data.skipped.length > 0 ? "warning" : "info");
      } else {
        setError(result.error.message);
      }
    } catch (e: unknown) {
      setError(`Applying the changes failed: ${String(e)}`);
    }
  }, []);

  /** Adds subtitle files to the file `path` (D34): chosen in the dialog, copied and read by the backend. */
  /** Adds subtitle files to the listed file `path` (D34): from the dialog or dragged from the sidebar (D43). */
  const addSubtitleFiles = useCallback(async (path: string, files: string[]) => {
    if (files.length === 0) return;
    setError(null);
    try {
      const result = await commands.addSubtitles(path, files);
      if (result.status === "ok") {
        showToast(describeSubtitlesAdded(result.data), result.data.failed.length > 0 ? "warning" : "info");
      } else {
        setError(result.error.message);
      }
    } catch (e: unknown) {
      setError(`Adding the subtitles failed: ${String(e)}`);
    }
  }, []);

  /** Subtitle files chosen in the system dialog; null when cancelled or it failed. */
  const pickSubtitleFiles = useCallback(async (): Promise<string[] | null> => {
    setError(null);
    try {
      const picked = await open({
        multiple: true,
        directory: false,
        title: "Add subtitles",
        filters: [{ name: "Subtitles", extensions: [...SUBTITLE_EXTENSIONS] }],
      });
      if (picked === null) return null;
      return Array.isArray(picked) ? picked : [picked];
    } catch (e: unknown) {
      setError(`The dialog could not be opened: ${String(e)}`);
      return null;
    }
  }, []);

  const addSubtitles = useCallback(async (path: string) => {
    const picked = await pickSubtitleFiles();
    if (picked !== null) await addSubtitleFiles(path, picked);
  }, [addSubtitleFiles, pickSubtitleFiles]);

  /**
   * Subtitles for several episodes of a season (D60): each episode the usual way, one message.
   * `loose` are kept without a video in the Subtitles tab (D116), in the same message.
   */
  const addSubtitlesToEpisodes = useCallback(async (groups: { path: string; files: string[] }[], loose: string[] = []) => {
    setError(null);
    const results: AddSubtitlesResult[] = [];
    if (loose.length > 0) {
      try {
        const result = await commands.addLooseSubtitles(loose);
        results.push(
          result.status === "ok"
            ? result.data
            : { added: 0, failed: loose.map((path) => ({ path, reason: result.error.message })) },
        );
      } catch (e: unknown) {
        results.push({ added: 0, failed: loose.map((path) => ({ path, reason: String(e) })) });
      }
    }
    for (const group of groups) {
      try {
        const result = await commands.addSubtitles(group.path, group.files);
        results.push(
          result.status === "ok"
            ? result.data
            : { added: 0, failed: group.files.map((path) => ({ path, reason: result.error.message })) },
        );
      } catch (e: unknown) {
        results.push({ added: 0, failed: group.files.map((path) => ({ path, reason: String(e) })) });
      }
    }
    const merged = mergeAdded(results);
    showToast(describeSubtitlesAdded(merged), merged.failed.length > 0 ? "warning" : "info");
  }, []);

  /** Takes an added subtitle away; Muxo's copy goes, the file on disk stays. */
  const removeSubtitle = useCallback(async (path: string, trackId: number) => {
    setError(null);
    try {
      const result = await commands.removeSubtitle(path, trackId);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Removing the subtitle failed: ${String(e)}`);
    }
  }, []);

  /**
   * Takes subtitles from the Subtitles tab, one after the other (D117): from their video, or from
   * the list when without a video (D116). Muxo's copies go, the files on disk stay.
   */
  const removeSubtitles = useCallback(async (subtitles: SubtitleRef[]) => {
    setError(null);
    const { failed } = await inTurn(
      subtitles,
      (s) => (s.withoutVideo ? commands.removeLooseSubtitle(s.path) : commands.removeSubtitle(s.path, s.trackId)),
      "Removing the subtitle failed",
    );
    if (failed.length > 0) setError(describeFailed("Removing", failed, subtitles.length));
  }, []);

  /** Shows the file the processing saved for a subtitle without a video (D116). */
  const revealLooseSaved = useCallback(async (path: string) => {
    setError(null);
    try {
      const result = await commands.revealLooseSaved(path);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`Showing the file failed: ${String(e)}`);
    }
  }, []);

  /** Puts the added subtitle back as it was added (D103), after HI removal or a sync that did not fit. */
  const restoreSubtitle = useCallback(async (path: string, trackId: number) => {
    setError(null);
    try {
      const result = await commands.restoreSubtitle(path, trackId);
      if (result.status === "error") setError(result.error.message);
      else showToast("Restored the subtitle as it was added.", "info");
    } catch (e: unknown) {
      setError(`Restoring the subtitle failed: ${String(e)}`);
    }
  }, []);

  /** "Restore original" (D103) for several subtitles of the Subtitles tab, one after the other (D117). */
  const restoreSubtitles = useCallback(async (subtitles: SubtitleRef[]) => {
    setError(null);
    const { done, failed } = await inTurn(
      subtitles,
      (s) => commands.restoreSubtitle(s.path, s.trackId),
      "Restoring the subtitle failed",
    );
    if (failed.length > 0) setError(describeFailed("Restoring", failed, subtitles.length));
    if (done.length > 0) showToast(describeRestored(done.length), "info");
  }, []);

  const revealFile = useCallback(async (path: string) => {
    setError(null);
    try {
      const result = await commands.revealFile(path);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`The file manager could not be opened: ${String(e)}`);
    }
  }, []);

  /** Opens the folder of Muxo's working copies of a file's added subtitles (D96). */
  const openWorkingFolder = useCallback(async (path: string) => {
    setError(null);
    try {
      const result = await commands.openWorkingFolder(path);
      if (result.status === "error") setError(result.error.message);
    } catch (e: unknown) {
      setError(`The file manager could not be opened: ${String(e)}`);
    }
  }, []);

  /** The user acted on the notice of new channel counts and subtitle codecs without a name (D46). */
  const dismissNewUnnamed = useCallback(() => {
    void commands
      .dismissNewUnnamed()
      .then((result) => {
        if (result.status === "error") setError(result.error.message);
      })
      .catch((e: unknown) => setError(`The notice could not be closed: ${String(e)}`));
  }, []);

  return {
    files: snapshot.files,
    warning: snapshot.warning,
    rulesNotice: snapshot.rulesNotice,
    newUnnamed: snapshot.newUnnamed,
    history: snapshot.history,
    addedSubtitles: snapshot.addedSubtitles,
    /** Subtitles in the Subtitles tab without a video (D116). */
    looseSubtitles: snapshot.looseSubtitles,
    dismissNewUnnamed,
    error,
    addPaths,
    addFolder,
    addFiles,
    removeFiles,
    clearDone,
    reanalyzeFiles,
    setOriginalLanguage,
    setSeriesOriginalLanguage,
    editTrack,
    moveTrack,
    revertEdits,
    applyEdits,
    editTracks,
    revertAllEdits,
    playWithSubtitle,
    extractSubtitle,
    addWithoutHi,
    syncSubtitle,
    stepHistory,
    revealFile,
    openWorkingFolder,
    addSubtitles,
    addSubtitleFiles,
    pickSubtitleFiles,
    addSubtitlesToEpisodes,
    removeSubtitle,
    removeSubtitles,
    revealLooseSaved,
    restoreSubtitle,
    restoreSubtitles,
  };
}

/** "Left out: b.mkv (Waits for or is in a remux)". */
function describeLeftOut(skipped: { path: string; reason: string }[]): string {
  return `Left out: ${skipped.map((s) => `${fileName(s.path)} (${s.reason})`).join("; ")}`;
}
