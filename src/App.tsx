import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CircleAlert, FolderPlus, LoaderCircle, TriangleAlert, Wrench } from "lucide-react";
import { APP_VERSION, commands, type LibraryFile_Serialize, type RestoreNotice } from "@/bindings";
import { FileListAside } from "@/components/file-list-aside";
import { APP_PANEL_ID, AppTabs, tabId, type AppTab } from "@/components/app-tabs";
import { CopyButton } from "@/components/copy-button";
import { AppDragPreview } from "@/components/app-drag-preview";
import { FileDetails, SelectionDetails, type FileActions } from "@/components/file-details";
import { FileList } from "@/components/file-list";
import { QuickEditDialog, RemoveFilesDialog, type FileMenuActions } from "@/components/file-list-menu";
import { ApplyEditsDialog } from "@/components/apply-edits-dialog";
import { RemuxCommandDialog } from "@/components/remux-command-dialog";
import { SeasonSubtitlesDialog } from "@/components/season-subtitles-dialog";
import { SyncDialog } from "@/components/sync-dialog";
import { OriginalLanguageDialog } from "@/components/original-language-dialog";
import { OnlineSubtitlesTab, type OnlineRequest } from "@/components/online-subtitles/online-subtitles-tab";
import { AudioSyncTab } from "@/components/audio-sync/audio-sync-tab";
import { FolderRail } from "@/components/folder-sidebar/folder-rail";
import { FolderSidebar, type SidebarTargets } from "@/components/folder-sidebar/folder-sidebar";
import { PowerCountdown } from "@/components/power-countdown";
import { ActivityCenter } from "@/components/activity-center";
import { RemuxBar } from "@/components/remux-status";
import { RestoreNoticeDialog } from "@/components/restore-notice-dialog";
import { SettingsView, type SettingsPage } from "@/components/settings/settings-view";
import { Toaster } from "@/components/toaster";
import { OnTopToggle } from "@/components/on-top-toggle";
import { ServerMenu } from "@/components/server-menu";
import { ThemeToggle } from "@/components/theme-toggle";
import { ToolsPanel } from "@/components/tools-panel";
import { Button } from "@/components/ui/button";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useFolderSidebar } from "@/hooks/use-folder-sidebar";
import { useJobs } from "@/hooks/use-jobs";
import { useLastWrite } from "@/hooks/use-last-write";
import { GroupView } from "@/components/group-view";
import { sevenZipUsable } from "@/lib/subdl";
import { findGroup, groupFilesOf, groupTitle, readyIn } from "@/lib/group-view";
import type { RemuxScope } from "@/lib/remux-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useHistoryKeys } from "@/hooks/use-history-keys";
import { useSubtitleSynced } from "@/hooks/use-subtitle-synced";
import { useSubtitleBatch } from "@/hooks/use-subtitle-batch";
import { SubtitlesView } from "@/components/subtitles/subtitles-view";
import { AssignSubtitlesDialog } from "@/components/subtitles/assign-subtitles-dialog";
import { useNoPageSelectAll } from "@/hooks/use-no-page-select-all";
import { openReleasePage, useAppUpdateAtStart } from "@/hooks/use-app-update";
import { useActivityCenter } from "@/hooks/use-activity-center";
import { useJobFailed } from "@/hooks/use-job-failed";
import { useNotice } from "@/hooks/use-notice";
import { usePower } from "@/hooks/use-power";
import { useRecheckAfterInstall } from "@/hooks/use-recheck-after-install";
import { useRemux } from "@/hooks/use-remux";
import { useWork } from "@/hooks/use-work";
import { useRules } from "@/hooks/use-rules";
import { useAppearance } from "@/hooks/use-appearance";
import { useServers } from "@/hooks/use-servers";
import { useZoomInput } from "@/hooks/use-zoom-input";
import { ZoomIndicator } from "@/components/zoom-indicator";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import type { HistoryAction } from "@/lib/history";
import type { DropPlan } from "@/lib/drop-plan";
import type { FileFilter } from "@/lib/file-filter";
import { profileLanguages } from "@/lib/language-dialog";
import type { TrackReveal } from "@/lib/linked";
import {
  EMPTY_HISTORY,
  HI_RULES,
  jumped,
  lastPlace,
  PAGE_HEAD,
  placeHere,
  placeName,
  SERVER_LIST,
  JIMAKU_KEY, OPENSUBTITLES_KEY, SUBDL_KEY, SUBSOURCE_KEY,
  SYNC_SETTINGS,
  TMDB_KEY,
  placeForTrack,
  toolCard,
  wentBack,
  wentForward,
  type NavHistory,
  type OpenDialog,
  type Place,
} from "@/lib/navigation";
import { useMouseHistory } from "@/hooks/use-mouse-history";
import { useNoBrowserMenu } from "@/hooks/use-no-browser-menu";
import { RULE_PAGES } from "@/lib/rule-draft";
import { newUnnamedText } from "@/lib/seen-values";
import { analysisStoppedNotice, footerView, tmdbStoppedNotice } from "@/lib/activity";
import {
  type CenterAction,
  type CenterEntry,
  centerCounts,
  finishedTodayEntries,
  needsYouEntries,
  runningEntries,
  systemStrip,
} from "@/lib/activity-center";
import { EMPTY_SELECTION, forgetRemoved, removedPaths, type MultiSelection } from "@/lib/selection";
import { findSeason, type Season } from "@/lib/season-subtitles";
import { sidebarStatus } from "@/lib/sidebar-status";
import { batchRows, latestJobs, rowKey } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";
import { messageOf, unwrap } from "@/lib/backend";
import { showToast } from "@/lib/toasts";

/**
 * Main window with its tabs (D26): Main has the file list (added by dialog or drop, kept across
 * restarts) and the track table, Settings the rules, full width. The bar at the bottom shows the
 * jobs on every tab but Settings (D125 addendum).
 */
export default function App() {
  const library = useLibrary();
  const folders = useFolderSidebar();
  useNoPageSelectAll();
  const appUpdate = useAppUpdateAtStart();
  const { files, error, addPaths } = library;
  const [tab, setTab] = useState<AppTab>("main");
  /** "Search subtitles online" from the file list (D71): the file, counted so a repeat counts too. */
  const [onlineRequest, setOnlineRequest] = useState<OnlineRequest | null>(null);
  /** Files dropped on the Audio sync tab (D142), counted so a repeat counts too. */
  const [audioDrop, setAudioDrop] = useState<{ paths: string[]; seq: number } | null>(null);
  const [view, setView] = useState<"files" | "tools">("files");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  // A series or season shown on the right instead of one file (D126).
  const [selectedGroup, setSelectedGroup] = useState<string | null>(null);
  // The bulk editor instead of the episodes (D128), the default for a series or season (D128
  // addendum); the choice stays while Muxo runs, also when another season is opened.
  const [bulkEdit, setBulkEdit] = useState(true);
  const [selection, setSelection] = useState<MultiSelection>(EMPTY_SELECTION);
  // The links followed, to go back and forward through (D54 addendum, D80), and the track to show
  // again once back.
  const [history, setHistory] = useState<NavHistory>(EMPTY_HISTORY);
  const [reveal, setReveal] = useState<{ path: string; track: TrackReveal } | null>(null);
  const clearReveal = useCallback(() => setReveal(null), []);
  // Mounts the series or season view anew when "Show in Main" shows a track in it (UI audit P8).
  const [groupMount, setGroupMount] = useState(0);
  /** A tab chosen by the user (or a drop): the way back of a link no longer applies. */
  const showTab = useCallback((next: AppTab) => {
    setHistory(EMPTY_HISTORY);
    setTab(next);
  }, []);
  // Files that left the list leave the current file and the selection, in the state itself, not
  // only when shown: else they came back selected when added again, and an add did not show the
  // first new file because something still counted as selected (ta_01, D35).
  const [listedFiles, setListedFiles] = useState(files);
  if (listedFiles !== files) {
    setListedFiles(files);
    const kept = forgetRemoved(selectedPath, selection, removedPaths(listedFiles, files));
    if (kept.current !== selectedPath) setSelectedPath(kept.current);
    if (kept.selection !== selection) setSelection(kept.selection);
    if (selectedGroup !== null && findGroup(files, selectedGroup) === null) setSelectedGroup(null);
  }
  // Whether the detail pane is empty now, read after an add (ta_01).
  const nothingSelected = useRef(true);
  useEffect(() => {
    nothingSelected.current = selectedPath === null && selection.ids.size === 0 && selectedGroup === null;
  }, [selectedPath, selection, selectedGroup]);
  // After adding, the first new file is shown, unless the user already looks at one (ta_01).
  const showAdded = useCallback((first: string | null) => {
    if (first === null || !nothingSelected.current) return;
    setView("files");
    setSelectedPath(first);
    setSelection({ ids: new Set(), anchor: first });
  }, []);
  // After a restore of the database (D192): what to set up again, asked once at the start.
  const [restoreNotice, setRestoreNotice] = useState<RestoreNotice | null>(null);
  useEffect(() => {
    unwrap(() => commands.restoreNotice(), "What the restore left to set up could not be read")
      .then((notice) => {
        if (notice === null) return;
        if (notice.failed === null && notice.gaps.length === 0 && !notice.keysWaiting) {
          showToast("Database restored from the backup; nothing is left to set up.");
          return;
        }
        setRestoreNotice(notice);
      })
      .catch((e: unknown) => showToast(messageOf(e), "warning"));
  }, []);
  // The Subtitles tab (D74): what is ticked there, and the subtitle files waiting to be assigned.
  const subtitleBatch = useSubtitleBatch();
  const [assigning, setAssigning] = useState<string[] | null>(null);
  const { subtitleFilesIn } = subtitleBatch;
  // The rows of the Subtitles tab, for the way there from the bulk editor (UI audit P8).
  const subtitleRowKeys = useMemo(() => new Set(batchRows(files).map((r) => r.key)), [files]);
  const tabRef = useRef(tab);
  useEffect(() => {
    tabRef.current = tab;
  }, [tab]);
  // Dropped files are shown where they land: in the file list of Main; on the Subtitles tab
  // subtitle files and folders of them go to the dialog that assigns them to videos; on the Audio
  // sync tab they fill its next slot (D142).
  const addDropped = useCallback(
    (paths: string[]) => {
      if (tabRef.current === "audio") {
        setAudioDrop((before) => ({ paths, seq: (before?.seq ?? 0) + 1 }));
        return;
      }
      if (tabRef.current === "subtitles") {
        void subtitleFilesIn(paths).then((found) => found !== null && found.length > 0 && setAssigning(found));
        return;
      }
      showTab("main");
      void addPaths(paths).then(showAdded);
    },
    [addPaths, showAdded, showTab, subtitleFilesIn],
  );
  const drop = useFileDrop(addDropped);
  const tools = useTools();
  const jobs = useJobs();
  // Where the files stand with remux and Quick-Edit, as the backend decides it (D83).
  const work = useWork();
  // The PC's power around jobs (D133, D134): the countdown dialog and the note in the footer.
  const power = usePower();
  useRecheckAfterInstall(jobs.jobs, tools.check);
  const rules = useRules();
  const tmdb = useTmdb();
  // The quick choices of the original-language dialog: the saved profiles' languages (D48).
  const quickLanguages = useMemo(() => profileLanguages(rules.saved), [rules.saved]);
  // An added subtitle is not removed in Main while a sync or HI removal of it runs (D68 addendum).
  const subtitleJobs = useMemo(() => latestJobs(jobs.jobs), [jobs.jobs]);
  const appearance = useAppearance();
  const zoomIndicator = useZoomInput(appearance.changeZoom);
  const servers = useServers();
  // Kept here, so the chosen settings page stays when the tab changes.
  const [settingsPage, setSettingsPage] = useState<SettingsPage>("profiles");
  // A section of Settings to scroll to once shown, e.g. from a notice (D46); a card of the Tools
  // view likewise (D80).
  const [settingsAnchor, setSettingsAnchor] = useState<string | null>(null);
  const [toolsAnchor, setToolsAnchor] = useState<string | null>(null);

  const selected = files.find((file) => file.path === selectedPath) ?? null;
  // Without the job system (jobs.error) the analysis runs on a thread and cannot be watched.
  const analysing = work.view.analysing || jobs.error !== null;
  const remux = useRemux();
  const lastWrite = useLastWrite(work.view);
  // The activity center in the bottom bar (D193): what ended shows there, not as a toast.
  const center = useActivityCenter();
  // Syncing an added subtitle (D68): the dialog's subject; "Play" on its entry in the center.
  const [syncFor, setSyncFor] = useState<{ path: string; trackId: number } | null>(null);
  // The file whose mkvmerge command is shown (dry run, D90).
  const [commandFor, setCommandFor] = useState<string | null>(null);
  const synced = useSubtitleSynced();
  const syncFile = syncFor === null ? null : (files.find((f) => f.path === syncFor.path) ?? null);
  const syncTrack =
    syncFile?.status.status === "ready" && syncFor !== null
      ? (syncFile.status.tracks.find((t) => t.id === syncFor.trackId) ?? null)
      : null;
  // Done files are hidden by default, as in the old app (Inventar 1.4); not kept across starts.
  const [showDone, setShowDone] = useState(false);
  // The quick filter of the file list (D41).
  const [fileFilter, setFileFilter] = useState<FileFilter>("all");
  // Marks in the folder sidebar: in the list, done, already added (D55).
  const entryStatuses = useMemo(() => sidebarStatus(library.addedSubtitles, work, files), [library.addedSubtitles, work, files]);
  const isLocked = (file: LibraryFile_Serialize) => work.locked(file.path);
  const shownGroup = view === "files" && selectedGroup !== null ? findGroup(files, selectedGroup) : null;
  // What the remux button takes: the selected files, else the shown series or season (D126), else
  // every file the backend calls ready.
  const remuxSelected = selection.ids.size > 1;
  const groupReady = remuxSelected || shownGroup === null ? null : readyIn(shownGroup, work.view.ready);
  const remuxCount = remuxSelected ? selection.ids.size : (groupReady?.length ?? work.view.ready.length);
  const remuxScope: RemuxScope = remuxSelected
    ? "selected"
    : shownGroup !== null
      ? shownGroup.kind
      : selected !== null && view === "files"
        ? "all"
        : "ready";
  // A drop from the folder sidebar (D43): videos and folders into the list, subtitles to the file.
  const applyDrop = (plan: DropPlan) => {
    if (plan.addPaths.length > 0) void addPaths(plan.addPaths).then(showAdded);
    if (plan.subtitlesTo !== null) void library.addSubtitleFiles(plan.subtitlesTo, plan.subtitles);
    if (plan.toSeason !== null) openSeasonAdd(plan.toSeason.id, plan.toSeason.subtitles);
  };
  // Subtitles for the episodes of a season, assigned in a dialog (D60).
  const [seasonAdd, setSeasonAdd] = useState<{ season: Season; subtitles: string[] } | null>(null);
  function openSeasonAdd(seasonId: string, subtitles: string[]) {
    const season = findSeason(files, seasonId, (f) => isLocked(f));
    if (season !== null && subtitles.length > 0) setSeasonAdd({ season, subtitles });
  }
  // The file whose changes go to files with the same tracks (D62); null while its dialog is closed.
  const [applyFrom, setApplyFrom] = useState<string | null>(null);
  const applySource = applyFrom === null ? null : (files.find((f) => f.path === applyFrom) ?? null);
  // The folder sidebar adds without dragging (D44): menu, Enter, Alt+Enter, "Add this folder".
  const sidebarTargets: SidebarTargets = {
    files: files.map((f) => ({ path: f.path, name: f.name, locked: isLocked(f) })),
    openFile: view === "files" && !remuxSelected && selected !== null ? selected.path : null,
    addToList: (paths) => void addPaths(paths).then(showAdded),
    addSubtitles: (file, subtitles) => void library.addSubtitleFiles(file, subtitles),
    status: entryStatuses,
  };
  // Removing asks first unless switched off (Settings › Appearance, D118).
  const confirmRemoval = appearance.appearance?.confirmRemoval ?? true;
  // The files whose removal from the list waits to be confirmed (D118); null while not asking.
  const [removeFilesFor, setRemoveFilesFor] = useState<string[] | null>(null);
  const removeFiles = removeFilesFor === null ? [] : files.filter((f) => removeFilesFor.includes(f.path));
  /** Files out of the list from the menu or a button, after the question while it is on (D118). */
  const askRemoveFiles = (paths: string[]) =>
    confirmRemoval ? setRemoveFilesFor(paths) : void library.removeFiles(paths);
  const fileActions: FileActions = {
    drop: applyDrop,
    remux: (path) => void remux.remux([path]),
    // The command needs the output folder like the remux, so it asks for one first.
    showRemuxCommand: (path) =>
      void remux.ensureOutputDir(path).then((ready) => {
        if (ready) setCommandFor(path);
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
    applyEditsToOthers: setApplyFrom,
    stepHistory: (action) => void stepHistory(action),
    play: (path, trackId, audioTrackId) => void library.playWithSubtitle(path, trackId, audioTrackId),
    extract: (path, trackId, mode) => void library.extractSubtitle(path, trackId, mode),
    sync: (path, trackId) => setSyncFor({ path, trackId }),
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

  // The files the context menu's "Original language…" is for (D52); null while its dialog is closed.
  const [languageFor, setLanguageFor] = useState<string[] | null>(null);
  const languageFiles = languageFor === null ? [] : files.filter((f) => languageFor.includes(f.path));
  // The files "Edit in place" from the menu waits to be confirmed for (D28, D52).
  const [quickEditFor, setQuickEditFor] = useState<string[] | null>(null);
  const quickEditFiles = quickEditFor === null ? [] : files.filter((f) => quickEditFor.includes(f.path));
  // The right-click menu of the file list (D52): the same commands as the buttons in the details.
  const fileMenuActions: FileMenuActions = {
    remux: (paths) => void remux.remux(paths),
    quickEdit: setQuickEditFor,
    reanalyze: (paths) => void library.reanalyzeFiles(paths),
    // One step of the history for all of them (D63).
    revert: (paths) => void library.revertAllEdits(paths),
    remove: askRemoveFiles,
    originalLanguage: setLanguageFor,
    confirmTmdb: (paths) => void tmdb.confirm(paths).catch((e: unknown) => showToast(messageOf(e), "warning")),
    reveal: fileActions.reveal,
    addSubtitle: fileActions.addSubtitles,
    // A link, not a tab chosen by hand: back leads to the file list again (D80 addendum).
    searchOnline: (path) => {
      setOnlineRequest((before) => ({ kind: "file", path, seq: (before?.seq ?? 0) + 1 }));
      jump({ tab: "online" });
    },
    addSubtitlesToSeason: (seasonId) =>
      void library.pickSubtitleFiles().then((picked) => picked !== null && openSeasonAdd(seasonId, picked)),
    searchSeasonOnline: (seasonId) => {
      setOnlineRequest((before) => ({ kind: "season", id: seasonId, seq: (before?.seq ?? 0) + 1 }));
      jump({ tab: "online" });
    },
  };

  function changeSelection(path: string | null, next: MultiSelection) {
    setView("files");
    // Esc or a click into the empty list clear a selection; a shown series or season stays then.
    if (path !== null || next.ids.size > 0) setSelectedGroup(null);
    setSelectedPath(path);
    setSelection(next);
  }

  /** Shows a series or season on the right instead of a file (D126). */
  function showGroup(id: string) {
    setView("files");
    setSelectedGroup(id);
    setSelectedPath(null);
    setSelection(EMPTY_SELECTION);
  }

  // Undo and redo across all files (D63): afterwards the (first) file it changed is shown, so the
  // change is seen where it happened.
  const { stepHistory: stepLibraryHistory } = library;
  async function stepHistory(action: HistoryAction) {
    const paths = await stepLibraryHistory(action);
    const shown = paths?.find((path) => files.some((f) => f.path === path));
    // Inside a shown series or season the change is seen in its episode card (D126).
    const inGroup = shownGroup !== null && shown !== undefined && groupFilesOf(shownGroup).some((f) => f.path === shown);
    if (shown !== undefined && !inGroup) changeSelection(shown, { ids: new Set(), anchor: shown });
  }
  useHistoryKeys(tab === "main", (action) => void stepHistory(action));

  // Jumps by a link and the way back and forward (D54 addendum, D80).
  /** Where the user is now, as a place to come back to. */
  function currentPlace(): Place {
    return placeHere(tab, view, settingsPage, selectedPath, selectedGroup);
  }

  /**
   * The file in Main (with a track to show again, a dialog to open again) as a place; by default
   * inside the series or season shown now, so the way back leads there again (D126).
   */
  function fromFile(
    path: string | null,
    track: TrackReveal | null,
    dialog: OpenDialog | null,
    group: string | null = selectedGroup,
  ): Place {
    return { tab: "main", view: "files", path, track, dialog, group };
  }

  /** Shows a place; a file no longer listed leaves Main as it is, a dialog of it stays closed. */
  function goTo(place: Place) {
    if (place.tab === "settings") {
      setSettingsPage(place.page);
      setSettingsAnchor(place.anchor);
      setTab("settings");
      return;
    }
    // These tabs keep their own state; showing them is enough.
    if (place.tab === "subtitles" || place.tab === "online" || place.tab === "audio") {
      setTab(place.tab);
      return;
    }
    setTab("main");
    if (place.view === "tools") {
      setView("tools");
      setToolsAnchor(place.anchor);
      return;
    }
    setView("files");
    const listed = (path: string) => files.some((f) => f.path === path);
    if (place.group !== null && findGroup(files, place.group) !== null) {
      showGroup(place.group);
      // A track of one of its episodes: that episode open, in the episodes, not the bulk editor.
      if (place.path !== null && place.track !== null && listed(place.path)) {
        setReveal({ path: place.path, track: place.track });
        setBulkEdit(false);
        setGroupMount((n) => n + 1);
      }
    } else if (place.path !== null && listed(place.path)) {
      changeSelection(place.path, { ids: new Set(), anchor: place.path });
      if (place.track !== null) setReveal({ path: place.path, track: place.track });
    }
    const dialog = place.dialog;
    if (dialog?.kind === "language" && dialog.paths.some(listed)) setLanguageFor(dialog.paths.filter(listed));
    if (dialog?.kind === "sync" && listed(dialog.path)) setSyncFor({ path: dialog.path, trackId: dialog.trackId });
  }

  /** Follows a link to `target`; back leads to `from` (by default where the user is now). */
  function jump(target: Place, from: Place = currentPlace()) {
    setHistory((h) => jumped(h, from));
    goTo(target);
  }

  function goBack() {
    const step = wentBack(history, currentPlace());
    if (step === null) return;
    setHistory(step.history);
    goTo(step.to);
  }

  function goForward() {
    const step = wentForward(history, currentPlace());
    if (step === null) return;
    setHistory(step.history);
    goTo(step.to);
  }

  useMouseHistory(goBack, goForward);
  useNoBrowserMenu();
  const backTo = lastPlace(history.back);
  const back =
    backTo === undefined
      ? null
      : {
          name: placeName(
            backTo,
            (path) => {
              const file = files.find((f) => f.path === path);
              return file ? file.title.title || file.name : null;
            },
            (id) => {
              const group = findGroup(files, id);
              return group === null ? null : groupTitle(group);
            },
          ),
          onBack: goBack,
        };

  // Notices instead of banners, so nothing above the list moves (D38). Each goes by itself once
  // its reason is gone; closed by hand, it comes back only with a new occurrence.
  // Channel counts and subtitle codecs an analysis found for the first time without a name (D46):
  // "Add names" opens the table they belong in; the boxes there list every one seen.
  const newUnnamedNotice = newUnnamedText(library.newUnnamed);
  const unnamedChannelsFirst = library.newUnnamed.some((v) => v.kind === "channels");
  useNotice(
    newUnnamedNotice === null
      ? null
      : {
          key: `unnamed-${library.newUnnamed.map((v) => `${v.kind}:${v.value}`).join(",")}`,
          text: newUnnamedNotice,
          tone: "info",
          action: {
            label: "Add names",
            run: () => {
              jump({
                tab: "settings",
                page: unnamedChannelsFirst ? "track-names" : "duplicates",
                anchor: unnamedChannelsFirst ? "channel-names" : "subtitle-formats",
              });
              library.dismissNewUnnamed();
            },
          },
        },
  );
  useNotice(
    tmdb.status?.state === "none" && files.length > 0
      ? {
          key: "tmdb-key",
          text: "Muxo can look up the original language of films and series on TMDB. It needs your own free API key.",
          tone: "info",
          action: { label: "Add a key", run: () => fileActions.openTmdbSettings() },
        }
      : null,
  );
  // Failures also as a toast, besides their card in the center (D193 addendum); successes not.
  const { retryJob: sendRetry } = jobs;
  const retryJob = useCallback((id: number) => void sendRetry(id), [sendRetry]);
  useJobFailed(jobs.loaded ? jobs.jobs : null, files, retryJob);
  useNotice(analysisStoppedNotice(work.view, retryJob));
  useNotice(tmdbStoppedNotice(work.view, retryJob));
  // The card "Show tools" opens the Tools view at (D80).
  const firstMissing = tools.status?.packages.find((pkg) => !pkg.ready && !pkg.optional)?.package ?? null;
  const missingTools = tools.missing.map((pkg) => `${pkg.name} (${pkg.programs.join(", ")})`).join("; ");
  // mpv is a package since D115; while the tools are still being checked, nothing is blocked.
  const mpvMissing =
    tools.status !== null && !tools.status.packages.some((pkg) => pkg.package === "mpv" && pkg.ready);
  useNotice(
    missingTools !== ""
      ? {
          key: `tools-${missingTools}`,
          text: `Missing tools: ${missingTools}. Files cannot be analysed or changed completely without them.`,
          tone: "warning",
          action: {
            label: "Show tools",
            run: () => jump({ tab: "main", view: "tools", anchor: firstMissing ? toolCard(firstMissing) : null }),
          },
        }
      : null,
  );

  // The activity center (D193): derived from what the window already has, nothing stored.
  const centerState = {
    jobs: jobs.jobs,
    view: work.view,
    files,
    tools: tools.status,
    toolUpdates: tools.updates,
    appUpdate,
    quota: center.quota,
  };
  const centerRunning = runningEntries(jobs.jobs);
  const centerNeeds = needsYouEntries(centerState, center.dismissed);
  // "Play" only for syncs started in this window: their audio track is known (D100).
  const centerFinished = finishedTodayEntries(jobs.jobs, files, center.now).map((entry) => ({
    ...entry,
    actions: entry.actions.filter((a) => a.kind !== "playSync" || synced.targets.has(a.job)),
  }));
  const centerStrip = systemStrip(
    centerState,
    {
      tmdb: tmdb.status?.state ?? null,
      subdl: center.subdlKey,
      opensubtitles: center.opensubtitlesKey,
      subsource: center.subsourceKey,
      jimaku: center.jimakuKey,
    },
    (servers.servers ?? []).map((s) => ({ id: s.id, name: s.name, state: servers.stateOf(s.id) })),
  );
  const centerAction = (_entry: CenterEntry, action: CenterAction) => {
    // A way to another place closes the center, so the place is seen.
    const go = (place: Place) => {
      center.setOpen(false);
      jump(place);
    };
    switch (action.kind) {
      case "cancel":
        return void jobs.cancelJob(action.job);
      case "retry":
        return void jobs.retryJob(action.job);
      case "confirmMatch":
        return void tmdb.confirm(action.paths).catch((e: unknown) => showToast(messageOf(e), "warning"));
      case "showFile":
        return go({
          tab: "main",
          view: "files",
          path: action.path,
          track: action.trackId === null ? null : { trackId: action.trackId, openRow: false },
          dialog: null,
          group: null,
        });
      case "showTools":
        return go({ tab: "main", view: "tools", anchor: null });
      case "showSubtitles":
        return go({ tab: "subtitles" });
      case "openOutput":
        return void remux.openOutputDir();
      case "revealSaved":
        return void commands.revealSavedSubtitle(action.job).then((result) => {
          if (result.status === "error") showToast(result.error.message, "warning");
        });
      case "playSync": {
        const target = synced.targets.get(action.job);
        if (target !== undefined) void library.playWithSubtitle(target.path, target.trackId, target.audioTrackId);
        return;
      }
      case "releasePage":
        return void openReleasePage();
      case "copy":
        // The copy button copies by itself.
        return;
    }
  };

  return (
    <div className="relative flex h-screen flex-col">
      {drop.dragging && (
        <div
          className="pointer-events-none absolute inset-2 z-10 flex items-center justify-center rounded-xl border-2 border-dashed border-primary bg-background/85"
          aria-hidden
        >
          <span className="flex items-center gap-2 text-base font-semibold text-primary">
            <FolderPlus className="h-5 w-5" />
            {tab === "subtitles"
              ? "Drop subtitle files or folders to add them to videos"
              : tab === "audio"
                ? "Drop video or audio files to add them"
                : "Drop files or folders to add them"}
          </span>
        </div>
      )}

      {/* relative: the zoom indicator floats centred over the header (D78). */}
      <header className="relative flex min-h-12 items-center gap-3 border-b bg-card px-4">
        <ZoomIndicator {...zoomIndicator} />
        <h1 className="text-base font-bold leading-tight">Muxo</h1>
        {/* From the bindings, so it is there at the first paint and nothing shifts. */}
        <span className="text-xs text-muted-foreground tabular-nums">{APP_VERSION}</span>
        <AppTabs current={tab} settingsChanged={rules.changed} onChange={showTab} />
        <div className="ml-auto flex items-center gap-2 py-2">
          {/* On every tab (G20, D207): elsewhere it opens Main's Tools view, like the notice. */}
          <Button
            size="sm"
            variant="ghost"
            aria-pressed={tab === "main" && view === "tools"}
            onClick={() =>
              tab === "main"
                ? setView(view === "tools" ? "files" : "tools")
                : jump({ tab: "main", view: "tools", anchor: null })
            }
            // The label stays "Tools", so nothing shifts once the check is done; what is missing
            // shows in the icon, here and in the "Missing tools" banner.
            title={tools.missing.length > 0 ? "Tools missing" : undefined}
            className={cn(tab === "main" && view === "tools" && "bg-accent")}
          >
            <ToolsIcon checking={tools.checking && tools.status === null} missing={tools.missing.length > 0} warning={tools.hasWarning} />
            Tools
            {tools.missing.length > 0 && <span className="sr-only">(missing)</span>}
          </Button>
          <ServerMenu
            servers={servers}
            writing={work.view.writing}
            onOpenSettings={() => jump({ tab: "settings", page: "servers", anchor: SERVER_LIST })}
          />
          <OnTopToggle />
          <ThemeToggle appearance={appearance} />
        </div>
      </header>

      {library.warning && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{library.warning}</span>
          <CopyButton text={library.warning} />
        </div>
      )}

      {library.rulesNotice && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <TriangleAlert className="h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span className="select-text">{library.rulesNotice}</span>
          {tab !== "settings" && (
            <Button
              size="sm"
              variant="outline"
              className="ml-auto shrink-0"
              onClick={() =>
                jump({
                  tab: "settings",
                  page: RULE_PAGES.some((p) => p.id === settingsPage) ? settingsPage : RULE_PAGES[0].id,
                  anchor: PAGE_HEAD,
                })
              }
            >
              Show rules
            </Button>
          )}
        </div>
      )}

      {drop.error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{drop.error}</span>
          <CopyButton text={drop.error} />
        </div>
      )}

      {jobs.error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex flex-col gap-0.5">
            <span className="font-semibold">Jobs are unavailable</span>
            <span className="select-text text-muted-foreground">{jobs.error}</span>
          </span>
          <CopyButton text={jobs.error} className="ml-auto" />
        </div>
      )}

      {/* What concerns the file list shows with it, in Main only; the output folder's error also on
          Audio sync, which can choose that folder too. */}
      {(tab === "main" || tab === "audio") && remux.error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{remux.error}</span>
          <CopyButton text={remux.error} />
        </div>
      )}
      {tab === "main" && error && (
        <div
          role="alert"
          className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{error}</span>
          <CopyButton text={error} />
        </div>
      )}

      <div role="tabpanel" id={APP_PANEL_ID} aria-labelledby={tabId(tab)} className="flex min-h-0 flex-1">
        {/* The folder sidebar (D37), folded in to a narrow rail when closed; hidden, not unmounted, in
            Settings, on Online subtitles, which has its own list of files, and on Audio sync (D142). On
            the Subtitles tab its subtitles and folders are dragged into the tab (D74). */}
        {folders.sidebar.open ? (
          <FolderSidebar
            state={folders}
            targets={sidebarTargets}
            hidden={tab === "settings" || tab === "online" || tab === "audio"}
          />
        ) : (
          tab !== "settings" &&
          tab !== "online" &&
          tab !== "audio" && (
            <FolderRail favorites={folders.favorites} onExpand={() => folders.setOpen(true)} onOpenFavorite={folders.openOn} />
          )
        )}
        {/* Hidden, not unmounted, in Settings: the list keeps its scroll position. */}
        <FileListAside hidden={tab !== "main"}>
          <FileList
            files={files}
            current={selectedPath}
            selection={selection}
            onChange={changeSelection}
            onRemove={(paths) => void library.removeFiles(paths)}
            confirmRemoval={confirmRemoval}
            analysing={analysing}
            work={work}
            showDone={showDone}
            onToggleShowDone={() => setShowDone((shown) => !shown)}
            onClearDone={(paths) => void library.clearDone(paths)}
            filter={fileFilter}
            onFilter={setFileFilter}
            onAddFiles={() => void library.addFiles().then(showAdded)}
            onAddFolder={() => void library.addFolder().then(showAdded)}
            onDrop={applyDrop}
            menu={fileMenuActions}
            selectedGroup={shownGroup === null ? null : shownGroup.id}
            onSelectGroup={showGroup}
          />
          {syncFile !== null && syncFor !== null && syncTrack?.external && (
            <SyncDialog
              file={syncFile}
              trackId={syncFor.trackId}
              subtitleName={syncTrack.external.fileName}
              onCancel={() => setSyncFor(null)}
              // Back from the tools or the options opens the dialog again (D80).
              onShowTool={(tool) => {
                const from = fromFile(syncFor.path, { trackId: syncFor.trackId, openRow: true }, { kind: "sync", ...syncFor });
                setSyncFor(null);
                jump({ tab: "main", view: "tools", anchor: toolCard(tool) }, from);
              }}
              onOpenOptions={() => {
                const from = fromFile(syncFor.path, { trackId: syncFor.trackId, openRow: true }, { kind: "sync", ...syncFor });
                setSyncFor(null);
                jump({ tab: "settings", page: "subtitle-files", anchor: SYNC_SETTINGS }, from);
              }}
              onStart={(audioTrackId, engine) => {
                const target = syncFor;
                setSyncFor(null);
                void library.syncSubtitle(target.path, target.trackId, audioTrackId, engine).then((id) => {
                  if (id !== null) synced.remember(id, target.path, target.trackId, audioTrackId);
                });
              }}
            />
          )}
          {commandFor !== null && (
            <RemuxCommandDialog
              path={commandFor}
              name={files.find((f) => f.path === commandFor)?.name ?? commandFor}
              onClose={() => setCommandFor(null)}
            />
          )}
          {applySource !== null && (
            <ApplyEditsDialog
              source={applySource}
              files={files}
              isLocked={(f) => isLocked(f)}
              onCancel={() => setApplyFrom(null)}
              onApply={(targets) => {
                setApplyFrom(null);
                const changes = applySource.status.status === "ready" ? applySource.status.proposal.editCount : 0;
                void library.applyEdits(applySource.path, targets, changes);
              }}
            />
          )}
          {seasonAdd !== null && (
            <SeasonSubtitlesDialog
              season={seasonAdd.season}
              subtitles={seasonAdd.subtitles}
              onCancel={() => setSeasonAdd(null)}
              onAdd={(groups) => {
                setSeasonAdd(null);
                void library.addSubtitlesToEpisodes(groups);
              }}
            />
          )}
          {removeFiles.length > 0 && (
            <RemoveFilesDialog
              files={removeFiles}
              onCancel={() => setRemoveFilesFor(null)}
              onConfirm={() => {
                void library.removeFiles(removeFiles.map((f) => f.path));
                setRemoveFilesFor(null);
              }}
            />
          )}
          {quickEditFiles.length > 0 && (
            <QuickEditDialog
              files={quickEditFiles}
              onCancel={() => setQuickEditFor(null)}
              onConfirm={() => {
                void remux.quickEdit(quickEditFiles.map((f) => f.path));
                setQuickEditFor(null);
              }}
            />
          )}
          {languageFiles.length > 0 && (
            <OriginalLanguageDialog
              open
              onOpenChange={(open) => !open && setLanguageFor(null)}
              target={
                languageFiles.length === 1 && languageFiles[0]
                  ? {
                      kind: "file",
                      file: languageFiles[0],
                      tmdb,
                      quickLanguages,
                      onSetFile: fileActions.setOriginal,
                      onSetSeries: fileActions.setSeriesOriginal,
                      onOpenTmdbSettings: () => fileActions.openTmdbSettings(languageFor ?? []),
                    }
                  : {
                      kind: "files",
                      files: languageFiles,
                      quickLanguages,
                      onSet: (language) => library.setOriginalLanguage(languageFor ?? [], language),
                    }
              }
            />
          )}
        </FileListAside>
        {/* Hidden, not unmounted, outside its tab: the search and its results stay (D71). */}
        <OnlineSubtitlesTab
          active={tab === "online"}
          files={files}
          request={onlineRequest}
          isLocked={isLocked}
          onShowSeason={(group) => jump({ tab: "main", view: "files", path: null, track: null, dialog: null, group })}
          onOpenSettings={(source) =>
            jump(
              source === "openSubtitles"
                ? { tab: "settings", page: "opensubtitles", anchor: OPENSUBTITLES_KEY }
                : source === "subSource"
                  ? { tab: "settings", page: "subsource", anchor: SUBSOURCE_KEY }
                  : source === "jimaku"
                    ? { tab: "settings", page: "jimaku", anchor: JIMAKU_KEY }
                    : { tab: "settings", page: "subdl", anchor: SUBDL_KEY },
            )
          }
          sevenZip={sevenZipUsable(tools.status?.sevenZip ?? null)}
          onShowSevenZip={() => jump({ tab: "main", view: "tools", anchor: toolCard("7zip") })}
          back={tab === "online" ? back : null}
        />
        {/* Hidden, not unmounted, outside its tab: files, measurement and fields stay (D142). */}
        <AudioSyncTab
          active={tab === "audio"}
          jobs={jobs.jobs}
          outputDir={remux.outputDir}
          onChooseOutputDir={remux.chooseOutputDir}
          dropped={audioDrop}
          back={tab === "audio" ? back : null}
        />
        <main
          // `relative`: absolutely placed content (the `sr-only` texts of the track table) is placed
          // and clipped in here; else it took the page as its box and made the whole window scroll.
          // Hidden on the Online subtitles and Audio sync tabs, which show themselves beside it (D71,
          // D142).
          className={cn(
            "relative min-w-0 flex-1",
            tab === "subtitles" ? "flex flex-col overflow-hidden" : "overflow-auto",
            (tab === "online" || tab === "audio") && "hidden",
          )}
          aria-label={
            tab === "settings" ? "Settings" : tab === "subtitles" ? "Subtitles" : view === "tools" ? "Tools" : "File details"
          }
        >
          {/* Hidden, not unmounted, outside its tab (D108 addendum): it is ready on the first visit
              and nothing builds up again on the way back. */}
          <SubtitlesView
            active={tab === "subtitles"}
            files={files}
            loose={library.looseSubtitles}
            jobs={jobs.jobs}
            batch={subtitleBatch}
            isLocked={work.locked}
            playBlocked={mpvMissing ? "mpv was not found (Settings › Tools)" : null}
            confirmRemoval={confirmRemoval}
            error={library.error ?? jobs.retryError}
            back={back}
            // Links out of the tab lead back to it (D80 addendum).
            actions={{
              assign: setAssigning,
              play: (path, trackId, audioTrackId) => void library.playWithSubtitle(path, trackId, audioTrackId),
              // Only shows the track; its row stays closed (unlike the way back from a link).
              // In the series or season Main shows when the file is one of it (UI audit P8).
              showInMain: (path, trackId) =>
                jump(
                  placeForTrack(
                    path,
                    { trackId, openRow: false },
                    shownGroup === null ? null : { id: shownGroup.id, paths: groupFilesOf(shownGroup).map((f) => f.path) },
                  ),
                ),
              openWorkingFolder: (path) => void library.openWorkingFolder(path),
              remove: (subtitles) => void library.removeSubtitles(subtitles),
              revealSaved: (path) => void library.revealLooseSaved(path),
              restore: (subtitles) => void library.restoreSubtitles(subtitles),
              retry: (ids) => void jobs.retryJobs(ids),
              openSettings: () => jump({ tab: "settings", page: "subtitle-files", anchor: PAGE_HEAD }),
              openHiRules: () => jump({ tab: "settings", page: "subtitle-files", anchor: HI_RULES }),
              showMpv: () => jump({ tab: "main", view: "tools", anchor: toolCard("mpv") }),
              showTool: (tool) => jump({ tab: "main", view: "tools", anchor: toolCard(tool) }),
            }}
          />
          {tab === "subtitles" ? null : tab === "settings" ? (
            <SettingsView
              rules={rules}
              tmdb={tmdb}
              tools={tools}
              appearance={appearance}
              servers={servers}
              page={settingsPage}
              onPage={setSettingsPage}
              anchor={settingsAnchor}
              onAnchorShown={() => setSettingsAnchor(null)}
              back={back}
              onShowTool={(tool) => jump({ tab: "main", view: "tools", anchor: toolCard(tool) })}
              onOpenTools={() => jump({ tab: "main", view: "tools", anchor: null })}
            />
          ) : view === "tools" ? (
            <ToolsPanel
              status={tools.status}
              checking={tools.checking}
              error={tools.error}
              onCheck={() => void tools.check()}
              onOpenSettings={() => jump({ tab: "settings", page: "tools", anchor: PAGE_HEAD })}
              anchor={toolsAnchor}
              onAnchorShown={() => setToolsAnchor(null)}
              back={back}
              toolJobs={work.view.toolJobs}
              actionError={jobs.toolError}
              onInstall={(pkg) => void jobs.installTool(pkg)}
              onUpdate={(pkg) => void jobs.updateTool(pkg)}
              updates={tools.updates}
              checkingUpdates={tools.checkingUpdates}
              updateError={tools.updateError}
              onCheckUpdates={() => void tools.checkUpdates()}
              onCancel={(id) => void jobs.cancelJob(id)}
              onRetry={(id) => void jobs.retryJob(id)}
            />
          ) : selection.ids.size > 1 ? (
            <SelectionDetails
              files={files.filter((file) => selection.ids.has(file.path))}
              quickLanguages={quickLanguages}
              onSetOriginal={(language) => library.setOriginalLanguage([...selection.ids], language)}
              onReanalyze={() => void library.reanalyzeFiles([...selection.ids])}
              quickEditCount={[...selection.ids].filter(work.quickEditable).length}
              onQuickEdit={() => void remux.quickEdit([...selection.ids])}
              onRemove={() => askRemoveFiles([...selection.ids])}
              confirmRemoval={confirmRemoval}
              onClear={() => setSelection({ ids: new Set(), anchor: selection.anchor })}
            />
          ) : shownGroup !== null ? (
            <GroupView
              // Each series or season starts with its own open episodes.
              key={`${shownGroup.id}:${groupMount}`}
              group={shownGroup}
              work={work}
              details={{
                tmdb,
                removedCollapsed: appearance.appearance?.removedTracks === "collapsed",
                flagStyle: appearance.appearance?.flagStyle ?? "letters",
                animate: appearance.appearance?.animations ?? true,
                confirmRemoval,
                quickLanguages,
                analysing,
                actions: fileActions,
                history: library.history,
                playBlocked: mpvMissing ? "mpv was not found" : null,
                subtitleJobs,
              }}
              onOpenGroup={showGroup}
              onAddSubtitles={fileMenuActions.addSubtitlesToSeason}
              onSearchOnline={fileMenuActions.searchSeasonOnline}
              fileMenu={{ actions: fileMenuActions, asks: confirmRemoval }}
              onQuickEdit={(paths) => void remux.quickEdit(paths)}
              bulk={bulkEdit}
              onBulkChange={setBulkEdit}
              onEditTracks={(edits, text) => void library.editTracks(edits, text)}
              onAddWithoutHi={(plan) => void library.addWithoutHi(plan)}
              onHiRules={() => jump({ tab: "settings", page: "subtitle-files", anchor: HI_RULES })}
              reveal={reveal !== null && groupFilesOf(shownGroup).some((f) => f.path === reveal.path) ? reveal : null}
              onRevealed={clearReveal}
              added={{
                keys: subtitleRowKeys,
                // Ticked in the table, not in the editor: they are several (UI audit P8).
                open: (keys) => {
                  subtitleBatch.setEditing(null);
                  subtitleBatch.clearSelection();
                  subtitleBatch.setSelectedKeys(keys, true);
                  subtitleBatch.setReveal(keys);
                  jump({ tab: "subtitles" });
                },
              }}
            />
          ) : (
            <FileDetails
              file={selected}
              work={selected === null ? undefined : work.of(selected.path)}
              tmdb={tmdb}
              removedCollapsed={appearance.appearance?.removedTracks === "collapsed"}
              flagStyle={appearance.appearance?.flagStyle ?? "letters"}
              animate={appearance.appearance?.animations ?? true}
              confirmRemoval={confirmRemoval}
              quickLanguages={quickLanguages}
              analysing={analysing}
              actions={fileActions}
              history={library.history}
              playBlocked={mpvMissing ? "mpv was not found" : null}
              subtitleJobs={subtitleJobs}
              reveal={reveal !== null && reveal.path === selected?.path ? reveal.track : null}
              onRevealed={clearReveal}
            />
          )}
        </main>
      </div>

      {/* On every working tab, so what runs and "After jobs" stay in sight; the output folder and
          the remux button only on Main, whose selection the button takes (D125 addendum). */}
      {tab !== "settings" && (
        <RemuxBar
          remux={
            tab === "main"
              ? {
                  outputDir: remux.outputDir,
                  count: remuxCount,
                  scope: remuxScope,
                  onChooseOutputDir: () => void remux.chooseOutputDir(selected?.path ?? null),
                  onOpenOutputDir: () => void remux.openOutputDir(),
                  onRemux: () => void remux.remux(remuxSelected ? [...selection.ids] : groupReady),
                }
              : null
          }
          footer={footerView(work.view, jobs.jobs, files, lastWrite)}
          afterJobs={power.state?.afterJobs ?? "nothing"}
          powerOffers={power.offers}
          onAfterJobs={(action) => void power.setAfterJobs(action)}
          afterJobsServer={power.state?.afterJobsServer ?? null}
          servers={servers.servers}
          onAfterJobsServer={(id) => void power.setAfterJobsServer(id)}
          onPowerMenu={power.refreshOffers}
          onPowerSettings={() => jump({ tab: "settings", page: "power", anchor: PAGE_HEAD })}
          onCancel={(id) => void jobs.cancelJob(id)}
          onRetry={(id) => void jobs.retryJob(id)}
          onReveal={(path) => void remux.revealRemuxed(path)}
          activity={
            <ActivityCenter
              counts={centerCounts(centerRunning, centerNeeds, centerFinished)}
              running={centerRunning}
              needs={centerNeeds}
              finished={centerFinished}
              strip={centerStrip}
              open={center.open}
              onOpenChange={center.setOpen}
              onAction={centerAction}
              onDismiss={center.dismiss}
            />
          }
        />
      )}
      {assigning !== null && (
        <AssignSubtitlesDialog
          subtitles={assigning}
          videos={files
            .filter((f) => f.status.status === "ready")
            .map((f) => ({ path: f.path, name: f.name, locked: isLocked(f) }))}
          onCancel={() => setAssigning(null)}
          onAdd={(groups, loose) => {
            setAssigning(null);
            void library.addSubtitlesToEpisodes(groups, loose);
          }}
        />
      )}
      {restoreNotice !== null && (
        <RestoreNoticeDialog
          notice={restoreNotice}
          onOpen={(page, anchor) => {
            // Only hidden: the next start lists again what is still missing.
            setRestoreNotice(null);
            jump({ tab: "settings", page, anchor });
          }}
          onImport={async (password) => {
            try {
              const next = await unwrap(() => commands.importBackupKeys(password), "The keys could not be imported");
              if (next.gaps.length === 0 && !next.keysWaiting) {
                setRestoreNotice(null);
                showToast("Keys and logins imported; nothing is left to set up.");
              } else {
                setRestoreNotice(next);
              }
              return null;
            } catch (e: unknown) {
              return messageOf(e);
            }
          }}
          onClose={() => {
            setRestoreNotice(null);
            void unwrap(() => commands.dismissRestoreNotice(), "The notice could not be closed").catch((e: unknown) =>
              showToast(messageOf(e), "warning"),
            );
          }}
        />
      )}
      <PowerCountdown power={power} servers={servers.servers} />
      <Toaster />
      <AppDragPreview />
    </div>
  );
}

/** Tool state at a glance; the title and a screen-reader text say it in words. */
function ToolsIcon({ checking, missing, warning }: { checking: boolean; missing: boolean; warning: boolean }) {
  if (checking) return <LoaderCircle className="animate-spin" aria-hidden />;
  if (missing) return <CircleAlert className="text-destructive" aria-hidden />;
  if (warning) return <TriangleAlert className="text-warning" aria-hidden />;
  return <Wrench aria-hidden />;
}
