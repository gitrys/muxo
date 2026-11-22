import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Captions,
  CircleAlert,
  FilePlus,
  FileQuestion,
  FolderOpen,
  FolderPlus,
  LoaderCircle,
  RefreshCw,
  Shuffle,
  TriangleAlert,
  Wrench,
  X,
} from "lucide-react";
import {
  JOB_KINDS,
  commands,
  type Job_Serialize,
  type LibraryFile_Serialize,
  type MoveDirection,
  type TrackChange_Deserialize,
} from "@/bindings";
import { APP_PANEL_ID, AppTabs, tabId, type AppTab } from "@/components/app-tabs";
import { AnalysisStatus, isActive, latestAnalysis } from "@/components/analysis-status";
import { CopyButton } from "@/components/copy-button";
import { FileList } from "@/components/file-list";
import { FileOriginalLanguage, OriginalLanguagePicker } from "@/components/original-language-picker";
import { FileRemuxNotice, QuickEditButton, RemuxBanner, RemuxBar } from "@/components/remux-status";
import { SettingsView, type SettingsPage } from "@/components/settings/settings-view";
import { TmdbMatchRow } from "@/components/tmdb-match";
import { Toaster } from "@/components/toaster";
import { TmdbKeyHint, TmdbStatus } from "@/components/tmdb-status";
import { ToolsPanel } from "@/components/tools-panel";
import { TrackTable } from "@/components/track-table";
import { Button } from "@/components/ui/button";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useRemux } from "@/hooks/use-remux";
import { useRules } from "@/hooks/use-rules";
import { useAppearance } from "@/hooks/use-appearance";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import { choicesForFiles, sharedSetting } from "@/lib/original-language";
import {
  describeRemuxFinished,
  isRemuxing,
  latestRemuxJobs,
  needsReview,
  quickEditable,
  remuxBatch,
  remuxOf,
  type FileRemux,
} from "@/lib/remux-jobs";
import { showToast } from "@/lib/toasts";
import { EMPTY_SELECTION, pruneSelection, type MultiSelection } from "@/lib/selection";
import { cn } from "@/lib/utils";

/**
 * Main window with its tabs (D26): Main has the file list (added by dialog or drop, kept across
 * restarts) and the track table, Settings the rules, full width. The footer of Main still shows
 * the measurements of the feasibility test (D14).
 */
export default function App() {
  const library = useLibrary();
  const { files, error, analysisMs, addPaths } = library;
  const [tab, setTab] = useState<AppTab>("main");
  const [view, setView] = useState<"files" | "tools">("files");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [rawSelection, setSelection] = useState<MultiSelection>(EMPTY_SELECTION);
  // Whether the detail pane is empty now, read after an add (ta_01).
  const nothingSelected = useRef(true);
  useEffect(() => {
    nothingSelected.current = selectedPath === null && rawSelection.ids.size === 0;
  }, [selectedPath, rawSelection]);
  // After adding, the first new file is shown, unless the user already looks at one (ta_01).
  const showAdded = useCallback((first: string | null) => {
    if (first === null || !nothingSelected.current) return;
    setView("files");
    setSelectedPath(first);
    setSelection({ ids: new Set(), anchor: first });
  }, []);
  // Dropped files are shown where they land: in the file list of Main.
  const addDropped = useCallback(
    (paths: string[]) => {
      setTab("main");
      void addPaths(paths).then(showAdded);
    },
    [addPaths, showAdded],
  );
  const drop = useFileDrop(addDropped);
  const tools = useTools();
  const jobs = useJobs();
  useRecheckAfterInstall(jobs.jobs, tools.check);
  const rules = useRules();
  const tmdb = useTmdb();
  const appearance = useAppearance();
  // The hint about a missing TMDB key, until dismissed in this session.
  const [tmdbHintDismissed, setTmdbHintDismissed] = useState(false);
  // Kept here, so the chosen settings page stays when the tab changes.
  const [settingsPage, setSettingsPage] = useState<SettingsPage>("profiles");
  const [renderMs, setRenderMs] = useState<number | null>(null);
  const version = useAppVersion();

  const selected = files.find((file) => file.path === selectedPath) ?? null;
  const analysisJob = latestAnalysis(jobs.jobs);
  // Without the job system (jobs.error) the analysis runs on a thread and cannot be watched.
  const analysing = isActive(analysisJob) || jobs.error !== null;
  const pendingCount = files.filter((f) => f.status.status === "pending").length;
  // Removed files leave the selection (derived, so no extra state update is needed).
  const selection = useMemo(
    () => pruneSelection(rawSelection, new Set(files.map((f) => f.path))),
    [rawSelection, files],
  );
  const trackCount = files.reduce(
    (sum, file) => sum + (file.status.status === "ready" ? file.status.tracks.length : 0),
    0,
  );
  const remux = useRemux();
  const { openOutputDir } = remux;
  const openOutput = useCallback(() => void openOutputDir(), [openOutputDir]);
  useRemuxFinished(jobs.jobs, files, remux.outputDir, openOutput);
  // Done files are hidden by default, as in the old app (Inventar 1.4); not kept across starts.
  const [showDone, setShowDone] = useState(false);
  // Only the files that need review are listed (ta_01); set from the list or the bar.
  const [onlyReview, setOnlyReview] = useState(false);
  const remuxJobs = useMemo(() => latestRemuxJobs(jobs.jobs), [jobs.jobs]);
  const remuxOfFile = (file: LibraryFile_Serialize) => remuxOf(file, remuxJobs.get(file.path));
  // What the remux button takes: the selected files, else every file that is ready.
  const remuxSelected = selection.ids.size > 1;
  const remuxTargets = remuxSelected
    ? files.filter((f) => selection.ids.has(f.path))
    : files.filter((f) => f.status.status === "ready" && f.remuxed === null && !isRemuxing(remuxOfFile(f)));
  const remuxCount = remuxSelected ? selection.ids.size : remuxTargets.length;
  const reviewCount = remuxTargets.filter(needsReview).length;

  function changeSelection(path: string | null, next: MultiSelection) {
    // Time until the next frame is painted with the new table (two frames: commit, then paint).
    const start = performance.now();
    setView("files");
    setSelectedPath(path);
    setSelection(next);
    requestAnimationFrame(() => requestAnimationFrame(() => setRenderMs(performance.now() - start)));
  }

  return (
    <div className="relative flex h-screen flex-col">
      {drop.dragging && (
        <div
          className="pointer-events-none absolute inset-2 z-10 flex items-center justify-center rounded-xl border-2 border-dashed border-primary bg-background/85"
          aria-hidden
        >
          <span className="flex items-center gap-2 text-base font-semibold text-primary">
            <FolderPlus className="h-5 w-5" />
            Drop files or folders to add them
          </span>
        </div>
      )}

      <header className="flex min-h-12 items-center gap-3 border-b bg-card px-4">
        <h1 className="text-base font-bold leading-tight">Muxo</h1>
        {version && <span className="text-xs text-muted-foreground tabular-nums">{version}</span>}
        <AppTabs current={tab} settingsChanged={rules.changed} onChange={setTab} />
        {tab === "main" && (
          <div className="ml-auto flex items-center gap-2 py-2">
            <Button
              size="sm"
              variant="ghost"
              aria-pressed={view === "tools"}
              onClick={() => setView(view === "tools" ? "files" : "tools")}
              className={cn(view === "tools" && "bg-accent")}
            >
              <ToolsIcon checking={tools.checking && tools.status === null} missing={tools.missing.length > 0} warning={tools.hasWarning} />
              {tools.missing.length > 0 ? "Tools missing" : "Tools"}
            </Button>
            <Button size="sm" variant="outline" onClick={() => void library.addFiles().then(showAdded)}>
              <FilePlus aria-hidden />
              Add files
            </Button>
            <Button size="sm" onClick={() => void library.addFolder().then(showAdded)}>
              <FolderPlus aria-hidden />
              Add folder
            </Button>
          </div>
        )}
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
            <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => setTab("settings")}>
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

      {/* What concerns the file list shows with it, in Main only. */}
      {tab === "main" && (
        <>
          <AnalysisStatus
            job={analysisJob}
            pending={pendingCount}
            onCancel={(id) => void jobs.cancelJob(id)}
            onRetry={(id) => void jobs.retryJob(id)}
          />

          <RemuxBanner jobs={jobs.jobs} onCancel={(id) => void jobs.cancelJob(id)} />

          <TmdbStatus
            jobs={jobs.jobs}
            onCancel={(id) => void jobs.cancelJob(id)}
            onRetry={(id) => void jobs.retryJob(id)}
          />

          {tmdb.status?.state === "none" && files.length > 0 && !tmdbHintDismissed && (
            <TmdbKeyHint
              onOpenSettings={() => {
                setSettingsPage("tmdb");
                setTab("settings");
              }}
              onDismiss={() => setTmdbHintDismissed(true)}
            />
          )}

          {remux.error && (
            <div
              role="alert"
              className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
            >
              <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
              <span className="min-w-0 flex-1 select-text">{remux.error}</span>
              <CopyButton text={remux.error} />
            </div>
          )}

          {tools.missing.length > 0 && view !== "tools" && (
            <div
              role="status"
              className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
            >
              <TriangleAlert className="h-4 w-4 shrink-0 text-warning" aria-hidden />
              <span>
                Missing tools:{" "}
                {tools.missing.map((pkg) => `${pkg.name} (${pkg.programs.join(", ")})`).join("; ")}. Files
                cannot be analysed or changed completely without them.
              </span>
              <Button size="sm" variant="outline" className="ml-auto shrink-0" onClick={() => setView("tools")}>
                Show tools
              </Button>
            </div>
          )}

          {error && (
            <div
              role="alert"
              className="mx-4 mt-3 flex items-center gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
            >
              <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
              <span className="min-w-0 flex-1 select-text">{error}</span>
              <CopyButton text={error} />
            </div>
          )}
        </>
      )}

      <div role="tabpanel" id={APP_PANEL_ID} aria-labelledby={tabId(tab)} className="flex min-h-0 flex-1">
        {/* Hidden, not unmounted, in Settings: the list keeps its scroll position. */}
        <aside className={cn("flex w-80 shrink-0 flex-col border-r", tab !== "main" && "hidden")} aria-label="File list">
          <FileList
            files={files}
            current={selectedPath}
            selection={selection}
            onChange={changeSelection}
            onRemove={(paths) => void library.removeFiles(paths)}
            analysing={analysing}
            remuxJobs={remuxJobs}
            showDone={showDone}
            onToggleShowDone={() => setShowDone((shown) => !shown)}
            onClearDone={(paths) => void library.clearDone(paths)}
            onlyReview={onlyReview}
            onToggleOnlyReview={() => setOnlyReview((only) => !only)}
          />
        </aside>
        <main
          className="min-w-0 flex-1 overflow-auto"
          aria-label={tab === "settings" ? "Settings" : view === "tools" ? "Tools" : "File details"}
        >
          {tab === "settings" ? (
            <SettingsView
              rules={rules}
              tmdb={tmdb}
              tools={tools}
              appearance={appearance}
              page={settingsPage}
              onPage={setSettingsPage}
            />
          ) : view === "tools" ? (
            <ToolsPanel
              status={tools.status}
              checking={tools.checking}
              error={tools.error}
              onCheck={() => void tools.check()}
              onOpenSettings={() => {
                setSettingsPage("tools");
                setTab("settings");
              }}
              jobs={jobs.jobs}
              actionError={jobs.actionError}
              onInstall={(pkg) => void jobs.installTool(pkg)}
              onCancel={(id) => void jobs.cancelJob(id)}
              onRetry={(id) => void jobs.retryJob(id)}
            />
          ) : selection.ids.size > 1 ? (
            <SelectionDetails
              files={files.filter((file) => selection.ids.has(file.path))}
              onSetOriginal={(language) => library.setOriginalLanguage([...selection.ids], language)}
              onReanalyze={() => void library.reanalyzeFiles([...selection.ids])}
              quickEditCount={quickEditable(files.filter((file) => selection.ids.has(file.path)), remuxJobs).length}
              onQuickEdit={() => void remux.quickEdit([...selection.ids])}
              onRemove={() => void library.removeFiles([...selection.ids])}
              onClear={() => setSelection({ ids: new Set(), anchor: selection.anchor })}
            />
          ) : (
            <FileDetails
              file={selected}
              remux={selected === null ? null : remuxOfFile(selected)}
              onRemux={(path) => void remux.remux([path])}
              onQuickEdit={(path) => void remux.quickEdit([path])}
              onCancelJob={(id) => void jobs.cancelJob(id)}
              onRetryJob={(id) => void jobs.retryJob(id)}
              onRevealRemuxed={(path) => void remux.revealRemuxed(path)}
              tmdb={tmdb}
              removedCollapsed={appearance.appearance?.removedTracks === "collapsed"}
              onOpenTmdbSettings={() => {
                setSettingsPage("tmdb");
                setTab("settings");
              }}
              analysing={analysing}
              onSetOriginal={library.setOriginalLanguage}
              onSetSeriesOriginal={library.setSeriesOriginalLanguage}
              onEditTrack={library.editTrack}
              onMoveTrack={(path, trackId, direction) => void library.moveTrack(path, trackId, direction)}
              onRevertEdits={(path, trackId) => void library.revertEdits(path, trackId)}
              onReanalyze={(path) => void library.reanalyzeFiles([path])}
              onReveal={(path) => void library.revealFile(path)}
              onRemove={(path) => void library.removeFiles([path])}
              onAddSubtitles={(path) => void library.addSubtitles(path)}
              onRemoveSubtitle={(path, trackId) => void library.removeSubtitle(path, trackId)}
            />
          )}
        </main>
      </div>

      {tab === "main" && (
        <RemuxBar
          outputDir={remux.outputDir}
          count={remuxCount}
          reviewCount={reviewCount}
          selected={remuxSelected}
          oneOpen={!remuxSelected && selected !== null && view === "files"}
          onReview={() => {
            setOnlyReview(true);
            setView("files");
          }}
          onChooseOutputDir={() => void remux.chooseOutputDir()}
          onOpenOutputDir={() => void remux.openOutputDir()}
          onRemux={() => void remux.remux(remuxSelected ? [...selection.ids] : null)}
          measurements={
            <>
              <span>{files.length} files</span>
              <span aria-hidden>·</span>
              <span>{trackCount} tracks</span>
              <span aria-hidden>·</span>
              <span>Analysis: {analysisMs === null ? "–" : `${Math.round(analysisMs)} ms`}</span>
              <span aria-hidden>·</span>
              <span>Table shown after: {renderMs === null ? "–" : `${Math.round(renderMs)} ms`}</span>
            </>
          }
        />
      )}
      <Toaster />
    </div>
  );
}

/** Several files selected: what can be done with all of them. */
function SelectionDetails({
  files,
  onSetOriginal,
  onReanalyze,
  quickEditCount,
  onQuickEdit,
  onRemove,
  onClear,
}: {
  files: LibraryFile_Serialize[];
  onSetOriginal: (language: string | null) => Promise<string | null>;
  onReanalyze: () => void;
  /** Selected files Quick-Edit can write now; the others are skipped with the reason. */
  quickEditCount: number;
  onQuickEdit: () => void;
  onRemove: () => void;
  onClear: () => void;
}) {
  const count = files.length;
  return (
    <div className="flex flex-col gap-3 p-4">
      <h2 className="text-base font-bold tabular-nums">{count} files selected</h2>
      <p className="text-sm text-muted-foreground">
        Ctrl+click adds or removes a file, Shift+click selects a range, Esc clears the selection.
      </p>
      <section className="flex flex-col gap-1.5">
        <h3 className="text-2xs font-semibold uppercase tracking-wider text-muted-foreground">
          Original language of {count} files
        </h3>
        <OriginalLanguagePicker
          label={`Original language of ${count} files`}
          choices={choicesForFiles(files)}
          current={sharedSetting(files)}
          onSet={onSetOriginal}
        />
      </section>
      <div className="flex flex-wrap gap-2">
        <Button size="sm" variant="outline" onClick={onReanalyze}>
          <RefreshCw aria-hidden />
          Re-analyse {count} files
        </Button>
        <QuickEditButton quickEdit={null} count={quickEditCount} disabled={false} onConfirm={onQuickEdit} />
        <Button size="sm" variant="outline" onClick={onRemove}>
          <X aria-hidden />
          Remove {count} files from list
        </Button>
        <Button size="sm" variant="ghost" onClick={onClear}>
          Clear selection
        </Button>
      </div>
    </div>
  );
}

type FileDetailsProps = {
  file: LibraryFile_Serialize | null;
  /** Where the file stands with its remux (D27). */
  remux: FileRemux;
  onRemux: (path: string) => void;
  /** Writes the proposal into the file itself (Quick-Edit, D28). */
  onQuickEdit: (path: string) => void;
  onCancelJob: (id: number) => void;
  onRetryJob: (id: number) => void;
  onRevealRemuxed: (path: string) => void;
  /** The TMDB match and its correction (D29, 6b). */
  tmdb: ReturnType<typeof useTmdb>;
  onOpenTmdbSettings: () => void;
  /** The removed tracks start collapsed (D32). */
  removedCollapsed: boolean;
  analysing: boolean;
  onSetOriginal: (paths: string[], language: string | null) => Promise<string | null>;
  onSetSeriesOriginal: (seriesKey: string, language: string | null) => Promise<string | null>;
  onEditTrack: (path: string, trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  onMoveTrack: (path: string, trackId: number, direction: MoveDirection) => void;
  onRevertEdits: (path: string, trackId: number | null) => void;
  onReanalyze: (path: string) => void;
  onReveal: (path: string) => void;
  onRemove: (path: string) => void;
  /** Subtitle files added to the video (D34). */
  onAddSubtitles: (path: string) => void;
  onRemoveSubtitle: (path: string, trackId: number) => void;
};

/** The selected file: its path with actions, its original language, then its tracks or why there are none. */
function FileDetails({
  file,
  remux,
  onRemux,
  onQuickEdit,
  onCancelJob,
  onRetryJob,
  onRevealRemuxed,
  tmdb,
  onOpenTmdbSettings,
  removedCollapsed,
  analysing,
  onSetOriginal,
  onSetSeriesOriginal,
  onEditTrack,
  onMoveTrack,
  onRevertEdits,
  onReanalyze,
  onReveal,
  onRemove,
  onAddSubtitles,
  onRemoveSubtitle,
}: FileDetailsProps) {
  if (!file) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        Select a file to see its tracks.
      </p>
    );
  }
  const locked = isRemuxing(remux);
  return (
    <div className="flex flex-col">
      <div className="flex items-center gap-2 border-b px-4 py-2">
        <span className="min-w-0 flex-1 truncate select-text text-xs text-muted-foreground" title={file.path}>
          {file.path}
        </span>
        <Button
          size="sm"
          className="shrink-0"
          onClick={() => onRemux(file.path)}
          disabled={file.status.status !== "ready" || locked}
        >
          <Shuffle aria-hidden />
          {remux?.kind === "done" ? "Remux again" : "Remux"}
        </Button>
        {file.status.status === "ready" && (
          <QuickEditButton
            // A new file starts without a pending question.
            key={file.path}
            quickEdit={file.status.proposal.quickEdit}
            disabled={locked}
            onConfirm={() => onQuickEdit(file.path)}
          />
        )}
        <Button
          size="sm"
          variant="outline"
          className="shrink-0"
          onClick={() => onReanalyze(file.path)}
          // A pending file waits for its analysis already (a stopped one is retried in the job);
          // one in a remux is locked until the remux ends.
          disabled={file.status.status === "pending" || locked}
        >
          <RefreshCw aria-hidden />
          Re-analyse
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="shrink-0"
          onClick={() => onAddSubtitles(file.path)}
          // The file is changed by adding: not while it waits for or is in a remux.
          disabled={file.status.status === "missing" || locked}
        >
          <Captions aria-hidden />
          Add subtitle…
        </Button>
        <Button
          size="sm"
          variant="outline"
          className="shrink-0"
          onClick={() => onReveal(file.path)}
          disabled={file.status.status === "missing"}
        >
          <FolderOpen aria-hidden />
          Show in folder
        </Button>
        <Button size="sm" variant="outline" className="shrink-0" onClick={() => onRemove(file.path)}>
          <X aria-hidden />
          Remove from list
        </Button>
      </div>
      <FileOriginalLanguage
        // Each file starts with its own scope (this file or its series).
        key={file.path}
        file={file}
        onSetFile={onSetOriginal}
        onSetSeries={onSetSeriesOriginal}
      />
      <TmdbMatchRow file={file} tmdb={tmdb} onOpenSettings={onOpenTmdbSettings} />
      {file.editNotice && (
        <div
          role="status"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span>{file.editNotice}</span>
        </div>
      )}
      <FileRemuxNotice
        remux={remux}
        onCancel={onCancelJob}
        onRetry={onRetryJob}
        onReveal={() => onRevealRemuxed(file.path)}
      />
      <FileContent
        file={file}
        locked={locked}
        removedCollapsed={removedCollapsed}
        analysing={analysing}
        onEdit={(trackId, change) => onEditTrack(file.path, trackId, change)}
        onMove={(trackId, direction) => onMoveTrack(file.path, trackId, direction)}
        onRevert={(trackId) => onRevertEdits(file.path, trackId)}
        onRemoveExternal={(trackId) => onRemoveSubtitle(file.path, trackId)}
      />
    </div>
  );
}

type FileContentProps = {
  file: LibraryFile_Serialize;
  /** The file waits for or is in a remux: the tracks are shown but not usable. */
  locked: boolean;
  removedCollapsed: boolean;
  analysing: boolean;
  onEdit: (trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  onMove: (trackId: number, direction: MoveDirection) => void;
  onRevert: (trackId: number | null) => void;
  onRemoveExternal: (trackId: number) => void;
};

function FileContent({
  file,
  locked,
  removedCollapsed,
  analysing,
  onEdit,
  onRevert,
  onMove,
  onRemoveExternal,
}: FileContentProps) {
  switch (file.status.status) {
    case "missing":
      return (
        <div
          role="status"
          className="m-4 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <FileQuestion className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span className="flex flex-col gap-0.5">
            <span className="font-semibold">{file.name} was not found</span>
            <span className="text-muted-foreground">
              It is no longer at this path. Put it back and choose Re-analyse, or remove it from the list.
            </span>
          </span>
        </div>
      );
    case "pending":
      return analysing ? (
        <p className="flex items-center gap-2 px-4 py-10 text-sm text-muted-foreground">
          <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
          Analysing {file.name}…
        </p>
      ) : (
        <p className="px-4 py-10 text-sm text-muted-foreground">
          {file.name} is not analysed yet. Retry the analysis above, or restart Muxo.
        </p>
      );
    case "failed":
      return (
        <div
          role="alert"
          className="m-4 flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex flex-col gap-0.5">
            <span className="font-semibold">{file.name} could not be analysed</span>
            <span className="select-text text-muted-foreground">{file.status.error.message}</span>
          </span>
          <CopyButton text={file.status.error.message} className="ml-auto" />
        </div>
      );
    case "ready":
      return (
        <TrackTable
          // A new file starts with all reasons collapsed.
          key={file.path}
          fileName={file.name}
          tracks={file.status.tracks}
          proposal={file.status.proposal}
          onChange={onEdit}
          onRevert={onRevert}
          onMove={onMove}
          locked={locked}
          removedCollapsed={removedCollapsed}
          onRemoveExternal={onRemoveExternal}
        />
      );
  }
}

/**
 * Tells when a remux batch ended (ta_01): its files leave the list (done ones are hidden), so a
 * message says what was written where, with "Open folder". Only for batches seen running in this
 * session, so a start does not repeat old ones.
 */
function useRemuxFinished(
  jobs: Job_Serialize[],
  files: LibraryFile_Serialize[],
  outputDir: string | null,
  onOpen: () => void,
) {
  const running = useRef<number[] | null>(null);
  useEffect(() => {
    const batch = remuxBatch(jobs);
    if (batch !== null) {
      running.current = batch.ids;
      return;
    }
    const ids = running.current;
    if (ids === null) return;
    running.current = null;
    const ended = jobs.filter((job) => ids.includes(job.id));
    if (ended.length === 0) return;
    const finished = describeRemuxFinished(ended, files, outputDir);
    showToast(
      finished.text,
      finished.warning ? "warning" : "info",
      finished.wrote && outputDir !== null ? { label: "Open folder", run: onOpen } : undefined,
    );
  }, [jobs, files, outputDir, onOpen]);
}

/** Checks the tools again whenever a tool installation job newly succeeds. */
function useRecheckAfterInstall(jobs: Job_Serialize[], check: () => void) {
  const succeeded = jobs
    .filter((job) => job.kind === JOB_KINDS.toolInstall && job.state === "succeeded")
    .map((job) => job.id);
  const key = succeeded.join(",");
  const seen = useRef<Set<number>>(new Set());

  useEffect(() => {
    const ids = key === "" ? [] : key.split(",").map(Number);
    const fresh = ids.some((id) => !seen.current.has(id));
    seen.current = new Set(ids);
    if (fresh) check();
  }, [key, check]);
}

/** Tool state at a glance; the button text says the same in words. */
function ToolsIcon({ checking, missing, warning }: { checking: boolean; missing: boolean; warning: boolean }) {
  if (checking) return <LoaderCircle className="animate-spin" aria-hidden />;
  if (missing) return <CircleAlert className="text-destructive" aria-hidden />;
  if (warning) return <TriangleAlert className="text-warning" aria-hidden />;
  return <Wrench aria-hidden />;
}

function useAppVersion(): string | null {
  const [version, setVersion] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    commands
      .appInfo()
      .then((result) => {
        if (active && result.status === "ok") setVersion(result.data.version);
      })
      // The version is only informative; the file list reports a missing backend itself.
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);
  return version;
}
