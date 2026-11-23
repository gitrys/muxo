import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CircleAlert, FilePlus, FolderPlus, FolderTree, LoaderCircle, TriangleAlert, Wrench } from "lucide-react";
import { APP_VERSION, type LibraryFile_Serialize } from "@/bindings";
import { APP_PANEL_ID, AppTabs, tabId, type AppTab } from "@/components/app-tabs";
import { AnalysisStatus, isActive, latestAnalysis } from "@/components/analysis-status";
import { CopyButton } from "@/components/copy-button";
import { FileDetails, SelectionDetails, type FileActions } from "@/components/file-details";
import { FileList } from "@/components/file-list";
import { FolderRail } from "@/components/folder-sidebar/folder-rail";
import { FolderSidebar } from "@/components/folder-sidebar/folder-sidebar";
import { RemuxBanner, RemuxBar } from "@/components/remux-status";
import { SettingsView, type SettingsPage } from "@/components/settings/settings-view";
import { Toaster } from "@/components/toaster";
import { TmdbKeyHint, TmdbStatus } from "@/components/tmdb-status";
import { ToolsPanel } from "@/components/tools-panel";
import { Button } from "@/components/ui/button";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useFolderSidebar } from "@/hooks/use-folder-sidebar";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useRecheckAfterInstall } from "@/hooks/use-recheck-after-install";
import { useRemux } from "@/hooks/use-remux";
import { useRemuxFinished } from "@/hooks/use-remux-finished";
import { useRules } from "@/hooks/use-rules";
import { useAppearance } from "@/hooks/use-appearance";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import { isRemuxing, latestRemuxJobs, needsReview, quickEditable, remuxOf } from "@/lib/remux-jobs";
import { EMPTY_SELECTION, forgetRemoved, removedPaths, type MultiSelection } from "@/lib/selection";
import { cn } from "@/lib/utils";

/**
 * Main window with its tabs (D26): Main has the file list (added by dialog or drop, kept across
 * restarts) and the track table, Settings the rules, full width. The footer of Main still shows
 * the measurements of the feasibility test (D14).
 */
export default function App() {
  const library = useLibrary();
  const folders = useFolderSidebar();
  const { files, error, analysisMs, addPaths } = library;
  const [tab, setTab] = useState<AppTab>("main");
  const [view, setView] = useState<"files" | "tools">("files");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [selection, setSelection] = useState<MultiSelection>(EMPTY_SELECTION);
  // Files that left the list leave the current file and the selection, in the state itself, not
  // only when shown: else they came back selected when added again, and an add did not show the
  // first new file because something still counted as selected (ta_01, D35).
  const [listedFiles, setListedFiles] = useState(files);
  if (listedFiles !== files) {
    setListedFiles(files);
    const kept = forgetRemoved(selectedPath, selection, removedPaths(listedFiles, files));
    if (kept.current !== selectedPath) setSelectedPath(kept.current);
    if (kept.selection !== selection) setSelection(kept.selection);
  }
  // Whether the detail pane is empty now, read after an add (ta_01).
  const nothingSelected = useRef(true);
  useEffect(() => {
    nothingSelected.current = selectedPath === null && selection.ids.size === 0;
  }, [selectedPath, selection]);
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

  const selected = files.find((file) => file.path === selectedPath) ?? null;
  const analysisJob = latestAnalysis(jobs.jobs);
  // Without the job system (jobs.error) the analysis runs on a thread and cannot be watched.
  const analysing = isActive(analysisJob) || jobs.error !== null;
  const pendingCount = files.filter((f) => f.status.status === "pending").length;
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
  const fileActions: FileActions = {
    remux: (path) => void remux.remux([path]),
    quickEdit: (path) => void remux.quickEdit([path]),
    cancelJob: (id) => void jobs.cancelJob(id),
    retryJob: (id) => void jobs.retryJob(id),
    revealRemuxed: (path) => void remux.revealRemuxed(path),
    openTmdbSettings: () => {
      setSettingsPage("tmdb");
      setTab("settings");
    },
    setOriginal: library.setOriginalLanguage,
    setSeriesOriginal: library.setSeriesOriginalLanguage,
    editTrack: library.editTrack,
    moveTrack: (path, trackId, direction) => void library.moveTrack(path, trackId, direction),
    revertEdits: (path, trackId) => void library.revertEdits(path, trackId),
    reanalyze: (path) => void library.reanalyzeFiles([path]),
    reveal: (path) => void library.revealFile(path),
    remove: (path) => void library.removeFiles([path]),
    addSubtitles: (path) => void library.addSubtitles(path),
    removeSubtitle: (path, trackId) => void library.removeSubtitle(path, trackId),
  };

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
        {/* From the bindings, so it is there at the first paint and nothing shifts. */}
        <span className="text-xs text-muted-foreground tabular-nums">{APP_VERSION}</span>
        <AppTabs current={tab} settingsChanged={rules.changed} onChange={setTab} />
        {tab === "main" && (
          <div className="ml-auto flex items-center gap-2 py-2">
            <Button
              size="sm"
              variant="ghost"
              aria-pressed={folders.sidebar.open}
              onClick={() => folders.setOpen(!folders.sidebar.open)}
              title={folders.sidebar.open ? "Fold the folder sidebar in" : "Show the folder sidebar"}
              className={cn(folders.sidebar.open && "bg-accent")}
            >
              <FolderTree aria-hidden />
              Folders
            </Button>
            <Button
              size="sm"
              variant="ghost"
              aria-pressed={view === "tools"}
              onClick={() => setView(view === "tools" ? "files" : "tools")}
              // The label stays "Tools", so nothing shifts once the check is done; what is missing
              // shows in the icon, here and in the "Missing tools" banner.
              title={tools.missing.length > 0 ? "Tools missing" : undefined}
              className={cn(view === "tools" && "bg-accent")}
            >
              <ToolsIcon checking={tools.checking && tools.status === null} missing={tools.missing.length > 0} warning={tools.hasWarning} />
              Tools
              {tools.missing.length > 0 && <span className="sr-only">(missing)</span>}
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
        {/* The folder sidebar (D37), folded in to a narrow rail when closed; hidden, not unmounted, in Settings. */}
        {folders.sidebar.open ? (
          <FolderSidebar state={folders} hidden={tab !== "main"} />
        ) : (
          tab === "main" && (
            <FolderRail favorites={folders.favorites} onExpand={() => folders.setOpen(true)} onOpenFavorite={folders.openOn} />
          )
        )}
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
              tmdb={tmdb}
              removedCollapsed={appearance.appearance?.removedTracks === "collapsed"}
              analysing={analysing}
              actions={fileActions}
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

/** Tool state at a glance; the button text says the same in words. */
function ToolsIcon({ checking, missing, warning }: { checking: boolean; missing: boolean; warning: boolean }) {
  if (checking) return <LoaderCircle className="animate-spin" aria-hidden />;
  if (missing) return <CircleAlert className="text-destructive" aria-hidden />;
  if (warning) return <TriangleAlert className="text-warning" aria-hidden />;
  return <Wrench aria-hidden />;
}
