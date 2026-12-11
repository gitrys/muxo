import { Fragment, useEffect, useMemo, useRef, useState, type MouseEvent } from "react";
import {
  Captions,
  ChevronRight,
  CircleAlert,
  Ellipsis,
  Eye,
  FileCheck,
  FilePlus,
  FolderOpen,
  Info,
  ListVideo,
  SlidersHorizontal,
  Play,
  RotateCcw,
  Settings,
  Settings2,
  Square,
  Trash2,
  TriangleAlert,
  Tv,
  Undo2,
  Columns2,
} from "lucide-react";
import { CompareCuesDialog } from "@/components/compare-cues-dialog";
import { trackLabel } from "@/components/cues-dialog";
import { compareTracks } from "@/lib/cue-compare";
import {
  commands,
  JOB_KINDS,
  type CueRow,
  type Job_Serialize,
  type LibraryFile_Serialize,
  type LooseRow_Serialize,
  type ToolPackage,
} from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { SectionHeader } from "@/components/group-section-header";
import { Button } from "@/components/ui/button";
import { CopyButton } from "@/components/copy-button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { CuePanel } from "@/components/subtitles/cue-panel";
import { ContextMenu, ContextMenuContent, ContextMenuTrigger } from "@/components/ui/context-menu";
import {
  ContextMenuEntries,
  DropdownMenuEntries,
  skipInTextPlaces,
  type MenuEntry,
} from "@/components/ui/menu-entries";
import {
  SubtitleToolsChips,
  SubtitleToolsPanel,
  useHiRuleCount,
  useSubtitleTools,
} from "@/components/subtitles/subtitle-tools";
import { useSyncSettings } from "@/components/settings/sync-settings";
import { cueCache } from "@/hooks/use-cues";
import { noCues, type CueItem } from "@/lib/cue-cache";
import { useSubtitleFiles } from "@/hooks/use-subtitle-files";
import { useCollapsedGroups } from "@/hooks/use-collapsed-groups";
import { MOVIES_SECTION, groupFiles, seasonLabel } from "@/lib/file-groups";
import { HiPreviewDialog } from "@/components/subtitles/hi-preview-dialog";
import type { SubtitleBatch } from "@/hooks/use-subtitle-batch";
import { appDropZoneRef, type DragItem } from "@/lib/app-drag";
import { messageOf, unwrap } from "@/lib/backend";
import { DROP_FRAME } from "@/lib/drop-plan";
import { countSuffix } from "@/lib/file-menu";
import {
  batchCounts,
  NO_VIDEO_SECTION,
  batchRows,
  blockedReason,
  columnState,
  isActiveJob,
  groupRows,
  keysBetween,
  latestJobs,
  listedSelection,
  menuTargets,
  multiMenu,
  neighbour,
  revealedRows,
  rowsInOrder,
  NO_VIDEO_SYNC,
  processTargets,
  removable,
  restoreBlocked,
  retryableJob,
  rowAudio,
  rowStatus,
  subtitleRef,
  type BatchRow,
  type EditorTab,
  type RowIntent,
  type SubtitleRef,
  comparePair,
} from "@/lib/subtitle-batch";
import { audioChoices } from "@/lib/subtitle-sync";
import { showToast } from "@/lib/toasts";
import { ManualSyncPanel } from "./manual-sync-panel";
import { RemoveSubtitlesDialog } from "./remove-subtitles-dialog";
import { MpvEditorArea } from "./mpv-editor-area";
import { StatusCell } from "./status-cell";
import { SubtitleEditor } from "./subtitle-editor";
import { pickLine, startVisual, type SceneKey, type VisualSync } from "@/lib/visual-sync";
import { blockedProps } from "@/lib/blocked";
import { ROW_HOVER, ROW_SELECTED } from "@/lib/selection-styles";
import { cn } from "@/lib/utils";
import { CHECKBOX, TriBox } from "@/components/tri-box";

/** Why a subtitle without a video has no Timing tab (D116): its lines are checked against the film. */
const NO_VIDEO_TIMING = "Timing needs a video to check the lines against; add the subtitle to a video for that.";

const HEAD = "px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

type Column = "selected" | "hi" | "sync";

/**
 * Opens the HI preview of a row (D75); a dot in the warning colour when the current rules would
 * change cues there, with the number in the label (not by colour alone).
 */
function HiPreviewButton({
  count,
  countError,
  name,
  onOpen,
}: {
  count: number | null | undefined;
  /** Why the changes could not be counted; then the missing dot means nothing. */
  countError: string | null;
  name: string;
  onOpen: () => void;
}) {
  const changes = count ?? 0;
  const label =
    countError !== null
      ? `Preview the HI removal of ${name} (the changes could not be counted: ${countError})`
      : count === undefined || count === null
      ? `Preview the HI removal of ${name}`
      : changes === 0
        ? `Preview the HI removal of ${name}: the rules change nothing`
        : `Preview the HI removal of ${name}: the rules change ${changes} ${changes === 1 ? "cue" : "cues"}`;
  return (
    <Button size="sm" variant="ghost" className="relative h-6 w-6 p-0" aria-label={label} title={label} onClick={onOpen}>
      <Eye className="size-3.5" aria-hidden />
      {changes > 0 && <span className="absolute top-0.5 right-0.5 h-1.5 w-1.5 rounded-full bg-warning" aria-hidden />}
    </Button>
  );
}

export type SubtitlesViewActions = {
  /** Opens the dialog that assigns subtitle files to videos. */
  assign: (subtitles: string[]) => void;
  /** mpv with the subtitle and the audio track of the row (column "Audio", D100). */
  play: (path: string, trackId: number, audioTrackId: number | null) => void;
  /** Main tab, the file, the track. */
  showInMain: (path: string, trackId: number) => void;
  /** The folder of Muxo's working copies of the video's added subtitles (D96). */
  openWorkingFolder: (path: string) => void;
  /** Takes subtitles from their video, or from the list when without one (D116); their files stay. */
  remove: (subtitles: SubtitleRef[]) => void;
  /** Shows the file the processing saved for a subtitle without a video (D116). */
  revealSaved: (path: string) => void;
  /** Puts the subtitles back as they were added (D103). */
  restore: (subtitles: SubtitleRef[]) => void;
  retry: (jobIds: number[]) => void;
  /** Settings › Subtitle files as a whole. */
  openSettings: () => void;
  /** The HI rules in Settings › Subtitle files. */
  openHiRules: () => void;
  /** mpv in the Tools view, while it is missing. */
  showMpv: () => void;
  /** A package in the Tools view (the sync engines left out of the choice, D111). */
  showTool: (tool: ToolPackage) => void;
};

/**
 * The Subtitles tab (D74, issue #11 part 4a, inventory 7.5): every added subtitle of the file list
 * as a row; tick "Remove HI" and/or "Sync", choose the audio track, then "Process". Each row runs
 * as one job (HI first, then the sync); its status comes from that job. Subtitle files dropped
 * here or added with the buttons are assigned to videos in a dialog first, or kept without a video
 * (D116): those only remove HI, and the result is saved next to the file. One subtitle is looked
 * at and worked on by hand in its editor (D108), opened with "Edit" or a double-click on its row.
 */
export function SubtitlesView({
  active,
  files,
  loose,
  jobs,
  batch,
  isLocked,
  playBlocked,
  confirmRemoval,
  error,
  back,
  actions,
}: {
  /**
   * The tab is shown. It stays loaded while another tab is shown (D108 addendum), hidden, so it is
   * ready on the first visit and nothing builds up again on the way back.
   */
  active: boolean;
  files: LibraryFile_Serialize[];
  /** Subtitles without a video (D116), rows after those of the videos. */
  loose: LooseRow_Serialize[];
  jobs: Job_Serialize[];
  batch: SubtitleBatch;
  /** The file waits for or is in a remux (D27): its subtitles are not processed then. */
  isLocked: (path: string) => boolean;
  /** Why "Play" does not work (mpv missing), else null. */
  playBlocked: string | null;
  /** Removing asks first (Settings › Appearance, D118). */
  confirmRemoval: boolean;
  /** A refused intent of the file list (e.g. removing), shown here too. */
  error: string | null;
  /** After a link was followed to this tab: where "Back to …" leads (D80). */
  back: BackTarget | null;
  actions: SubtitlesViewActions;
}) {
  // Grouped like Main's file list (UI audit P9): `rows` are all rows in screen order, `shownRows`
  // leave out collapsed sections. Collapsing only hides: processing and the counts take all rows.
  const groups = useMemo(() => groupRows(batchRows(files, loose), files), [files, loose]);
  const rows = useMemo(() => rowsInOrder(groups), [groups]);
  const collapse = useCollapsedGroups("subtitles");
  const shownRows = useMemo(() => rowsInOrder(groups, collapse.collapsed), [groups, collapse.collapsed]);
  // The sections of all files are kept, so a series whose subtitles are gone for a while keeps its state.
  const allGroups = useMemo(() => groupFiles(files), [files]);
  const setCollapsed = (next: ReadonlySet<string>) => collapse.set(next, allGroups, [NO_VIDEO_SECTION]);
  const toggleSection = (id: string) => {
    const next = new Set(collapse.collapsed);
    if (!next.delete(id)) next.add(id);
    setCollapsed(next);
  };
  /** Opens the collapsed sections that hold `keys`, so those rows are in sight. */
  const revealKeys = (keys: readonly string[]) => {
    const next = revealedRows(collapse.collapsed, groups, keys);
    if (next !== collapse.collapsed) setCollapsed(next);
  };
  const fileOf = useMemo(() => new Map(files.map((f) => [f.path, f])), [files]);
  const latest = useMemo(() => latestJobs(jobs), [jobs]);
  const statusOf = (key: string) => rowStatus(latest.get(key));
  const { intentOf, setIntent, setSelectedKeys, editing, setEditing } = batch;
  // Only selected rows that are listed count: a removed row (or one whose video is analysed again)
  // is not "selected" in the footer, in "Process" or in a right-click.
  const selected = useMemo(() => listedSelection(rows, batch.selected), [rows, batch.selected]);
  /** Opens the editor of one subtitle (D108), on `tab` if given, else where it was last. */
  const openEditor = (row: BatchRow, tab?: EditorTab) => {
    if (tab !== undefined) batch.setEditorTab(tab);
    setEditing(row.key);
  };

  // The HI rules and the sync settings, the same as in Settings › Subtitle files (D93): the tools
  // panel changes them, the chips show them, and this tab's syncs take the engine chosen there.
  const subtitleFiles = useSubtitleFiles();
  const sync = useSyncSettings();
  const toolsPanel = useSubtitleTools();
  // The two scenes of Visual sync (D105) per subtitle, kept while another one is open (D108); the
  // Timing tab and the cue list share them.
  const [visualStates, setVisualStates] = useState<ReadonlyMap<string, VisualSync>>(new Map());
  // Jumping mpv to a line picked in the cue list failed.
  const [pickError, setPickError] = useState<string | null>(null);
  const hiRuleCount = useHiRuleCount(subtitleFiles.rules);
  // Shown again after another tab (the tab stays loaded, D108 addendum): what Settings may have
  // changed meanwhile is read again, and the HI counts below with it, as when the tab was made
  // anew each time. What is shown stays until the answers, so nothing flickers.
  const [shownAgain, setShownAgain] = useState(0);
  const reloadSettings = useRef(() => {});
  useEffect(() => {
    reloadSettings.current = () => {
      subtitleFiles.reload();
      sync.settings.reload();
      sync.engineList.reload();
    };
  });
  const wasActive = useRef(active);
  useEffect(() => {
    const again = active && !wasActive.current;
    wasActive.current = active;
    if (!again) return;
    reloadSettings.current();
    setShownAgain((n) => n + 1);
  }, [active]);
  const engines = sync.engineList.value;
  const engine = sync.settings.value?.engine ?? null;
  const engineError = sync.settings.error ?? sync.engineList.error;
  const chosenEngine = engines?.find((e) => e.id === engine) ?? null;
  const engineName = chosenEngine === null ? null : `${chosenEngine.name}${chosenEngine.missing === null ? "" : " (not installed)"}`;

  // Shift+click ranges per column (as in the old app): the last row clicked without Shift.
  const anchors = useRef<Record<Column, string | null>>({ selected: null, hi: null, sync: null });
  function tick(column: Column, row: BatchRow, on: boolean, event: MouseEvent<HTMLInputElement>) {
    const anchor = anchors.current[column];
    // Over the shown rows, as Shift in Main: rows in a collapsed section stay as they are.
    const keys = event.shiftKey && anchor !== null ? keysBetween(shownRows, anchor, row.key) : [row.key];
    if (!event.shiftKey) anchors.current[column] = row.key;
    if (column === "selected") return setSelectedKeys(keys, on);
    // Rows that cannot do it or are busy keep their ticks.
    const free = keys.filter((key) => {
      const r = rows.find((x) => x.key === key);
      const job = latest.get(key);
      return (
        r !== undefined &&
        r.srt &&
        !r.missing &&
        !(column === "sync" && r.videoName === null) &&
        !(job && isActiveJob(job))
      );
    });
    setIntent(free, column === "hi" ? { hi: on } : { sync: on });
  }

  const ticked = (column: Column) => (key: string) =>
    column === "selected" ? selected.has(key) : intentOf(key)[column];
  // The column boxes act on the shown rows, as Ctrl+A in Main (UI audit P9).
  const workable = shownRows.filter((r) => r.srt && !r.missing);
  // A subtitle without a video has nothing to sync to (D116).
  const syncable = workable.filter((r) => r.videoName !== null);

  const targets = processTargets(rows, selected, intentOf);
  const syncNeeded = targets.some((r) => intentOf(r.key).sync);
  const processBlocked =
    targets.length === 0
      ? "Tick Remove HI or Sync for at least one row."
      : syncNeeded && chosenEngine?.missing
        ? chosenEngine.missing
        : syncNeeded && chosenEngine === null
          ? "No sync engine is available."
          : null;
  const processLabel = selected.size > 0 ? `Process ${targets.length} selected` : `Process ${targets.length}`;
  const busy = jobs.some((j) => j.kind === JOB_KINDS.subtitleProcess && isActiveJob(j));
  const counts = batchCounts(rows, statusOf);

  function request(row: BatchRow, intent: RowIntent) {
    const audio = rowAudio(fileOf.get(row.path), row.trackId, intent);
    return {
      path: row.path,
      trackId: row.trackId,
      removeHi: intent.hi,
      sync: intent.sync && audio !== null && engine !== null ? { audioTrackId: audio, engine } : null,
    };
  }
  function processRows(list: BatchRow[]) {
    void batch.process(list.map((row) => request(row, intentOf(row.key))));
  }

  // Subtitle files or folders from the folder sidebar (D43): assigned to videos in the dialog.
  const [dropOver, setDropOver] = useState(false);
  const takes = (items: DragItem[]) => items.some((i) => i.kind === "subtitle" || i.kind === "directory");
  const dropZone = appDropZoneRef({
    accepts: takes,
    onOver: (items, isTarget) => setDropOver(isTarget && takes(items)),
    onLeave: () => setDropOver(false),
    onDrop: (items) => {
      setDropOver(false);
      const paths = items.filter((i) => i.kind !== "video").map((i) => i.path);
      void batch.subtitleFilesIn(paths).then((found) => found !== null && found.length > 0 && actions.assign(found));
    },
  });
  const add = (folder: boolean) =>
    void batch.pick(folder).then((found) => found !== null && found.length > 0 && actions.assign(found));

  // The rows the remove question is about (one, or several from the menu, D117).
  const [removing, setRemoving] = useState<BatchRow[] | null>(null);
  /** Removes `list`, after the question while Settings › Appearance › Ask before removing is on (D118). */
  const askRemove = (list: BatchRow[]) => {
    if (confirmRemoval) setRemoving(list);
    else actions.remove(list.map(subtitleRef));
  };
  const ask = confirmRemoval ? "…" : "";
  // The rows "Restore original" for several asks about (D118); one row restores at once.
  const [restoring, setRestoring] = useState<BatchRow[] | null>(null);
  const askRestore = (list: BatchRow[]) => {
    if (confirmRemoval && list.length > 1) setRestoring(list);
    else actions.restore(list.map(subtitleRef));
  };
  const shownError =
    batch.error ??
    error ??
    engineError ??
    subtitleFiles.error ??
    toolsPanel.error ??
    hiRuleCount.error ??
    pickError;

  // The HI preview (D75): its dialog, and per row how many cues the current rules would change,
  // read again when a copy may have changed (cue count, newest job) or the tab is shown again.
  const [previewKey, setPreviewKey] = useState<string | null>(null);
  const [hiCounts, setHiCounts] = useState<ReadonlyMap<string, number | null>>(new Map());
  const [hiCountError, setHiCountError] = useState<string | null>(null);
  const versionOf = (row: BatchRow) => {
    const job = latest.get(row.key);
    // A restore can keep the count and the job: that it is changed or not tells (D103).
    return `${row.cues ?? "?"}:${job?.id ?? 0}:${job?.state ?? ""}:${row.restoreBlocked ?? ""}`;
  };
  const previewable = rows.filter((r) => r.srt && !r.missing);
  // The rules count too: changed in the tools panel, the counts must follow (D93).
  const rulesKey = subtitleFiles.rules === null ? "" : JSON.stringify(subtitleFiles.rules);
  const countsSignature =
    previewable.length === 0
      ? ""
      : [`${rulesKey}|${shownAgain}`, ...previewable.map((r) => `${r.key}|${versionOf(r)}`)].join("\n");
  // The rows as they are now, for the counts below; the signature says when to count again.
  const rowsNow = useRef(rows);
  useEffect(() => {
    rowsNow.current = rows;
  }, [rows]);
  useEffect(() => {
    let active = true;
    const targets = rowsNow.current.filter((r) => r.srt && !r.missing);
    if (countsSignature === "" || targets.length === 0) return;
    // A failed count is kept and named at the buttons (audit rules 2–15, point 5): without it the
    // missing dots would say the rules change nothing.
    void unwrap(
      () => commands.hiChangeCounts(targets.map((row) => ({ path: row.path, trackId: row.trackId }))),
      "Counting failed",
    )
      .then((counts) => {
        if (!active) return;
        setHiCountError(null);
        setHiCounts(new Map(targets.map((row, i) => [row.key, counts[i] ?? null])));
      })
      .catch((e: unknown) => {
        if (active) setHiCountError(messageOf(e));
      });
    return () => {
      active = false;
    };
  }, [countsSignature]);
  // The cues of every subtitle in the list are read ahead, one after another, so the editor shows
  // them at once (plan 23); a new version of a copy is read again, one that left the list is
  // forgotten. The editor's own row is read at once when opened, whatever this has come to.
  const cueSignature = JSON.stringify(
    rows
      .filter((r) => noCues(r) === null)
      .map((r): CueItem => ({ path: r.path, trackId: r.trackId, version: versionOf(r) })),
  );
  useEffect(() => {
    const items = JSON.parse(cueSignature) as CueItem[];
    cueCache.keep(items);
    return cueCache.prefetch(items);
  }, [cueSignature]);
  const previewRow = rows.find((r) => r.key === previewKey) ?? null;
  // "Compare cues…" on two selected rows (W3, D209): the video and its two tracks.
  const [comparing, setComparing] = useState<{ path: string; a: number; b: number } | null>(null);
  const compareFile = comparing === null ? undefined : fileOf.get(comparing.path);
  const compareList =
    compareFile?.status.status === "ready"
      ? compareTracks(compareFile.status.tracks, compareFile.status.proposal.tracks, compareFile.facts.subtitles, trackLabel)
      : [];
  const compareFirst = compareList.find((t) => t.id === comparing?.a);
  const previewJob = previewRow === null ? undefined : latest.get(previewRow.key);
  const previewBusy = previewJob !== undefined && isActiveJob(previewJob);
  // The subtitle in the editor (D108): its audio track, and why its lines cannot move now (D104).
  const cuesRow = rows.find((r) => r.key === editing) ?? null;
  const manualFile = cuesRow === null ? undefined : fileOf.get(cuesRow.path);
  const manualAudio = cuesRow === null ? null : rowAudio(manualFile, cuesRow.trackId, intentOf(cuesRow.key));
  const manualJob = cuesRow === null ? null : statusOf(cuesRow.key).job;
  const visual = cuesRow === null ? null : (visualStates.get(cuesRow.key) ?? startVisual(cuesRow.key));
  const onVisual = (update: (visual: VisualSync) => VisualSync) => {
    if (cuesRow === null) return;
    const key = cuesRow.key;
    setVisualStates((now) => new Map(now).set(key, update(now.get(key) ?? startVisual(key))));
  };
  // A subtitle that left the list while open (removed, or its video left the file list): back to
  // the list, said once; while another tab is shown, when this one is shown again.
  useEffect(() => {
    if (!active || editing === null || rows.some((r) => r.key === editing)) return;
    setEditing(null);
    showToast("The subtitle is no longer in the list.", "info");
  }, [active, editing, rows, setEditing]);
  // Rows asked for from elsewhere (Bulk edit, UI audit P9) are in sight, also in collapsed
  // sections; once the saved state is read, so it does not undo the opening.
  const { reveal, setReveal } = batch;
  useEffect(() => {
    if (reveal === null || !collapse.ready) return;
    revealKeys(reveal);
    setReveal(null);
  });
  // The lines Visual sync starts on (setting, D105 addendum); the 5th from each end until read.
  const visualLines = sync.settings.value?.visualLines ?? { fromStart: 5, fromEnd: 5 };
  const visualOpen = batch.editorTab === "timing" && toolsPanel.tools.manualMode === "visual";
  /** A line picked in the cue list: the scene takes it and mpv stands there (D105). */
  const pickFromCues = (which: SceneKey, cue: CueRow) => {
    if (cuesRow === null) return;
    onVisual((v) => pickLine(v, which, cue));
    if (playBlocked !== null) return;
    setPickError(null);
    void unwrap(
      () =>
        commands.mpvShowAt({
          path: cuesRow.path,
          trackId: cuesRow.trackId,
          audioTrackId: manualAudio,
          atMs: cue.startMs,
          paused: true,
          retime: null,
        }),
      "mpv could not be started",
    ).catch((e: unknown) => setPickError(messageOf(e)));
  };
  const manualPanel = (
    <ManualSyncPanel
      key={cuesRow?.key ?? ""}
      row={cuesRow}
      cuesVersion={cuesRow === null ? "" : versionOf(cuesRow)}
      audio={manualAudio}
      blocked={
        cuesRow === null
          ? null
          : (cuesRow.processBlocked ??
            (manualJob !== null && isActiveJob(manualJob)
              ? "Wait for the running sync or processing, or cancel it."
              : isLocked(cuesRow.path)
                ? "The video waits for or is in a remux, Quick-Edit or audio merge."
                : null))
      }
      playBlocked={playBlocked}
      onShowMpvTools={actions.showMpv}
      mode={toolsPanel.tools.manualMode}
      onMode={(manualMode) => toolsPanel.set({ ...toolsPanel.tools, manualMode })}
      visual={visual}
      onVisual={onVisual}
      lines={visualLines}
      playMs={{ a: sync.settings.value?.visualPlayAMs ?? 2000, b: sync.settings.value?.visualPlayBMs ?? 2000 }}
      onPlayMs={async (which, ms) => {
        const current = sync.settings.value;
        if (current === null) return;
        const next = which === "a" ? { ...current, visualPlayAMs: ms } : { ...current, visualPlayBMs: ms };
        await sync.settings.save(() => commands.setSyncSettings(next));
      }}
    />
  );

  /** Why "Restore original" (D103) cannot run on `row` now; null when it can. */
  const restoreBlockedOf = (row: BatchRow): string | null =>
    restoreBlocked(row, latest.get(row.key), isLocked(row.path));

  /** What "⋯" and a right-click on a row offer, from one list (D94); in the editor without "Adjust timing…". */
  /** "Compare cues…" for two selected rows (W3, D209), also from the "⋯" of one of them. */
  const compareEntry = (row: BatchRow, inEditor: boolean): MenuEntry[] => {
    if (inEditor || selected.size !== 2 || !selected.has(row.key)) return [];
    const compare = comparePair(menuTargets(rows, selected, row.key));
    return [
      {
        kind: "item",
        key: "compare",
        label: "Compare cues…",
        icon: Columns2,
        blocked: compare.blocked,
        onSelect: () =>
          compare.pair && setComparing({ path: compare.pair[0].path, a: compare.pair[0].trackId, b: compare.pair[1].trackId }),
      },
    ];
  };

  const rowMenu = (row: BatchRow, inEditor = false): MenuEntry[] => {
    const job = latest.get(row.key);
    const retryable = retryableJob(job);
    // Without a video (D116) there is nothing to play it with and no file in Main.
    const noVideo = row.videoName === null;
    const play: MenuEntry[] = noVideo
      ? []
      : [
          playBlocked !== null && !row.missing
            ? // While mpv is missing the entry leads to it, as the play button of the track table does (D80).
              { kind: "item", key: "mpv", label: "Show mpv in Tools", icon: Tv, hint: playBlocked, onSelect: actions.showMpv }
            : {
                kind: "item",
                key: "play",
                label: "Play in mpv",
                icon: Tv,
                disabled: row.missing,
                onSelect: () => actions.play(row.path, row.trackId, rowAudio(fileOf.get(row.path), row.trackId, intentOf(row.key))),
              },
        ];
    return [
      ...play,
      ...(noVideo && row.savedTo !== null
        ? [
            {
              kind: "item" as const,
              key: "saved",
              label: "Show saved file",
              icon: FileCheck,
              onSelect: () => actions.revealSaved(row.path),
            },
          ]
        : []),
      {
        kind: "item",
        key: "preview",
        label: "Preview HI removal…",
        icon: Eye,
        disabled: !row.srt || row.missing,
        onSelect: () => setPreviewKey(row.key),
      },
      // In the row's "⋯" too, not only on a right-click (G23): when it is one of two selected rows.
      ...compareEntry(row, inEditor),
      // As in Main's menus: what counts as HI is set there (UI audit P8, C9).
      { kind: "item", key: "hi-rules", label: "Rules for “without HI”…", icon: Settings2, onSelect: actions.openHiRules },
      {
        // After HI removal or a sync that did not fit (D103).
        kind: "item",
        key: "restore",
        label: "Restore original",
        icon: Undo2,
        blocked: restoreBlockedOf(row),
        onSelect: () => actions.restore([subtitleRef(row)]),
      },
      ...(inEditor
        ? []
        : [
            {
              // Opens the editor on its Timing tab (D104, D108).
              kind: "item" as const,
              key: "adjust",
              label: "Adjust timing…",
              icon: SlidersHorizontal,
              blocked: noVideo ? NO_VIDEO_TIMING : row.processBlocked,
              onSelect: () => openEditor(row, "timing"),
            },
          ]),
      ...(noVideo
        ? []
        : [
            {
              kind: "item" as const,
              key: "main",
              label: "Show in Main",
              icon: ListVideo,
              onSelect: () => actions.showInMain(row.path, row.trackId),
            },
          ]),
      {
        // Where Muxo keeps this video's working copies (D96).
        kind: "item",
        key: "working",
        label: "Open working folder",
        icon: FolderOpen,
        onSelect: () => actions.openWorkingFolder(row.path),
      },
      ...(retryable !== null
        ? [{ kind: "item" as const, key: "retry", label: "Retry", icon: RotateCcw, onSelect: () => actions.retry([retryable.id]) }]
        : []),
      { kind: "separator", key: "end" },
      {
        kind: "item",
        key: "remove",
        label: noVideo ? `Remove from the list${ask}` : `Remove from the video${ask}`,
        icon: Trash2,
        destructive: true,
        disabled: !removable(job, isLocked(row.path)),
        onSelect: () => askRemove([row]),
      },
    ];
  };

  /**
   * What a right-click offers for several selected rows (D117): the entries that work on many at
   * once, each on the rows it can (the count says how many). Playing, previews, the editor and
   * folders are for one subtitle and stay in the menu of one row.
   */
  const multiRowMenu = (targets: BatchRow[]): MenuEntry[] => {
    const menu = multiMenu(targets, latest, isLocked);
    return [
      // Two subtitles of one video, side by side cue by cue (W3, D209).
      ...(targets.length === 2 && targets[0] !== undefined ? compareEntry(targets[0], false) : []),
      {
        kind: "item",
        key: "restore",
        label: `Restore original${countSuffix(menu.restore.length)}${menu.restore.length > 1 ? ask : ""}`,
        icon: Undo2,
        blocked: menu.restore.length === 0 ? "None of these subtitles can be restored now." : null,
        onSelect: () => askRestore(menu.restore),
      },
      ...(menu.retry.length > 0
        ? [
            {
              kind: "item" as const,
              key: "retry",
              label: `Retry${countSuffix(menu.retry.length)}`,
              icon: RotateCcw,
              onSelect: () => actions.retry(menu.retry),
            },
          ]
        : []),
      { kind: "separator", key: "end" },
      {
        kind: "item",
        key: "remove",
        label: `Remove${ask}${countSuffix(menu.remove.length)}`,
        icon: Trash2,
        destructive: true,
        blocked: menu.remove.length === 0 ? "They are being processed, or their videos wait for or are in a remux, Quick-Edit or audio merge." : null,
        onSelect: () => askRemove(menu.remove),
      },
    ];
  };

  // A right-click on a row opens the row's menu, or the menu of the selection when the row is part
  // of one (D117); elsewhere in the table no menu opens (D94).
  const [menuKey, setMenuKey] = useState<string | null>(null);
  const menuRows = menuKey === null ? [] : menuTargets(rows, selected, menuKey);
  const [menuRow] = menuRows;
  function onRowMenu(event: MouseEvent) {
    const key = (event.target as Element).closest<HTMLElement>("[data-row-key]")?.dataset.rowKey;
    if (key === undefined) {
      // preventDefault also keeps Radix from opening the menu.
      event.preventDefault();
      return;
    }
    setMenuKey(key);
  }

  const addButtons = (
    <>
      <Button size="sm" variant="outline" onClick={() => add(false)}>
        <FilePlus aria-hidden />
        Add files…
      </Button>
      <Button size="sm" variant="outline" onClick={() => add(true)}>
        <FolderOpen aria-hidden />
        Add folder…
      </Button>
    </>
  );

  /** One row of the table (D74). */
  function rowLine(row: BatchRow) {
    const intent = intentOf(row.key);
    const file = fileOf.get(row.path);
    const choices = file === undefined ? [] : audioChoices(file);
    const audio = rowAudio(file, row.trackId, intent);
    const status = statusOf(row.key);
    const active = status.job !== null && isActiveJob(status.job);
    const locked = isLocked(row.path);
    const blocked = locked ? "The video waits for or is in a remux, Quick-Edit or audio merge." : blockedReason(row, intent, audio);
    const rowDisabled = active || !row.srt || row.missing;
    const engineMissing = intent.sync ? (chosenEngine?.missing ?? (chosenEngine === null ? "No sync engine is available." : null)) : null;
    const processWhy = active
      ? "Waiting or running"
      : !(intent.hi || intent.sync)
        ? "Tick Remove HI or Sync first"
        : (blocked ?? engineMissing);
    const canProcess = processWhy === null;
    return (
      <tr
        key={row.key}
        data-row-key={row.key}
        // A double-click on the row, not on one of its controls, opens it in the editor (D108).
        onDoubleClick={(e) => {
          if (!(e.target instanceof Element) || e.target.closest("button, input, select, a, [role='menuitem']") === null) {
            openEditor(row);
          }
        }}
        // Ctrl+click (⌘ on a Mac) on the row adds it to the selection or takes it out (W3, D209), as
        // the checkbox does; two of one video can then be compared from the menu.
        onClick={(e) => {
          if (!(e.ctrlKey || e.metaKey)) return;
          if (e.target instanceof Element && e.target.closest("button, input, select, a, [role='menuitem']") !== null) return;
          setSelectedKeys([row.key], !selected.has(row.key));
        }}
        onMouseDown={(e) => (e.ctrlKey || e.metaKey) && e.preventDefault()}
        className={cn("border-b", selected.has(row.key) ? ROW_SELECTED : ROW_HOVER)}
      >
        <td className="px-2 py-1.5">
          <input
            type="checkbox"
            className={CHECKBOX}
            aria-label={`Select ${row.fileName}`}
            checked={selected.has(row.key)}
            onClick={(e) => tick("selected", row, e.currentTarget.checked, e)}
            onChange={() => {}}
          />
        </td>
        <td className="min-w-0 px-2 py-1.5">
          <div className="flex min-w-0 items-center gap-1.5">
            <span
              className="truncate font-mono text-2xs"
              title={`${row.fileName}\nDouble-click the row: open it`}
            >
              {row.fileName}
            </span>
            {row.language && (
              <span className="shrink-0 rounded-sm border px-1 text-2xs uppercase leading-4 text-muted-foreground">
                {row.language}
              </span>
            )}
          </div>
          {(row.missing || !row.srt) && (
            <span className="flex items-center gap-1 text-2xs text-warning">
              <TriangleAlert className="h-3 w-3" aria-hidden />
              {row.missing ? "Muxo's copy is missing" : "Not SRT: play and remove only"}
            </span>
          )}
        </td>
        <td className="min-w-0 px-2 py-1.5">
          {row.videoName === null ? (
            <span
              className="block truncate italic text-muted-foreground"
              title={`Not added to a video: Process removes its HI and saves it next to the file as name.no-hi.srt${row.savedTo === null ? "" : `
Last saved: ${row.savedTo}`}`}
            >
              No video
            </span>
          ) : (
            <span className="block truncate" title={row.videoName}>
              {row.videoName}
            </span>
          )}
        </td>
        <td className="px-2 py-1.5">
          {choices.length > 0 ? (
            <select
              aria-label={`Audio track for ${row.fileName}`}
              className="h-7 w-full rounded-md border bg-background px-1.5 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
              value={audio === null ? "" : String(audio)}
              disabled={rowDisabled}
              onChange={(e) => setIntent([row.key], { audio: Number(e.target.value) })}
            >
              {choices.map((c) => (
                <option key={c.id} value={String(c.id)}>
                  {c.label}
                </option>
              ))}
            </select>
          ) : (
            <span
              className="text-muted-foreground"
              title={row.videoName === null ? "No video" : "The video has no audio track"}
            >
              —
            </span>
          )}
        </td>
        <td className="px-2 py-1.5">
          <span className="flex items-center gap-1.5">
            <input
              type="checkbox"
              className={CHECKBOX}
              aria-label={`Remove HI from ${row.fileName}`}
              title={!row.srt || row.missing ? (blockedReason(row, intent, audio) ?? undefined) : undefined}
              checked={intent.hi}
              disabled={rowDisabled}
              onClick={(e) => tick("hi", row, e.currentTarget.checked, e)}
              onChange={() => {}}
            />
            {row.srt && !row.missing && (
              <HiPreviewButton
                count={hiCounts.get(row.key)}
                countError={hiCountError}
                name={row.fileName}
                onOpen={() => setPreviewKey(row.key)}
              />
            )}
          </span>
        </td>
        <td className="px-2 py-1.5">
          <input
            type="checkbox"
            className={CHECKBOX}
            aria-label={`Sync ${row.fileName}`}
            title={
              row.videoName === null
                ? NO_VIDEO_SYNC
                : !row.srt || row.missing
                  ? (blockedReason(row, intent, audio) ?? undefined)
                  : undefined
            }
            checked={intent.sync}
            disabled={rowDisabled || row.videoName === null}
            onClick={(e) => tick("sync", row, e.currentTarget.checked, e)}
            onChange={() => {}}
          />
        </td>
        <td className="min-w-0 px-2 py-1.5">
          <StatusCell status={status} />
        </td>
        <td className="px-2 py-1.5">
          <div className="flex items-center justify-end gap-1">
            {(() => {
              // Blocked with its reason in the tooltip (style guide §7), not `disabled`.
              const blocked = blockedProps(processWhy, "Process", "Process this subtitle", "outline");
              return (
                <Button
                  size="sm"
                  variant="outline"
                  {...blocked}
                  className={cn("h-6 px-2 text-xs", blocked.className)}
                  onClick={() => {
                    if (canProcess) processRows([row]);
                  }}
                >
                  Process
                </Button>
              );
            })()}
            <Button
              size="sm"
              variant="outline"
              className="h-6 gap-0.5 px-2 text-xs"
              title="Open this subtitle: its cues, timing by hand, HI preview"
              onClick={() => openEditor(row)}
            >
              Edit
              <ChevronRight className="size-3.5" aria-hidden />
            </Button>
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button size="sm" variant="ghost" className="h-6 w-6 p-0" aria-label={`More for ${row.fileName}`}>
                  <Ellipsis className="size-3.5" aria-hidden />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" className="min-w-52">
                <DropdownMenuEntries entries={rowMenu(row)} />
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </td>
      </tr>
    );
  }

  /** The heading row of a section (UI audit P9), as in Main and the Online list (D160). */
  function sectionLine(id: string, label: string, count: number, level: 1 | 2 = 1) {
    return (
      <tr key={id} className="border-b">
        <td colSpan={8} className="px-1 py-0.5">
          <SectionHeader
            group={id}
            label={label}
            count={count}
            expanded={!collapse.collapsed.has(id)}
            onToggle={() => toggleSection(id)}
            level={level}
          />
        </td>
      </tr>
    );
  }

  // The editor of one subtitle (D108) takes the whole tab while open; the list keeps its state.
  const previousKey = cuesRow === null ? null : neighbour(rows, cuesRow.key, -1);
  const nextKey = cuesRow === null ? null : neighbour(rows, cuesRow.key, 1);
  const editorView =
    cuesRow === null ? null : (
      <SubtitleEditor
        row={cuesRow}
        status={statusOf(cuesRow.key)}
        place={{ index: rows.findIndex((r) => r.key === cuesRow.key) + 1, count: rows.length }}
        onPrevious={previousKey === null ? null : () => setEditing(previousKey)}
        onNext={nextKey === null ? null : () => setEditing(nextKey)}
        onBack={() => {
          // The row just edited is in sight again, also if "‹ ›" led into a collapsed section.
          revealKeys([cuesRow.key]);
          setEditing(null);
        }}
        tab={batch.editorTab}
        onTab={batch.setEditorTab}
        audio={{
          // None without a video (D116).
          choices: manualFile === undefined ? [] : audioChoices(manualFile),
          value: manualAudio,
          // As the list's column: not while it is processed, nor without a copy to sync.
          disabled: (manualJob !== null && isActiveJob(manualJob)) || !cuesRow.srt || cuesRow.missing,
          onChange: (id) => setIntent([cuesRow.key], { audio: id }),
        }}
        restoreBlocked={restoreBlockedOf(cuesRow)}
        onRestore={() => actions.restore([subtitleRef(cuesRow)])}
        menu={rowMenu(cuesRow, true)}
        hi={{
          rules: hiRuleCount.count === null ? null : `${hiRuleCount.count.active} of ${hiRuleCount.count.total} on`,
          count: hiCounts.get(cuesRow.key),
          countError: hiCountError,
          blocked: cuesRow.missing
            ? "Muxo's copy of this subtitle is missing."
            : !cuesRow.srt
              ? "Muxo previews the HI removal of SRT subtitles only."
              : null,
          onPreview: () => setPreviewKey(cuesRow.key),
        }}
        cues={
          <CuePanel
            key={cuesRow.key}
            row={cuesRow}
            audio={manualAudio}
            version={versionOf(cuesRow)}
            playBlocked={cuesRow.videoName === null ? "No video to play it with." : playBlocked}
            pick={
              visualOpen && visual !== null && cuesRow.videoName !== null
                ? { a: visual.a.line, b: visual.b.line, lines: visualLines, onPick: pickFromCues }
                : undefined
            }
          />
        }
        timing={
          cuesRow.videoName === null ? (
            // Without a video there is nothing to time the lines against (D116).
            <p className="max-w-xl text-sm text-muted-foreground">{NO_VIDEO_TIMING}</p>
          ) : (
            <>
              {/* mpv in the editor (D109), above the scenes: their line pickers open away from it. */}
              <MpvEditorArea
                active={active}
                video={cuesRow.path}
                placeholder="mpv shows here once it is opened (“Show in mpv”, “Go to line”)."
              />
              {manualPanel}
            </>
          )
        }
      />
    );

  return (
    <section
      ref={dropZone}
      aria-label="Subtitles"
      className={cn("flex min-h-0 min-w-0 flex-1 flex-col", dropOver && DROP_FRAME, !active && "hidden")}
    >
      {cuesRow === null && (
        <>
      <div className="flex shrink-0 flex-wrap items-center gap-2 border-b px-4 py-2.5">
        {addButtons}
        <div className="mx-1 h-5 w-px bg-border" aria-hidden />
        <SubtitleToolsChips
          tools={toolsPanel.tools}
          onChange={toolsPanel.set}
          hiCount={hiRuleCount.count}
          engineName={engineName}
        />
        <div className="ml-auto flex flex-wrap items-center justify-end gap-2">
          {/* First in the right-aligned group, so the buttons right of it stay where they are (D80). */}
          {back !== null && <BackButton back={back} />}
          <Button
            size="sm"
            variant="ghost"
            onClick={actions.openSettings}
            title="The HI preview with sample cues and all subtitle settings: Settings › Subtitle files"
          >
            <Settings aria-hidden />
            Settings…
          </Button>
          <div className="mx-1 h-5 w-px bg-border" aria-hidden />
          {busy && (
            <Button
              size="sm"
              variant="outline"
              className="border-destructive bg-destructive/10 text-destructive hover:bg-destructive/20 hover:text-destructive"
              onClick={() => void batch.stop()}
              title="Cancels the running and the waiting subtitles; a step already done stays done">
              <Square className="fill-current" aria-hidden />
              Stop
            </Button>
          )}
          {/* Blocked with its reason in the tooltip (style guide §7), not `disabled`. */}
          <Button
            size="sm"
            {...blockedProps(
              processBlocked,
              processLabel,
              "Removes HI and syncs as ticked in each row, one subtitle after the other",
              "default",
            )}
            onClick={() => {
              if (processBlocked === null) processRows(targets);
            }}
          >
            <Play aria-hidden />
            {processLabel}
          </Button>
        </div>
      </div>

      <SubtitleToolsPanel
        tools={toolsPanel.tools}
        files={subtitleFiles}
        sync={sync}
        onShowTool={actions.showTool}
      />
        </>
      )}

      {shownError && (
        <div role="alert" className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm">
          <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{shownError}</span>
          <CopyButton text={shownError} />
        </div>
      )}

      {editorView ?? (
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      {rows.length === 0 ? (
        <div className="m-4 flex flex-1 flex-col items-center justify-center gap-3 rounded-lg border-2 border-dashed px-4 py-10 text-center text-sm text-muted-foreground">
          <Captions className="h-10 w-10" aria-hidden />
          <p className="text-base font-medium text-foreground">No subtitles yet</p>
          <p>Drop subtitle files or folders here, from the file manager or the folder sidebar, or add them:</p>
          <div className="flex items-center gap-2">{addButtons}</div>
          <p className="max-w-xl text-xs">
            Each file is assigned to a video of the file list first, or kept without a video to remove its HI only (the
            result is saved next to it as name.no-hi.srt). Then tick Remove HI and/or Sync and press Process. Muxo works
            on its own copy; your files stay as they are.
          </p>
          <p className="max-w-xl text-xs">
            Subtitles inside a video are not listed here. For a copy of one without HI, use “Add as track without HI”
            in Main, in its track table or in Bulk edit.
          </p>
        </div>
      ) : (
        <>
          <ContextMenu onOpenChange={(open) => !open && setMenuKey(null)}>
            <ContextMenuTrigger asChild>
              <div className="min-h-0 flex-1 overflow-auto" onContextMenuCapture={skipInTextPlaces} onContextMenu={onRowMenu}>
                <table className="w-full min-w-[60rem] table-fixed text-xs">
                  <colgroup>
                    <col className="w-9" />
                    <col />
                    <col />
                    <col className="w-44" />
                    <col className="w-20" />
                    <col className="w-16" />
                    <col className="w-72" />
                    <col className="w-44" />
                  </colgroup>
                  <thead className="sticky top-0 z-10 border-b bg-card">
                    <tr>
                      <th className={HEAD}>
                        <TriBox
                          state={columnState(shownRows, ticked("selected"))}
                          label="Select all"
                          onChange={(on) => setSelectedKeys(shownRows.map((r) => r.key), on)}
                        />
                      </th>
                      <th className={HEAD}>Subtitle</th>
                      <th className={HEAD}>Video</th>
                      <th className={HEAD} title="Used for the sync and for playing in mpv">
                        Audio
                      </th>
                      <th className={HEAD}>
                        <span className="flex items-center gap-1.5">
                          <TriBox
                            state={columnState(workable, ticked("hi"))}
                            label="Remove HI for all"
                            disabled={workable.length === 0}
                            onChange={(on) => setIntent(workable.map((r) => r.key), { hi: on })}
                          />
                          HI
                        </span>
                      </th>
                      <th className={HEAD}>
                        <span className="flex items-center gap-1.5">
                          <TriBox
                            state={columnState(syncable, ticked("sync"))}
                            label="Sync all"
                            disabled={syncable.length === 0}
                            onChange={(on) => setIntent(syncable.map((r) => r.key), { sync: on })}
                          />
                          Sync
                        </span>
                      </th>
                      <th className={HEAD}>Status</th>
                      <th className={HEAD}>
                        <span className="sr-only">Actions</span>
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {/* The sections wait for the saved collapsed state, so they do not open and shut (D160). */}
                    {collapse.ready && (
                      <>
                        {groups.movies.length > 0 && sectionLine(MOVIES_SECTION, "Movies", groups.movies.length)}
                        {groups.movies.length > 0 && !collapse.collapsed.has(MOVIES_SECTION) && groups.movies.map(rowLine)}
                        {groups.series.map((show) => (
                          <Fragment key={show.id}>
                            {sectionLine(show.id, show.name, show.count)}
                            {!collapse.collapsed.has(show.id) &&
                              show.seasons.map((season) => (
                                <Fragment key={season.id}>
                                  {sectionLine(season.id, seasonLabel(season.season), season.rows.length, 2)}
                                  {!collapse.collapsed.has(season.id) && season.rows.map(rowLine)}
                                </Fragment>
                              ))}
                          </Fragment>
                        ))}
                        {groups.loose.length > 0 && sectionLine(NO_VIDEO_SECTION, "Without a video", groups.loose.length)}
                        {groups.loose.length > 0 && !collapse.collapsed.has(NO_VIDEO_SECTION) && groups.loose.map(rowLine)}
                      </>
                    )}
                  </tbody>
                </table>
              </div>
            </ContextMenuTrigger>
            {/* A row that left the list while the menu was open gets no actions. */}
            {menuRow !== undefined && (
              <ContextMenuContent className="min-w-52">
                <ContextMenuEntries entries={menuRows.length > 1 ? multiRowMenu(menuRows) : rowMenu(menuRow)} />
              </ContextMenuContent>
            )}
          </ContextMenu>
          <div className="flex h-11 shrink-0 items-center gap-x-4 border-t px-3 text-xs text-muted-foreground">
            <span className="tabular-nums">
              <b className="font-semibold text-foreground">{counts.subtitles}</b> subtitles
            </span>
            <span className="tabular-nums">
              <b className="font-semibold text-foreground">{counts.processed}</b> processed
            </span>
            {counts.active > 0 && (
              <span className="tabular-nums">
                <b className="font-semibold text-foreground">{counts.active}</b> waiting or running
              </span>
            )}
            {counts.errors > 0 && (
              <span className="tabular-nums text-destructive">
                <b className="font-semibold">{counts.errors}</b> {counts.errors === 1 ? "error" : "errors"}
              </span>
            )}
            <span className="flex-1" />
            {selected.size > 0 ? (
              <>
                <span className="tabular-nums">
                  <b className="font-semibold text-foreground">{selected.size}</b> selected
                </span>
                <Button size="sm" variant="ghost" className="h-7 px-2 text-xs" onClick={batch.clearSelection}>
                  Clear selection
                </Button>
              </>
            ) : (
              <span className="flex items-center gap-1.5">
                <Info className="h-3.5 w-3.5" aria-hidden />
                Double-click or “Edit” opens a subtitle · Shift+click selects or ticks a range · Ctrl+click adds a row to the selection
              </span>
            )}
          </div>
        </>
      )}
      </div>
      )}

      {comparing !== null && compareFile !== undefined && compareFirst !== undefined && compareList.length > 1 && (
        <CompareCuesDialog
          key={`${comparing.path}:${comparing.a}:${comparing.b}`}
          path={comparing.path}
          fileName={compareFile.name}
          tracks={compareList}
          first={compareFirst}
          second={comparing.b}
          onClose={() => setComparing(null)}
        />
      )}

      {previewRow !== null && (
        <HiPreviewDialog
          row={previewRow}
          canRemove={
            isLocked(previewRow.path)
              ? "The video waits for or is in a remux, Quick-Edit or audio merge."
              : previewBusy
                ? "It is already waiting or being processed."
                : null
          }
          onRemove={() => {
            void batch.process([{ path: previewRow.path, trackId: previewRow.trackId, removeHi: true, sync: null }]);
            setPreviewKey(null);
          }}
          onOpenRules={() => {
            setPreviewKey(null);
            actions.openHiRules();
          }}
          onClose={() => setPreviewKey(null)}
        />
      )}

      {removing !== null && (
        <RemoveSubtitlesDialog
          subtitles={removing}
          onConfirm={() => actions.remove(removing.map(subtitleRef))}
          onClose={() => setRemoving(null)}
        />
      )}
      {restoring !== null && (
        <RemoveSubtitlesDialog
          subtitles={restoring}
          restore
          onConfirm={() => actions.restore(restoring.map(subtitleRef))}
          onClose={() => setRestoring(null)}
        />
      )}
    </section>
  );
}

