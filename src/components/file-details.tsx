import { useState } from "react";
import { CircleAlert, FileQuestion, LoaderCircle, RefreshCw, Shuffle, SquareTerminal, TriangleAlert, X } from "lucide-react";
import type {
  ExtractMode,
  FileWork_Serialize,
  FlagStyle,
  HistoryState_Serialize,
  Job_Serialize,
  LibraryFile_Serialize,
  MoveDirection,
  ReasonSource,
  TrackChange_Deserialize,
} from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { FileStatusLine } from "@/components/file-list";
import {
  INFO_CHIP,
  OriginalLanguageChip,
  OriginalLanguageDialog,
  OriginalLanguageSource,
  SelectionLanguageChip,
} from "@/components/original-language-dialog";
import { FileWorkActions, QuickEditButton, RemuxStateLine } from "@/components/remux-status";
import { CompareCuesDialog } from "@/components/compare-cues-dialog";
import { CuesDialog, trackLabel } from "@/components/cues-dialog";
import { SavedAsLine } from "@/components/saved-as-line";
import { NO_INTENT, rowAudio } from "@/lib/subtitle-batch";
import { RemoveSubtitlesDialog } from "@/components/subtitles/remove-subtitles-dialog";
import { TrackTable } from "@/components/track-table";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { appDropZoneRef } from "@/lib/app-drag";
import { compareTracks } from "@/lib/cue-compare";
import { acceptsDrop, DROP_FRAME, dropPlan, type DropPlan } from "@/lib/drop-plan";
import { countsLabel, keptTracks } from "@/lib/file-heading";
import { formatSize } from "@/lib/folder-sidebar";
import { sourceTarget } from "@/lib/reason-source";
import { removeBlocked } from "@/lib/subtitle-batch";
import { isLocked } from "@/lib/work";
import { messageOf } from "@/lib/backend";
import { showToast } from "@/lib/toasts";
import type { HistoryAction } from "@/lib/history";
import type { ReturnPoint, TrackReveal } from "@/lib/linked";
import { HI_RULES } from "@/lib/navigation";
import type { SettingsPage } from "@/components/settings/settings-view";
import type { TrackLink } from "@/components/track-table";
import { blockedProps } from "@/lib/blocked";
import { cn } from "@/lib/utils";

/** Several files selected: what can be done with all of them. */
export function SelectionDetails({
  files,
  quickLanguages,
  onSetOriginal,
  onReanalyze,
  quickEditCount,
  onQuickEdit,
  onRemove,
  confirmRemoval,
  onClear,
}: {
  files: LibraryFile_Serialize[];
  /** The original languages of the profiles, the quick choices of the dialog (D48). */
  quickLanguages: string[];
  onSetOriginal: (language: string | null) => Promise<string | null>;
  onReanalyze: () => void;
  /** Selected files Quick-Edit can write now; the others are skipped with the reason. */
  quickEditCount: number;
  onQuickEdit: () => void;
  onRemove: () => void;
  /** "Remove … from list" asks first (setting "Ask before removing", D118). */
  confirmRemoval: boolean;
  onClear: () => void;
}) {
  const count = files.length;
  const [languageOpen, setLanguageOpen] = useState(false);
  return (
    <div className="flex flex-col gap-3 p-4">
      <h2 className="text-base font-bold tabular-nums">{count} files selected</h2>
      <p className="text-sm text-muted-foreground">
        Ctrl+click adds or removes a file, Shift+click selects a range, Esc clears the selection.
      </p>
      <SelectionLanguageChip files={files} onOpen={() => setLanguageOpen(true)} />
      <OriginalLanguageDialog
        open={languageOpen}
        onOpenChange={setLanguageOpen}
        target={{ kind: "files", files, quickLanguages, onSet: onSetOriginal }}
      />
      <div className="flex flex-wrap gap-2">
        <Button size="sm" variant="outline" onClick={onReanalyze}>
          <RefreshCw aria-hidden />
          Re-analyse {count} files
        </Button>
        <QuickEditButton quickEdit={null} count={quickEditCount} disabled={false} onConfirm={onQuickEdit} />
        <Button size="sm" variant="outline" onClick={onRemove}>
          <X aria-hidden />
          Remove {count} files from list{confirmRemoval ? "…" : ""}
        </Button>
        <Button size="sm" variant="ghost" onClick={onClear}>
          Clear selection
        </Button>
      </div>
    </div>
  );
}

/**
 * What can be done with the shown file (ta_06 B6): one object instead of a prop per action, so a
 * new action changes this type and its two ends, not every component in between.
 */
export type FileActions = {
  /** A drop from the folder sidebar (D43). */
  drop: (plan: DropPlan) => void;
  remux: (path: string) => void;
  /** Shows the mkvmerge command "Remux" would run, without running it (dry run, D90). */
  showRemuxCommand: (path: string) => void;
  /** Writes the proposal into the file itself (Quick-Edit, D28). */
  quickEdit: (path: string) => void;
  /** The folder of Muxo's working copies of the file's added subtitles (D96). */
  openWorkingFolder: (path: string) => void;
  cancelJob: (id: number) => void;
  retryJob: (id: number) => void;
  revealRemuxed: (path: string) => void;
  /** Opens Settings › TMDB; from the dialog "Original language", with its files, to open it again on the way back. */
  openTmdbSettings: (dialog?: string[]) => void;
  /** Opens a settings page at a section, from a link at a track (D54, D80); `from` is the way back. */
  openSetting: (page: SettingsPage, anchor: string, from: ReturnPoint) => void;
  /** Opens the Tools view at a tool's card (`mpv`, a package), from a link at a track (D80). */
  openTool: (tool: string, from: ReturnPoint) => void;
  setOriginal: (paths: string[], language: string | null) => Promise<string | null>;
  setSeriesOriginal: (seriesKey: string, language: string | null) => Promise<string | null>;
  editTrack: (path: string, trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  moveTrack: (path: string, trackId: number, direction: MoveDirection) => void;
  revertEdits: (path: string, trackId: number | null) => void;
  /** Applies the file's changes to files with the same tracks, chosen in a dialog (D62). */
  applyEditsToOthers: (path: string) => void;
  /** Undo or redo of the last change, across all files (D63). */
  stepHistory: (action: HistoryAction) => void;
  /**
   * Plays the file with a subtitle track in mpv (D64), with the audio track `audioTrackId`, or
   * mpv's own choice for `null`.
   */
  play: (path: string, trackId: number, audioTrackId: number | null) => void;
  /** Saves a subtitle track as SRT (D65), also without HI or added as a track (D66). */
  extract: (path: string, trackId: number, mode: ExtractMode) => void;
  /** Opens the dialog that syncs an added subtitle to the audio (D68). */
  sync: (path: string, trackId: number) => void;
  reanalyze: (path: string) => void;
  reveal: (path: string) => void;
  remove: (path: string) => void;
  /** Subtitle files added to the video (D34). */
  addSubtitles: (path: string) => void;
  removeSubtitle: (path: string, trackId: number) => void;
  /** Puts an added subtitle back as it was added (D103). */
  restoreSubtitle: (path: string, trackId: number) => void;
  /** Opens an added subtitle in the editor of the Subtitles tab: timing, HI preview (UI audit P8). */
  editSubtitle: (path: string, trackId: number) => void;
};

export type FileDetailsProps = {
  file: LibraryFile_Serialize | null;
  /** Where the file stands with its remux or Quick-Edit, as the backend says (D27, D83). */
  work: FileWork_Serialize | undefined;
  /** The TMDB match and its correction (D29, 6b). */
  tmdb: ReturnType<typeof useTmdb>;
  /** The removed tracks start collapsed (D32). */
  removedCollapsed: boolean;
  /** Letters or words for the flags (setting, D42). */
  flagStyle: FlagStyle;
  /** Changes in the track table glide and fade in (setting "Animate changes", D99). */
  animate: boolean;
  /** Removing an added subtitle at its track asks first (setting "Ask before removing", D118). */
  confirmRemoval: boolean;
  /** The original languages of the profiles, the quick choices of the dialog (D48). */
  quickLanguages: string[];
  analysing: boolean;
  actions: FileActions;
  /** What undo and redo would change (D63). */
  history: HistoryState_Serialize;
  /** Why mpv cannot play now (not found), or `null` (D64). */
  playBlocked: string | null;
  /** The newest sync or HI removal of each added subtitle ([`latestJobs`]): none is removed while it runs. */
  subtitleJobs: ReadonlyMap<string, Job_Serialize>;
  /** The track to show: again after a link into the settings (D54 addendum), or "Show in Main". */
  reveal: TrackReveal | null;
  onRevealed: () => void;
  /**
   * Inside an episode card of a series or season (D126): the card shows title, status and Remux,
   * so the details start with the chips and the other buttons.
   */
  embedded?: boolean;
};

/**
 * The selected file: a heading as in the old app (D49) with title, year and status, chips for the
 * original language, the kept tracks and the size, the path, and the actions beside it; then its
 * tracks or why there are none.
 */
export function FileDetails({
  file,
  work,
  tmdb,
  removedCollapsed,
  flagStyle,
  animate,
  confirmRemoval,
  quickLanguages,
  analysing,
  actions,
  history,
  playBlocked,
  subtitleJobs,
  reveal,
  onRevealed,
  embedded = false,
}: FileDetailsProps) {
  const [languageOpen, setLanguageOpen] = useState(false);
  // The added subtitle whose removal waits to be confirmed (D118); kept with its file.
  const [removing, setRemoving] = useState<{ path: string; trackId: number } | null>(null);
  // Framed while subtitles dragged from the sidebar would go to this file (D43).
  const [dropFrame, setDropFrame] = useState(false);
  if (!file) {
    return (
      <p className="flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
        Select a file to see its tracks.
      </p>
    );
  }
  const locked = isLocked(work);
  const commandOff = blockedProps(
    file.status.status === "ready" ? null : "Waits for the analysis",
    "Show mkvmerge command",
    "Show the mkvmerge command Remux would run (nothing is run)",
    "outline",
  );
  const reanalyseWhy =
    file.status.status === "pending"
      ? "The analysis waits already"
      : locked
        ? "Waits for or is in a remux, Quick-Edit or audio merge"
        : null;
  const reanalyseOff = blockedProps(reanalyseWhy, "Re-analyse", "Re-analyse", "outline");
  // The subtitle the question names; none once the file or the track is gone.
  const removingTrack =
    removing === null || removing.path !== file.path || file.status.status !== "ready"
      ? undefined
      : file.status.tracks.find((t) => t.id === removing.trackId);
  const removingSubtitle =
    removingTrack?.external == null
      ? null
      : { key: String(removingTrack.id), fileName: removingTrack.external.fileName, videoName: file.name };
  const kept = keptTracks(file);
  const size = formatSize(file.size);
  /** This file and a track, as the way back from a link at the track. */
  const returnPoint = (trackId: number): ReturnPoint => ({
    path: file.path,
    name: file.title.title || file.name,
    trackId,
  });
  // Subtitles go to the open file; videos and folders dropped here go into the list.
  const target = { kind: "file", path: file.path, locked } as const;
  const dropZone = appDropZoneRef({
    accepts: (items) => acceptsDrop(dropPlan(items, target)),
    onOver: (items, isTarget) => {
      if (isTarget) setDropFrame(dropPlan(items, target).subtitlesTo !== null);
    },
    onLeave: () => setDropFrame(false),
    onDrop: (items) => {
      setDropFrame(false);
      actions.drop(dropPlan(items, target));
    },
  });
  const chips = (
    <div className="flex min-w-0 flex-wrap items-center gap-1.5">
      <OriginalLanguageChip file={file} locked={locked} onOpen={() => setLanguageOpen(true)} />
      {kept?.videoFormat && (
        <span className={INFO_CHIP} title="Video format">
          {kept.videoFormat}
        </span>
      )}
      {kept && <span className={INFO_CHIP}>{countsLabel(kept)}</span>}
      {size !== "" && <span className={INFO_CHIP}>{size}</span>}
      <OriginalLanguageSource
        file={file}
        onConfirm={() => void tmdb.confirm([file.path]).catch((e: unknown) => showToast(messageOf(e), "warning"))}
      />
    </div>
  );
  return (
    <div ref={dropZone} className={cn("flex flex-col", !embedded && "min-h-full", dropFrame && DROP_FRAME)}>
      <div className={cn("flex flex-col gap-2 border-b px-4", embedded ? "pt-2.5 pb-2.5" : "pt-3.5 pb-3")}>
        {/* The buttons sit in the title row only, so the chips and the path below get the full width. */}
        <div className="flex min-w-0 items-center gap-4">
          {embedded ? (
            <div className="min-w-0 flex-1">{chips}</div>
          ) : (
          <div className="flex min-w-0 flex-1 items-baseline gap-2.5">
            <h2 className="truncate text-xl font-bold tracking-tight" title={file.name}>
              {file.title.title || file.name}
            </h2>
            {file.title.year !== null && (
              <span className="shrink-0 text-base text-muted-foreground tabular-nums">{file.title.year}</span>
            )}
            <span className="shrink-0 self-center">
              {work === undefined ? (
                // Without the warnings: the details say them in full, the TMDB match beside the
                // language chip and tracks without a language above the table.
                <FileStatusLine status={file.status} analysing={analysing} uncertainMatch={false} quiet />
              ) : (
                <span className="flex items-center gap-1">
                  <RemuxStateLine work={work} />
                  <FileWorkActions
                    work={work}
                    onCancel={actions.cancelJob}
                    onRetry={actions.retryJob}
                    onReveal={() => actions.revealRemuxed(file.path)}
                  />
                </span>
              )}
            </span>
          </div>
          )}
          <div className="flex shrink-0 items-center gap-1.5">
            {!embedded && (
              <Button
                size="sm"
                className="shrink-0"
                onClick={() => actions.remux(file.path)}
                disabled={file.status.status !== "ready" || locked}
              >
                <Shuffle aria-hidden />
                {work?.state === "done" ? "Remux again" : "Remux"}
              </Button>
            )}
            {file.status.status === "ready" && (
              <QuickEditButton
                // A new file starts without a pending question.
                key={file.path}
                quickEdit={file.status.proposal.quickEdit}
                disabled={locked}
                onConfirm={() => actions.quickEdit(file.path)}
              />
            )}
            {/* Symbols only (D49 addendum); "Add subtitle…" and "Show in folder" are in the list's
                context menu (D52), adding subtitles also by dragging from the sidebar (D43). */}
            <Button
              size="icon-sm"
              variant="outline"
              // The command needs the tracks; like Remux it waits for the analysis (G5: and says so).
              {...commandOff}
              aria-label={commandOff["aria-label"] ?? "Show mkvmerge command"}
              className={cn("shrink-0", commandOff.className)}
              onClick={() => {
                if (file.status.status === "ready") actions.showRemuxCommand(file.path);
              }}
            >
              <SquareTerminal aria-hidden />
            </Button>
            <Button
              size="icon-sm"
              variant="outline"
              // A pending file waits for its analysis already (a stopped one is retried in the job);
              // one in a remux is locked until the remux ends.
              {...reanalyseOff}
              aria-label={reanalyseOff["aria-label"] ?? "Re-analyse"}
              className={cn("shrink-0", reanalyseOff.className)}
              onClick={() => {
                if (reanalyseWhy === null) actions.reanalyze(file.path);
              }}
            >
              <RefreshCw aria-hidden />
            </Button>
            <Button
              size="icon-sm"
              variant="outline"
              className="shrink-0"
              aria-label={confirmRemoval ? "Remove from list…" : "Remove from list"}
              title={confirmRemoval ? "Remove from list…" : "Remove from list"}
              onClick={() => actions.remove(file.path)}
            >
              <X aria-hidden />
            </Button>
          </div>
        </div>
        {!embedded && chips}
        <p className="truncate font-mono text-2xs text-muted-foreground select-text" title={file.path}>
          {file.path}
        </p>
        {/* Only an analysed file can be remuxed. */}
        {file.status.status === "ready" && <SavedAsLine file={file} />}
      </div>
      <OriginalLanguageDialog
        // Each file starts with its own scope (this file or its series) and its own search.
        key={file.path}
        open={languageOpen}
        onOpenChange={setLanguageOpen}
        target={{
          kind: "file",
          file,
          tmdb,
          quickLanguages,
          onSetFile: actions.setOriginal,
          onSetSeries: actions.setSeriesOriginal,
          // Back from the settings opens the dialog again (D80).
          onOpenTmdbSettings: () => actions.openTmdbSettings([file.path]),
        }}
      />
      {removingSubtitle !== null && removing !== null && (
        <RemoveSubtitlesDialog
          subtitles={[removingSubtitle]}
          onConfirm={() => actions.removeSubtitle(removing.path, removing.trackId)}
          onClose={() => setRemoving(null)}
        />
      )}
      {file.notice && (
        <div
          role="status"
          className="mx-4 mt-3 flex items-start gap-2.5 rounded-lg border border-warning bg-warning/10 px-3 py-2 text-sm"
        >
          <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warning" aria-hidden />
          <span>{file.notice}</span>
        </div>
      )}
      <FileContent
        file={file}
        locked={locked}
        removedCollapsed={removedCollapsed}
          flagStyle={flagStyle}
          animate={animate}
        analysing={analysing}
        onEdit={(trackId, change) => actions.editTrack(file.path, trackId, change)}
        onMove={(trackId, direction) => actions.moveTrack(file.path, trackId, direction)}
        onRevert={(trackId) => actions.revertEdits(file.path, trackId)}
        onApplyToOthers={() => actions.applyEditsToOthers(file.path)}
        history={history}
        onHistory={actions.stepHistory}
        // With the audio in the subtitle's language, as a sync of it takes (D68, D120).
        onPlay={(trackId) => actions.play(file.path, trackId, rowAudio(file, trackId, NO_INTENT))}
        onExtract={(trackId, mode) => actions.extract(file.path, trackId, mode)}
        onSync={(trackId) => actions.sync(file.path, trackId)}
        onOpenWorkingFolder={() => actions.openWorkingFolder(file.path)}
        playBlocked={playBlocked}
        onRemoveExternal={(trackId) =>
          confirmRemoval ? setRemoving({ path: file.path, trackId }) : actions.removeSubtitle(file.path, trackId)
        }
        onRestoreExternal={(trackId) => actions.restoreSubtitle(file.path, trackId)}
        onEditExternal={(trackId) => actions.editSubtitle(file.path, trackId)}
        removeBlocked={(trackId) => removeBlocked(subtitleJobs, file.path, trackId)}
        onOpenSource={(source, trackId) => {
          const target = sourceTarget(source, null);
          if (target.kind === "originalLanguage") setLanguageOpen(true);
          else actions.openSetting(target.page, target.anchor, returnPoint(trackId));
        }}
        onLink={(link, trackId) => {
          if (link === "mpv") actions.openTool("mpv", returnPoint(trackId));
          else actions.openSetting("subtitle-files", HI_RULES, returnPoint(trackId));
        }}
        reveal={reveal}
        onRevealed={onRevealed}
      />
    </div>
  );
}

type FileContentProps = {
  file: LibraryFile_Serialize;
  /** The file waits for or is in a remux: the tracks are shown but not usable. */
  locked: boolean;
  removedCollapsed: boolean;
  /** Letters or words for the flags (setting, D42). */
  flagStyle: FlagStyle;
  /** Changes in the track table glide and fade in (setting "Animate changes", D99). */
  animate: boolean;
  analysing: boolean;
  onEdit: (trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  onMove: (trackId: number, direction: MoveDirection) => void;
  onRevert: (trackId: number | null) => void;
  onApplyToOthers: () => void;
  history: HistoryState_Serialize;
  onHistory: (action: HistoryAction) => void;
  onPlay: (trackId: number) => void;
  playBlocked: string | null;
  onExtract: (trackId: number, mode: ExtractMode) => void;
  onSync: (trackId: number) => void;
  onOpenWorkingFolder: () => void;
  onRemoveExternal: (trackId: number) => void;
  onRestoreExternal: (trackId: number) => void;
  onEditExternal: (trackId: number) => void;
  /** Why an added subtitle cannot be removed now (a sync of it runs, D68 addendum); null when it can. */
  removeBlocked: (trackId: number) => string | null;
  onOpenSource: (source: ReasonSource, trackId: number) => void;
  onLink: (link: TrackLink, trackId: number) => void;
  reveal: TrackReveal | null;
  onRevealed: () => void;
};

function FileContent({
  file,
  locked,
  removedCollapsed,
  flagStyle,
  animate,
  analysing,
  onEdit,
  onRevert,
  onMove,
  onApplyToOthers,
  history,
  onHistory,
  onPlay,
  playBlocked,
  onExtract,
  onSync,
  onOpenWorkingFolder,
  onRemoveExternal,
  onRestoreExternal,
  onEditExternal,
  removeBlocked,
  onOpenSource,
  onLink,
  reveal,
  onRevealed,
}: FileContentProps) {
  // The track whose cues are shown (D97), if any.
  const [cuesOf, setCuesOf] = useState<{ path: string; trackId: number } | null>(null);
  // The track whose cues are compared with another (D159), if any.
  const [compareOf, setCompareOf] = useState<{ path: string; trackId: number; other?: number } | null>(null);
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
          {file.name} is not analysed yet. Retry it under “Analysis stopped” in Activity in the bottom bar, or restart
          Muxo.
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
    case "ready": {
      const cuesTrack = cuesOf?.path === file.path ? file.status.tracks.find((t) => t.id === cuesOf.trackId) : undefined;
      const comparable =
        compareOf?.path === file.path
          ? compareTracks(file.status.tracks, file.status.proposal.tracks, file.facts.subtitles, trackLabel)
          : [];
      const compareFirst = comparable.find((t) => t.id === compareOf?.trackId);
      return (
        <>
          <TrackTable
            // A new file starts with all reasons collapsed.
            key={file.path}
            fileName={file.name}
            tracks={file.status.tracks}
            proposal={file.status.proposal}
            subtitleChecks={file.facts.subtitles}
            onChange={onEdit}
            onRevert={onRevert}
            onMove={onMove}
            onApplyToOthers={onApplyToOthers}
            history={history}
            onHistory={onHistory}
            onPlay={onPlay}
            playBlocked={playBlocked}
            onExtract={onExtract}
            onSync={onSync}
            onOpenWorkingFolder={onOpenWorkingFolder}
            onViewCues={(trackId) => setCuesOf({ path: file.path, trackId })}
            onCompareCues={(trackId, other) => setCompareOf({ path: file.path, trackId, other })}
            onLink={onLink}
            locked={locked}
            removedCollapsed={removedCollapsed}
            flagStyle={flagStyle}
            animate={animate}
            onRemoveExternal={onRemoveExternal}
            onRestoreExternal={onRestoreExternal}
            onEditExternal={onEditExternal}
            removeBlocked={removeBlocked}
            onOpenSource={onOpenSource}
            reveal={reveal}
            onRevealed={onRevealed}
          />
          {cuesTrack && (
            <CuesDialog
              // Each track starts with its own state and an empty filter.
              key={`${file.path}:${cuesTrack.id}`}
              path={file.path}
              fileName={file.name}
              track={cuesTrack}
              onClose={() => setCuesOf(null)}
            />
          )}
          {compareFirst && comparable.length > 1 && (
            <CompareCuesDialog
              key={`${file.path}:${compareFirst.id}:${compareOf?.other ?? ""}`}
              path={file.path}
              fileName={file.name}
              tracks={comparable}
              first={compareFirst}
              second={compareOf?.other}
              onClose={() => setCompareOf(null)}
            />
          )}
        </>
      );
    }
  }
}
