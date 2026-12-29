import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { FolderPlus } from "lucide-react";
import { type LibraryFile_Serialize } from "@/bindings";
import { FileListAside } from "@/components/file-list-aside";
import { APP_PANEL_ID, TABS, tabId } from "@/components/app-tabs";
import { UsageView } from "@/components/usage-view";
import { useUsageTracking } from "@/hooks/use-usage-tracking";
import { AppDragPreview } from "@/components/app-drag-preview";
import { FileDetails, SelectionDetails } from "@/components/file-details";
import { FileList } from "@/components/file-list";
import { OnlineSubtitlesTab, type OnlineRequest } from "@/components/online-subtitles/online-subtitles-tab";
import { AudioSyncTab } from "@/components/audio-sync/audio-sync-tab";
import { FolderRail } from "@/components/folder-sidebar/folder-rail";
import { FolderSidebar, type SidebarTargets } from "@/components/folder-sidebar/folder-sidebar";
import { PowerCountdown } from "@/components/power-countdown";
import { RemuxBar } from "@/components/remux-status";
import { SettingsView } from "@/components/settings/settings-view";
import { Toaster } from "@/components/toaster";
import { ToolsPanel } from "@/components/tools-panel";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useFolderSidebar } from "@/hooks/use-folder-sidebar";
import { useJobs } from "@/hooks/use-jobs";
import { useLastWrite } from "@/hooks/use-last-write";
import { GroupView } from "@/components/group-view";
import { sevenZipUsable } from "@/lib/subdl";
import { findGroup, groupFilesOf } from "@/lib/group-view";
import { remuxChoice, type RemuxScope } from "@/lib/remux-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useHistoryKeys } from "@/hooks/use-history-keys";
import { useSubtitleSynced } from "@/hooks/use-subtitle-synced";
import { useSubtitleBatch } from "@/hooks/use-subtitle-batch";
import { SubtitlesView } from "@/components/subtitles/subtitles-view";
import { AssignSubtitlesDialog } from "@/components/subtitles/assign-subtitles-dialog";
import { useNoPageSelectAll } from "@/hooks/use-no-page-select-all";
import { useAppUpdateAtStart } from "@/hooks/use-app-update";
import { useActivityCenter } from "@/hooks/use-activity-center";
import { usePower } from "@/hooks/use-power";
import { useRecheckAfterInstall } from "@/hooks/use-recheck-after-install";
import { useRemux } from "@/hooks/use-remux";
import { useWork } from "@/hooks/use-work";
import { useRules } from "@/hooks/use-rules";
import { useAppearance } from "@/hooks/use-appearance";
import { useServers } from "@/hooks/use-servers";
import { useZoomInput } from "@/hooks/use-zoom-input";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import type { FileFilter } from "@/lib/file-filter";
import { profileLanguages } from "@/lib/language-dialog";
import {
  HI_RULES,
  PAGE_HEAD,
  JIMAKU_KEY, OPENSUBTITLES_KEY, SUBDL_KEY, SUBSOURCE_KEY,
  placeForTrack,
  toolCard,
} from "@/lib/navigation";
import { useNoBrowserMenu } from "@/hooks/use-no-browser-menu";
import { footerView } from "@/lib/activity";
import { sidebarStatus } from "@/lib/sidebar-status";
import { batchRows, latestJobs } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";
import { AppActivityCenter } from "@/components/app-activity-center";
import { AppBanners } from "@/components/app-banners";
import { AppHeader } from "@/components/app-header";
import { MainDialogs } from "@/components/main-dialogs";
import { RestoreNoticeAtStart } from "@/components/restore-notice-at-start";
import { useAppNotices } from "@/hooks/use-app-notices";
import { useMainDialogs } from "@/hooks/use-main-dialogs";
import { useMainSelection } from "@/hooks/use-main-selection";
import { useNavigation } from "@/hooks/use-navigation";
import { mainActions } from "@/lib/main-actions";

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
  const { files, addPaths } = library;
  /** "Search subtitles online" from the file list (D71): the file, counted so a repeat counts too. */
  const [onlineRequest, setOnlineRequest] = useState<OnlineRequest | null>(null);
  /** Files dropped on the Audio sync tab (D142), counted so a repeat counts too. */
  const [audioDrop, setAudioDrop] = useState<{ paths: string[]; seq: number } | null>(null);
  const main = useMainSelection(files);
  const { view, selectedPath, selection, showAdded } = main;
  const dialogs = useMainDialogs();
  const nav = useNavigation(files, main, dialogs);
  const { tab, showTab, jump, back } = nav;
  // Development build only: which controls are used, for the tab "Usage" (W2, D211).
  useUsageTracking(tab);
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
  const selected = files.find((file) => file.path === selectedPath) ?? null;
  // Without the job system (jobs.error) the analysis runs on a thread and cannot be watched.
  const analysing = work.view.analysing || jobs.error !== null;
  const remux = useRemux();
  const lastWrite = useLastWrite(work.view);
  // The activity center in the bottom bar (D193): what ended shows there, not as a toast.
  const center = useActivityCenter();
  // The syncs started here: their audio track is known, for "Play" on their entry in the center.
  const synced = useSubtitleSynced();
  // Done files are hidden by default, as in the old app (Inventar 1.4); not kept across starts.
  const [showDone, setShowDone] = useState(false);
  // The quick filter of the file list (D41).
  const [fileFilter, setFileFilter] = useState<FileFilter>("all");
  // Marks in the folder sidebar: in the list, done, already added (D55).
  const entryStatuses = useMemo(() => sidebarStatus(library.addedSubtitles, work, files), [library.addedSubtitles, work, files]);
  const isLocked = (file: LibraryFile_Serialize) => work.locked(file.path);
  const shownGroup = view === "files" && main.selectedGroup !== null ? findGroup(files, main.selectedGroup) : null;
  // What the remux button takes: of the selected files, else of the shown series or season (D126),
  // else of all files the ones the backend calls ready (D221).
  const remuxSelected = selection.ids.size > 1;
  const remuxFiles = remuxSelected
    ? files.filter((f) => selection.ids.has(f.path))
    : shownGroup !== null
      ? groupFilesOf(shownGroup)
      : files;
  const remuxOf = remuxChoice(remuxFiles, work);
  const remuxScope: RemuxScope = remuxSelected
    ? "selected"
    : shownGroup !== null
      ? shownGroup.kind
      : selected !== null && view === "files"
        ? "all"
        : "ready";
  // Removing asks first unless switched off (Settings › Appearance, D118).
  const confirmRemoval = appearance.appearance?.confirmRemoval ?? true;
  const { applyDrop, askRemoveFiles, fileActions, fileMenuActions, stepHistory } = mainActions({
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
    onSearchOnline: (search) => setOnlineRequest((before) => ({ ...search, seq: (before?.seq ?? 0) + 1 })),
  });
  // The folder sidebar adds without dragging (D44): menu, Enter, Alt+Enter, "Add this folder".
  const sidebarTargets: SidebarTargets = {
    files: files.map((f) => ({ path: f.path, name: f.name, locked: isLocked(f) })),
    openFile: view === "files" && !remuxSelected && selected !== null ? selected.path : null,
    addToList: (paths) => void addPaths(paths).then(showAdded),
    addSubtitles: (file, subtitles) => void library.addSubtitleFiles(file, subtitles),
    status: entryStatuses,
  };
  useHistoryKeys(tab === "main", (action) => void stepHistory(action));
  useNoBrowserMenu();
  useAppNotices({ library, tmdb, jobs, work, tools, nav });
  // mpv is a package since D115; while the tools are still being checked, nothing is blocked.
  const mpvMissing =
    tools.status !== null && !tools.status.packages.some((pkg) => pkg.package === "mpv" && pkg.ready);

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

      <AppHeader
        nav={nav}
        main={main}
        tools={tools}
        servers={servers}
        appearance={appearance}
        zoomIndicator={zoomIndicator}
        settingsChanged={rules.changed}
        writing={work.view.writing}
      />

      <AppBanners nav={nav} library={library} jobs={jobs} remuxError={remux.error} dropError={drop.error} />

      <div role="tabpanel" id={APP_PANEL_ID} aria-labelledby={tabId(tab)} className="flex min-h-0 flex-1">
        {/* The folder sidebar (D37), folded in to a narrow rail when closed; hidden, not unmounted, in
            Settings, on Online subtitles, which has its own list of files, and on Audio sync (D142). On
            the Subtitles tab its subtitles and folders are dragged into the tab (D74). */}
        {folders.sidebar.open ? (
          <FolderSidebar
            state={folders}
            targets={sidebarTargets}
            hidden={tab === "settings" || tab === "online" || tab === "audio" || tab === "usage"}
          />
        ) : (
          tab !== "settings" &&
          tab !== "online" &&
          tab !== "audio" &&
          tab !== "usage" && (
            <FolderRail favorites={folders.favorites} onExpand={() => folders.setOpen(true)} onOpenFavorite={folders.openOn} />
          )
        )}
        {/* Hidden, not unmounted, in Settings: the list keeps its scroll position. */}
        <FileListAside hidden={tab !== "main"}>
          <FileList
            files={files}
            onAddTmdbKey={tmdb.status?.state === "none" ? () => fileActions.openTmdbSettings() : null}
            current={selectedPath}
            selection={selection}
            onChange={main.changeSelection}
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
            onSelectGroup={main.showGroup}
          />
          <MainDialogs
            dialogs={dialogs}
            library={library}
            remux={remux}
            tmdb={tmdb}
            work={work}
            nav={nav}
            synced={synced}
            quickLanguages={quickLanguages}
            fileActions={fileActions}
          />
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
            tab === "settings" ? "Settings" : tab === "subtitles" ? "Subtitles" : tab === "usage" ? "Usage" : view === "tools" ? "Tools" : "File details"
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
          {tab === "subtitles" ? null : tab === "usage" ? (
            <UsageView tabs={TABS.filter((t) => t.id !== "usage")} />
          ) : tab === "settings" ? (
            <SettingsView
              rules={rules}
              tmdb={tmdb}
              tools={tools}
              appearance={appearance}
              servers={servers}
              page={nav.settingsPage}
              onPage={nav.setSettingsPage}
              anchor={nav.settingsAnchor}
              onAnchorShown={nav.clearSettingsAnchor}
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
              anchor={nav.toolsAnchor}
              onAnchorShown={nav.clearToolsAnchor}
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
              onClear={() => main.setSelection({ ids: new Set(), anchor: selection.anchor })}
            />
          ) : shownGroup !== null ? (
            <GroupView
              // Each series or season starts with its own open episodes.
              key={`${shownGroup.id}:${main.groupMount}`}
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
              onOpenGroup={main.showGroup}
              onAddSubtitles={fileMenuActions.addSubtitlesToSeason}
              onSearchOnline={fileMenuActions.searchSeasonOnline}
              fileMenu={{ actions: fileMenuActions, asks: confirmRemoval }}
              onQuickEdit={(paths) => void remux.quickEdit(paths)}
              bulk={main.bulkEdit}
              onBulkChange={main.setBulkEdit}
              onEditTracks={(edits, text) => void library.editTracks(edits, text)}
              onAddWithoutHi={(plan) => void library.addWithoutHi(plan)}
              onHiRules={() => jump({ tab: "settings", page: "subtitle-files", anchor: HI_RULES })}
              reveal={groupFilesOf(shownGroup).some((f) => f.path === main.reveal?.path) ? main.reveal : null}
              onRevealed={main.clearReveal}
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
              reveal={main.reveal !== null && main.reveal.path === selected?.path ? main.reveal.track : null}
              onRevealed={main.clearReveal}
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
                  choice: remuxOf,
                  scope: remuxScope,
                  onChooseOutputDir: () => void remux.chooseOutputDir(selected?.path ?? null),
                  onOpenOutputDir: () => void remux.openOutputDir(),
                  onRemux: () => void remux.remux(remuxSelected || shownGroup !== null ? remuxOf.paths : null),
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
            <AppActivityCenter
              center={center}
              library={library}
              remux={remux}
              jobs={jobs}
              work={work}
              tools={tools}
              tmdb={tmdb}
              servers={servers}
              appUpdate={appUpdate}
              synced={synced}
              nav={nav}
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
      <RestoreNoticeAtStart onOpen={(page, anchor) => jump({ tab: "settings", page, anchor })} />
      <PowerCountdown power={power} servers={servers.servers} />
      <Toaster />
      <AppDragPreview />
    </div>
  );
}
