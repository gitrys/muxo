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
import { inTurn, outcomeOf, refusalOf, type Outcome } from "@/lib/backend";
import { useCommandRunner } from "@/hooks/use-command-runner";
import { followState } from "@/lib/follow-state";
import type { SubtitleRef } from "@/lib/subtitle-batch";
import { joinAll, type ListJoin, shortMessage } from "@/lib/short-list";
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
export function describeAdded(result: AddPathsResult, join: ListJoin = joinAll): string {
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
    const list = join(result.skipped.map((s) => `${s.path} (${s.reason})`));
    parts.push(`${plural(result.skipped.length, "path", "paths")} could not be read: ${list}`);
  }
  if (parts.length === 0) return "No video files found.";
  return parts.join(" ");
}

/** What adding subtitle files did (D34), e.g. "Added 2 subtitles. Not added: x.srt (reason)." */
export function describeSubtitlesAdded(result: AddSubtitlesResult, join: ListJoin = joinAll): string {
  const parts: string[] = [];
  if (result.added > 0) parts.push(`Added ${plural(result.added, "subtitle", "subtitles")}.`);
  if (result.failed.length > 0) {
    const list = join(result.failed.map((f) => `${fileName(f.path)} (${f.reason})`));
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
  const { error, setError, run } = useCommandRunner();

  const apply = useCallback((next: LibrarySnapshot_Serialize) => setSnapshot(next), []);

  useEffect(
    () =>
      followState((handler) => events.libraryChanged.listen(handler), () => commands.librarySnapshot(), apply, {
        report: setError,
        notHeard: "Updates from the backend are not received",
        notLoaded: "Backend not reachable",
      }),
    [apply, setError],
  );

  /** Adds files and folders, from the dialogs and from drag and drop. Resolves to the first file taken into the list, for the window to show (ta_01); else null. */
  const addPaths = useCallback(async (paths: string[]): Promise<string | null> => {
    if (paths.length === 0) return null;
    const result = await run(() => commands.addPaths(paths), "Adding failed");
    if (result.status === "error") return null;
    showToast(shortMessage((join) => describeAdded(result.data, join)), result.data.skipped.length > 0 ? "warning" : "info");
    return result.data.firstAdded;
  }, [run]);

  /** What the user chose in the system dialog; null when cancelled or it did not open. */
  const choose = useCallback(
    async (options: Parameters<typeof open>[0]): Promise<string[] | null> => {
      setError(null);
      try {
        const chosen: string | string[] | null = await open(options);
        return chosen === null ? null : [chosen].flat();
      } catch (e: unknown) {
        setError(`The dialog could not be opened: ${String(e)}`);
        return null;
      }
    },
    [setError],
  );

  const pick = useCallback(
    async (options: Parameters<typeof open>[0]): Promise<string | null> => {
      const chosen = await choose(options);
      return chosen === null ? null : addPaths(chosen);
    },
    [addPaths, choose],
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
    await run(() => commands.removeFiles(paths), "Removing failed");
  }, [run]);

  /** Takes the done files out of the list ("Clear done", Inventar 1.4); the files on disk stay. */
  const clearDone = useCallback(async (paths: string[]) => {
    if (paths.length === 0) return;
    const result = await run(() => commands.removeFiles(paths), "Removing failed");
    if (result.status === "ok") {
      showToast(`Removed ${plural(result.data, "done file", "done files")} from the list. The files on disk stay.`);
    }
  }, [run]);

  const reanalyzeFiles = useCallback(async (paths: string[]) => {
    if (paths.length === 0) return;
    const result = await run(() => commands.reanalyzeFiles(paths), "Re-analysing failed");
    if (result.status === "ok") {
      showToast(describeReanalysed(result.data, paths.length), result.data === 0 ? "warning" : "info");
    }
  }, [run]);

  /** Resolves to an error message for the picker, or `null` when the language was set. */
  const setOriginalLanguage = useCallback(
    (paths: string[], language: string | null) =>
      refusalOf(() => commands.setOriginalLanguage(paths, language), "Setting the original language failed"),
    [],
  );

  /** Like `setOriginalLanguage`, for every episode of a series. */
  const setSeriesOriginalLanguage = useCallback(
    (seriesKey: string, language: string | null) =>
      refusalOf(() => commands.setSeriesOriginalLanguage(seriesKey, language), "Setting the original language failed"),
    [],
  );

  /**
   * One change of the user to a track (D23); the new proposal arrives with `LibraryChanged`.
   * Resolves to the error message, or `null`. A typed value (language, name) shows its message at
   * its field; for a switch it goes to the window's error line.
   */
  const editTrack = useCallback(
    async (path: string, trackId: number, change: TrackChange_Deserialize): Promise<string | null> => {
      setError(null);
      const message = await refusalOf(() => commands.editTrack(path, trackId, change), "Changing the track failed");
      const typed = change.flag === "language" || change.flag === "name";
      if (message !== null && !typed) setError(message);
      return message;
    },
    [setError],
  );

  /** Moves a kept track one place within its kind; a failure goes to the window's error line. */
  const moveTrack = useCallback(async (path: string, trackId: number, direction: MoveDirection) => {
    await run(() => commands.moveTrack(path, trackId, direction), "Moving the track failed");
  }, [run]);

  /** Drops the user's changes to a track, or to the whole file (`trackId` null). */
  const revertEdits = useCallback(async (path: string, trackId: number | null) => {
    await run(() => commands.revertEdits(path, trackId), "Reverting the changes failed");
  }, [run]);

  /**
   * Plays `path` with its subtitle track `trackId` in mpv (D64) and the audio track
   * `audioTrackId` (D100; null: the file's default); a failure goes to the error line.
   */
  const playWithSubtitle = useCallback(async (path: string, trackId: number, audioTrackId: number | null = null) => {
    await run(() => commands.playWithSubtitle({ path, trackId, audioTrackId }), "mpv could not be started");
  }, [run]);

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
  }, [setError]);

  /**
   * Adds the subtitle tracks of a bulk editor row without HI as tracks (D66, D164): one job each,
   * as at a single track; one note says in how many episodes they run and what was left out.
   */
  const addWithoutHi = useCallback(async (plan: NoHiPlan) => {
    setError(null);
    const refused: NoHiRefusal[] = [];
    for (const target of plan.targets) {
      const reason = await refusalOf(
        () => commands.extractSubtitle(target.path, target.trackId, "addNoHi", null),
        "Adding the subtitle failed",
      );
      if (reason !== null) refused.push({ target, reason });
    }
    const note = noHiText(plan, refused);
    showToast(note.text, note.warning ? "warning" : "info");
  }, [setError]);

  /** Syncs an added subtitle to an audio track (D68); resolves to the job id, or null on failure. */
  const syncSubtitle = useCallback(
    async (path: string, trackId: number, audioTrackId: number, engine: string): Promise<number | null> => {
      const result = await run(
        () => commands.syncSubtitle({ path, trackId, audioTrackId, engine }),
        "The sync could not start",
      );
      return result.status === "ok" ? result.data : null;
    },
    [run],
  );

  /** Drops the user's changes to several files as one step of the history (D63). */
  const revertAllEdits = useCallback(async (paths: string[]) => {
    const result = await run(() => commands.revertAllEdits(paths), "Reverting the changes failed");
    if (result.status === "ok" && result.data.skipped.length > 0) {
      showToast(shortMessage((join) => describeLeftOut(result.data.skipped, join)), "warning");
    }
  }, [run]);

  /**
   * Undoes or redoes the last change (D63), with a message; resolves to the files it changed, so
   * the window can show the first one, or `null` when nothing happened.
   */
  const stepHistory = useCallback(async (action: HistoryAction): Promise<string[] | null> => {
    const result = await (action === "undo"
      ? run(() => commands.undoChange(), "Undo failed")
      : run(() => commands.redoChange(), "Redo failed"));
    if (result.status === "error") return null;
    showToast(shortMessage((join) => describeStepped(result.data, action, join)), result.data.skipped.length > 0 ? "warning" : "info");
    return result.data.paths;
  }, [run]);

  /**
   * Several changes to tracks of several files as one step of the history (D128), from the bulk
   * editor; the new proposals arrive with `LibraryChanged`. A toast says what was changed (`text`,
   * D157); files left out make it a warning that names them.
   */
  const editTracks = useCallback(async (edits: TrackEdit_Deserialize[], text: string) => {
    if (edits.length === 0) return;
    const result = await run(() => commands.editTracks(edits), "Changing the tracks failed");
    if (result.status === "error") return;
    if (result.data.skipped.length === 0) showToast(text, "info");
    else showToast(shortMessage((join) => `${text}. ${describeLeftOut(result.data.skipped, join)}`), "warning");
  }, [run]);

  /** Applies the changes to `source` (`changes` of them) to `targets` with the same tracks (D62). */
  const applyEdits = useCallback(async (source: string, targets: string[], changes: number) => {
    const result = await run(() => commands.applyEdits(source, targets), "Applying the changes failed");
    if (result.status === "error") return;
    showToast(shortMessage((join) => describeApplied(result.data, changes, join)), result.data.skipped.length > 0 ? "warning" : "info");
  }, [run]);

  /** Adds subtitle files to the listed file `path` (D34): from the dialog or dragged from the sidebar (D43). */
  const addSubtitleFiles = useCallback(async (path: string, files: string[]) => {
    if (files.length === 0) return;
    const result = await run(() => commands.addSubtitles(path, files), "Adding the subtitles failed");
    if (result.status === "error") return;
    showToast(shortMessage((join) => describeSubtitlesAdded(result.data, join)), result.data.failed.length > 0 ? "warning" : "info");
  }, [run]);

  /** Subtitle files chosen in the system dialog; null when cancelled or it failed. */
  const pickSubtitleFiles = useCallback(
    () =>
      choose({
        multiple: true,
        directory: false,
        title: "Add subtitles",
        filters: [{ name: "Subtitles", extensions: [...SUBTITLE_EXTENSIONS] }],
      }),
    [choose],
  );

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
    // One that fails takes its files into the message; the others go on.
    const add = async (files: string[], call: () => Promise<Outcome<AddSubtitlesResult>>) => {
      const result = await outcomeOf(call, "Adding failed");
      results.push(
        result.status === "ok"
          ? result.data
          : { added: 0, failed: files.map((path) => ({ path, reason: result.error.message })) },
      );
    };
    if (loose.length > 0) await add(loose, () => commands.addLooseSubtitles(loose));
    for (const group of groups) await add(group.files, () => commands.addSubtitles(group.path, group.files));
    const merged = mergeAdded(results);
    showToast(shortMessage((join) => describeSubtitlesAdded(merged, join)), merged.failed.length > 0 ? "warning" : "info");
  }, [setError]);

  /** Takes an added subtitle away; Muxo's copy goes, the file on disk stays. */
  const removeSubtitle = useCallback(async (path: string, trackId: number) => {
    await run(() => commands.removeSubtitle(path, trackId), "Removing the subtitle failed");
  }, [run]);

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
  }, [setError]);

  /** Shows the file the processing saved for a subtitle without a video (D116). */
  const revealLooseSaved = useCallback(async (path: string) => {
    await run(() => commands.revealLooseSaved(path), "Showing the file failed");
  }, [run]);

  /** Puts the added subtitle back as it was added (D103), after HI removal or a sync that did not fit. */
  const restoreSubtitle = useCallback(async (path: string, trackId: number) => {
    const result = await run(() => commands.restoreSubtitle(path, trackId), "Restoring the subtitle failed");
    if (result.status === "ok") showToast(describeRestored(1), "info");
  }, [run]);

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
  }, [setError]);

  const revealFile = useCallback(async (path: string) => {
    await run(() => commands.revealFile(path), "The file manager could not be opened");
  }, [run]);

  /** Opens the folder of Muxo's working copies of a file's added subtitles (D96). */
  const openWorkingFolder = useCallback(async (path: string) => {
    await run(() => commands.openWorkingFolder(path), "The file manager could not be opened");
  }, [run]);

  /** The user acted on the notice of new channel counts and subtitle codecs without a name (D46). */
  const dismissNewUnnamed = useCallback(() => {
    void refusalOf(() => commands.dismissNewUnnamed(), "The notice could not be closed").then((message) => {
      if (message !== null) setError(message);
    });
  }, [setError]);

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
function describeLeftOut(skipped: { path: string; reason: string }[], join: ListJoin): string {
  return `Left out: ${join(skipped.map((s) => `${fileName(s.path)} (${s.reason})`))}`;
}
