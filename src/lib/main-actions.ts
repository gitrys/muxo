import { type FileActions } from "@/components/file-details";
import { type FileMenuActions } from "@/components/file-list-menu";
import { useJobs } from "@/hooks/use-jobs";
import { findGroup, groupFilesOf } from "@/lib/group-view";
import { useLibrary } from "@/hooks/use-library";
import { useSubtitleBatch } from "@/hooks/use-subtitle-batch";
import { useRemux } from "@/hooks/use-remux";
import { useWork } from "@/hooks/use-work";
import { useTmdb } from "@/hooks/use-tmdb";
import type { HistoryAction } from "@/lib/history";
import type { DropPlan } from "@/lib/drop-plan";
import { TMDB_KEY, toolCard } from "@/lib/navigation";
import { findSeason } from "@/lib/season-subtitles";
import { rowKey } from "@/lib/subtitle-batch";
import { messageOf } from "@/lib/backend";
import { showToast } from "@/lib/toasts";
import type { MainSelection } from "@/hooks/use-main-selection";
import type { MainDialogsState } from "@/hooks/use-main-dialogs";
import type { Navigation } from "@/hooks/use-navigation";

/** What to search on the tab Online subtitles (D71). */
export type OnlineSearch = { kind: "file"; path: string } | { kind: "season"; id: string };

/**
 * What the file list, its menu and the details of a file do (D43, D52): each sends an intent to the
 * backend, opens a dialog or follows a link.
 */
export function mainActions({
  library,
  remux,
  jobs,
  tmdb,
  work,
  subtitleBatch,
  main,
  dialogs,
  nav,
  shownGroup,
  confirmRemoval,
  onSearchOnline,
}: {
  library: ReturnType<typeof useLibrary>;
  remux: ReturnType<typeof useRemux>;
  jobs: ReturnType<typeof useJobs>;
  tmdb: ReturnType<typeof useTmdb>;
  work: ReturnType<typeof useWork>;
  subtitleBatch: ReturnType<typeof useSubtitleBatch>;
  main: MainSelection;
  dialogs: MainDialogsState;
  nav: Navigation;
  /** The series or season shown, if one is. */
  shownGroup: ReturnType<typeof findGroup>;
  /** Removing asks first (Settings › Appearance, D118). */
  confirmRemoval: boolean;
  onSearchOnline: (search: OnlineSearch) => void;
}) {
  const { files, addPaths } = library;
  const { showAdded } = main;
  const { jump, fromFile } = nav;
  // A drop from the folder sidebar (D43): videos and folders into the list, subtitles to the file.
  const applyDrop = (plan: DropPlan) => {
    if (plan.addPaths.length > 0) void addPaths(plan.addPaths).then(showAdded);
    if (plan.subtitlesTo !== null) void library.addSubtitleFiles(plan.subtitlesTo, plan.subtitles);
    if (plan.toSeason !== null) openSeasonAdd(plan.toSeason.id, plan.toSeason.subtitles);
  };

  function openSeasonAdd(seasonId: string, subtitles: string[]) {
    const season = findSeason(files, seasonId, (f) => work.locked(f.path));
    if (season !== null && subtitles.length > 0) dialogs.setSeasonAdd({ season, subtitles });
  }

  /** Files out of the list from the menu or a button, after the question while it is on (D118). */
  const askRemoveFiles = (paths: string[]) =>
    confirmRemoval ? dialogs.setRemoveFilesFor(paths) : void library.removeFiles(paths);
  const fileActions: FileActions = {
    drop: applyDrop,
    remux: (path) => void remux.remux([path]),
    // The command needs the output folder like the remux, so it asks for one first.
    showRemuxCommand: (path) =>
      void remux.ensureOutputDir(path).then((ready) => {
        if (ready) dialogs.setCommandFor(path);
      }),
    quickEdit: (path) => void remux.quickEdit([path]),
    cancelJob: (id) => void jobs.cancelJob(id),
    retryJob: (id) => void jobs.retryJob(id),
    revealRemuxed: (path) => void remux.revealRemuxed(path),
    // From the dialog "Original language" (`dialog`: its files): back opens it again (D80).
    openTmdbSettings: (dialog) =>
      jump(
        { tab: "settings", page: "tmdb", anchor: TMDB_KEY },
        dialog === undefined ? undefined : fromFile(dialog[0] ?? null, null, { kind: "language", paths: dialog }),
      ),
    openSetting: (page, anchor, from) =>
      jump({ tab: "settings", page, anchor }, fromFile(from.path, { trackId: from.trackId, openRow: true }, null)),
    openTool: (tool, from) =>
      jump(
        { tab: "main", view: "tools", anchor: toolCard(tool) },
        fromFile(from.path, { trackId: from.trackId, openRow: true }, null),
      ),
    setOriginal: library.setOriginalLanguage,
    setSeriesOriginal: library.setSeriesOriginalLanguage,
    editTrack: library.editTrack,
    moveTrack: (path, trackId, direction) => void library.moveTrack(path, trackId, direction),
    revertEdits: (path, trackId) => void library.revertEdits(path, trackId),
    applyEditsToOthers: dialogs.setApplyFrom,
    stepHistory: (action) => void stepHistory(action),
    play: (path, trackId, audioTrackId) => void library.playWithSubtitle(path, trackId, audioTrackId),
    extract: (path, trackId, mode) => void library.extractSubtitle(path, trackId, mode),
    sync: (path, trackId) => dialogs.setSyncFor({ path, trackId }),
    openWorkingFolder: (path) => void library.openWorkingFolder(path),
    reanalyze: (path) => void library.reanalyzeFiles([path]),
    reveal: (path) => void library.revealFile(path),
    remove: (path) => askRemoveFiles([path]),
    addSubtitles: (path) => void library.addSubtitles(path),
    removeSubtitle: (path, trackId) => void library.removeSubtitle(path, trackId),
    restoreSubtitle: (path, trackId) => void library.restoreSubtitle(path, trackId),
    // The editor of that row; "Back to Main" leads here again (UI audit P8).
    editSubtitle: (path, trackId) => {
      subtitleBatch.setEditing(rowKey(path, trackId));
      jump({ tab: "subtitles" });
    },
  };

  // The right-click menu of the file list (D52): the same commands as the buttons in the details.
  const fileMenuActions: FileMenuActions = {
    remux: (paths) => void remux.remux(paths),
    quickEdit: dialogs.setQuickEditFor,
    reanalyze: (paths) => void library.reanalyzeFiles(paths),
    // One step of the history for all of them (D63).
    revert: (paths) => void library.revertAllEdits(paths),
    remove: askRemoveFiles,
    originalLanguage: dialogs.setLanguageFor,
    confirmTmdb: (paths) => void tmdb.confirm(paths).catch((e: unknown) => showToast(messageOf(e), "warning")),
    reveal: fileActions.reveal,
    addSubtitle: fileActions.addSubtitles,
    // A link, not a tab chosen by hand: back leads to the file list again (D80 addendum).
    searchOnline: (path) => {
      onSearchOnline({ kind: "file", path });
      jump({ tab: "online" });
    },
    addSubtitlesToSeason: (seasonId) =>
      void library.pickSubtitleFiles().then((picked) => picked !== null && openSeasonAdd(seasonId, picked)),
    searchSeasonOnline: (seasonId) => {
      onSearchOnline({ kind: "season", id: seasonId });
      jump({ tab: "online" });
    },
  };

  // Undo and redo across all files (D63): afterwards the (first) file it changed is shown, so the
  // change is seen where it happened.
  async function stepHistory(action: HistoryAction) {
    const paths = await library.stepHistory(action);
    const shown = paths?.find((path) => files.some((f) => f.path === path));
    // Inside a shown series or season the change is seen in its episode card (D126).
    const inGroup = shownGroup !== null && shown !== undefined && groupFilesOf(shownGroup).some((f) => f.path === shown);
    if (shown !== undefined && !inGroup) main.changeSelection(shown, { ids: new Set(), anchor: shown });
  }

  return { applyDrop, askRemoveFiles, fileActions, fileMenuActions, stepHistory };
}
