import { useState } from "react";
import { Captions, ChevronDown, ChevronRight, Layers, List, Search, Shuffle } from "lucide-react";
import type { LibraryFile_Serialize, TrackEdit_Deserialize } from "@/bindings";
import { BulkEditor, type AddedSubtitles } from "@/components/bulk-editor";
import { FileDetails, type FileDetailsProps } from "@/components/file-details";
import { FileLine } from "@/components/file-list";
import { FileMenuButton, type FileMenuActions } from "@/components/file-list-menu";
import {
  OriginalLanguageChip,
  OriginalLanguageDialog,
  OriginalLanguageSource,
} from "@/components/original-language-dialog";
import { FileWorkActions, QuickEditButton } from "@/components/remux-status";
import { Button } from "@/components/ui/button";
import type { NoHiPlan } from "@/lib/bulk-tracks";
import type { TrackReveal } from "@/lib/linked";
import { episodeCode, seasonLabel } from "@/lib/file-groups";
import {
  type ShownGroup,
  groupCounts,
  groupFilesOf,
  groupSeasons,
  initiallyOpen,
  initiallyOpenSeasons,
} from "@/lib/group-view";
import { messageOf } from "@/lib/backend";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import type { Work } from "@/lib/work";

/** What every episode card passes on to its details: the same as one open file has. */
type SharedDetails = Omit<FileDetailsProps, "file" | "work" | "reveal" | "onRevealed" | "embedded">;

/**
 * A series or season on the right (D126): a head for all its episodes, then the bulk editor
 * (the default, D128 addendum) or each episode as a card to open, with its details and tracks as
 * one open file shows them. Episodes that need review start open. A series lists its seasons one
 * after another.
 */
export function GroupView({
  group,
  work,
  details,
  onOpenGroup,
  onAddSubtitles,
  onSearchOnline,
  onQuickEdit,
  bulk,
  onBulkChange,
  onEditTracks,
  onAddWithoutHi,
  onHiRules,
  added,
  reveal = null,
  onRevealed,
  fileMenu,
}: {
  group: ShownGroup;
  work: Work;
  details: SharedDetails;
  /** Shows one season of a series on its own. */
  onOpenGroup: (id: string) => void;
  /** Subtitle files for the episodes of a season, through the dialog of D60. */
  onAddSubtitles: (seasonId: string) => void;
  /** One SubDL search for the whole season, in the Online subtitles tab (D169). */
  onSearchOnline: (seasonId: string) => void;
  onQuickEdit: (paths: string[]) => void;
  /** The bulk editor instead of the episodes (D128); kept by the window across groups. */
  bulk: boolean;
  onBulkChange: (on: boolean) => void;
  onEditTracks: (edits: TrackEdit_Deserialize[], text: string) => void;
  /** Adds the subtitle tracks of a bulk editor row without HI as tracks (D164). */
  onAddWithoutHi?: (plan: NoHiPlan) => void;
  /** Opens the rules of "without HI" in the settings (D80). */
  onHiRules?: () => void;
  /** Opens a bulk editor row's added subtitles in the Subtitles tab (UI audit P8). */
  added?: AddedSubtitles;
  /** A track of one of its episodes to show and frame ("Show in Main", UI audit P8); its episode
   * starts open, so the view is mounted anew for it. */
  reveal?: { path: string; track: TrackReveal } | null;
  onRevealed?: () => void;
  /** The file menu of Main for all its episodes behind a "⋯" (UI audit P10); `asks`: removing asks first (D118). */
  fileMenu?: { actions: FileMenuActions; asks: boolean };
}) {
  const files = groupFilesOf(group);
  const shown = reveal?.path ?? null;
  const [open, setOpen] = useState<ReadonlySet<string>>(() => initiallyOpen(files, work, shown));
  // The seasons of a series that are open; a long series starts short (D126 addendum).
  const [openSeasons, setOpenSeasons] = useState<ReadonlySet<string>>(() => initiallyOpenSeasons(group, work, shown));
  const [languageOpen, setLanguageOpen] = useState(false);
  const counts = groupCounts(files, work);
  const quickEditable = files.filter((f) => work.quickEditable(f.path)).map((f) => f.path);
  const first = files[0];
  const locked = files.some((f) => work.locked(f.path));
  // The match is the series' own, so confirming it at one episode does it for all (D185, D222).
  const confirmMatch = () => {
    if (first === undefined) return;
    void details.tmdb.confirm([first.path]).catch((e: unknown) => showToast(messageOf(e), "warning"));
  };
  const flip = (before: ReadonlySet<string>, key: string) => {
    const next = new Set(before);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    return next;
  };
  const toggle = (path: string) => setOpen((before) => flip(before, path));
  const toggleSeason = (id: string) => setOpenSeasons((before) => flip(before, id));
  const card = (file: LibraryFile_Serialize) => (
    <EpisodeCard
      key={file.path}
      file={file}
      work={work}
      details={details}
      open={open.has(file.path)}
      onToggle={() => toggle(file.path)}
      reveal={reveal !== null && reveal.path === file.path ? reveal.track : null}
      onRevealed={onRevealed}
    />
  );

  return (
    <div className="flex min-h-full flex-col">
      <div className="flex flex-col gap-2 border-b px-4 pt-3.5 pb-3">
        <div className="flex min-w-0 items-center gap-4">
          <div className="flex min-w-0 flex-1 items-baseline gap-2.5">
            <h2 className="truncate text-xl font-bold tracking-tight" title={group.series.name}>
              {group.series.name}
            </h2>
            {group.kind === "season" && (
              <span className="shrink-0 text-base text-muted-foreground">{seasonLabel(group.season.season)}</span>
            )}
            <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
              {counts.episodes} {counts.episodes === 1 ? "episode" : "episodes"}
              {counts.review > 0 && <span className="text-warning"> · {counts.review} need review</span>}
              {counts.done > 0 && <span className="text-success"> · {counts.done} done</span>}
            </span>
          </div>
          {fileMenu !== undefined && (
            // The same entries as a right-click on its heading in the list, for all its episodes; its
            // own buttons below expand and collapse the episodes, so no "Expand all" here.
            <FileMenuButton
              label={`More for ${group.kind === "season" ? `${group.series.name}, ${seasonLabel(group.season.season)}` : group.series.name}`}
              className="h-8 w-8"
              input={() => ({
                files,
                work,
                actions: fileMenu.actions,
                asks: fileMenu.asks,
                season: group.kind === "season" ? group.season.id : null,
              })}
            />
          )}
        </div>
        {/* The buttons share the row of the language and wrap below it, so the title keeps its width
            with the folder sidebar open or zoomed in (D222). */}
        <div className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-2">
          {first !== undefined && (
            <div className="flex min-w-0 grow flex-wrap items-center gap-1.5">
              <OriginalLanguageChip
                file={first}
                locked={locked}
                onOpen={() => setLanguageOpen(true)}
              />
              <OriginalLanguageSource file={first} onConfirm={confirmMatch} />
            </div>
          )}
          <div className="flex flex-wrap items-center gap-1.5">
            <QuickEditButton
              quickEdit={null}
              count={quickEditable.length}
              disabled={false}
              onConfirm={() => onQuickEdit(quickEditable)}
            />
            {group.kind === "season" && (
              <Button size="sm" variant="outline" className="shrink-0" onClick={() => onAddSubtitles(group.season.id)}>
                <Captions aria-hidden />
                Add subtitles…
              </Button>
            )}
            {group.kind === "season" && (
              <Button
                size="sm"
                variant="outline"
                className="shrink-0"
                title="Search SubDL for subtitles of all episodes of this season"
                onClick={() => onSearchOnline(group.season.id)}
              >
                <Search aria-hidden />
                Search online
              </Button>
            )}
            {/* Which view is on, always in sight (D128 addendum): the style guide's segment switch. */}
            <div role="group" aria-label="View" className="inline-flex shrink-0 rounded-lg bg-muted p-0.5">
              {([false, true] as const).map((on) => {
                const Icon = on ? Layers : List;
                const active = bulk === on;
                return (
                  <button
                    key={String(on)}
                    type="button"
                    aria-pressed={active}
                    title={on ? "Keep or remove tracks in all episodes at once" : "Each episode with its tracks"}
                    onClick={() => onBulkChange(on)}
                    className={cn(
                      "inline-flex h-7 items-center gap-1.5 rounded-md px-3 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                      active ? "bg-card font-semibold text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
                    )}
                  >
                    <Icon className={cn("h-3.5 w-3.5", active && on && "text-primary")} aria-hidden />
                    {on ? "Bulk edit" : "Episodes"}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
        {!bulk && (
          <div className="flex items-center gap-1 text-xs text-muted-foreground">
            <span className="min-w-0 flex-1 truncate">Episodes that need review start open.</span>
            <Button
              size="sm"
              variant="ghost"
              className="h-7 shrink-0 px-2 text-xs"
              onClick={() => {
                setOpen(new Set(files.map((f) => f.path)));
                setOpenSeasons(new Set(groupSeasons(group).map((season) => season.id)));
              }}
            >
              Expand all
            </Button>
            <Button
              size="sm"
              variant="ghost"
              className="h-7 shrink-0 px-2 text-xs"
              onClick={() => {
                setOpen(new Set());
                setOpenSeasons(new Set());
              }}
            >
              Collapse all
            </Button>
          </div>
        )}
      </div>

      {first !== undefined && (
        <OriginalLanguageDialog
          // The scope (this file or the whole series) is chosen in the dialog, as for one file.
          key={first.path}
          open={languageOpen}
          onOpenChange={setLanguageOpen}
          target={{
            kind: "file",
            file: first,
            tmdb: details.tmdb,
            quickLanguages: details.quickLanguages,
            onSetFile: details.actions.setOriginal,
            onSetSeries: details.actions.setSeriesOriginal,
            onOpenTmdbSettings: () => details.actions.openTmdbSettings([first.path]),
          }}
        />
      )}

      {bulk ? (
        <BulkEditor
          group={group}
          onEdit={onEditTracks}
          onOpenGroup={onOpenGroup}
          onAddWithoutHi={onAddWithoutHi}
          onHiRules={onHiRules}
          added={added}
          removedCollapsed={details.removedCollapsed}
          animate={details.animate}
        />
      ) : group.kind === "season" ? (
        <ul className="flex flex-col gap-1.5 p-3">{files.map(card)}</ul>
      ) : (
        <div className="flex flex-col gap-3 p-3">
          {groupSeasons(group).map((season) => {
            const label = seasonLabel(season.season);
            const expanded = openSeasons.has(season.id);
            const SeasonChevron = expanded ? ChevronDown : ChevronRight;
            return (
              <section key={season.id} aria-label={label} className="flex flex-col gap-1.5">
                {/* As in the file list: the chevron collapses, the name shows the season alone. */}
                <h3 className="flex items-center text-xs font-semibold text-muted-foreground">
                  <button
                    type="button"
                    aria-expanded={expanded}
                    aria-label={`${expanded ? "Collapse" : "Expand"} ${label}`}
                    title={expanded ? "Collapse" : "Expand"}
                    onClick={() => toggleSeason(season.id)}
                    className="flex h-6 w-5 shrink-0 items-center justify-center rounded-md hover:bg-accent hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    <SeasonChevron className="h-3.5 w-3.5" aria-hidden />
                  </button>
                  <button
                    type="button"
                    className="rounded-md px-1 py-0.5 hover:bg-accent hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                    title={`Show ${label} on its own`}
                    onClick={() => onOpenGroup(season.id)}
                  >
                    {label} <span className="font-normal tabular-nums">· {season.files.length}</span>
                  </button>
                </h3>
                {expanded && <ul className="flex flex-col gap-1.5 pl-5">{season.files.map(card)}</ul>}
              </section>
            );
          })}
        </div>
      )}
    </div>
  );
}

/** One episode: a row to open it with its status and Remux, and when open its details. */
function EpisodeCard({
  file,
  work,
  details,
  open,
  onToggle,
  reveal,
  onRevealed,
}: {
  file: LibraryFile_Serialize;
  work: Work;
  details: SharedDetails;
  open: boolean;
  onToggle: () => void;
  reveal: TrackReveal | null;
  onRevealed?: () => void;
}) {
  const fileWork = work.of(file.path);
  const locked = work.locked(file.path);
  const code = file.series ? episodeCode(file.series) : null;
  const Chevron = open ? ChevronDown : ChevronRight;
  const { actions } = details;
  return (
    <li className="overflow-hidden rounded-md border">
      <div className={cn("flex items-center gap-2 pr-2", open && "border-b bg-muted/40")}>
        <button
          type="button"
          aria-expanded={open}
          onClick={onToggle}
          title={file.path}
          className="flex min-w-0 flex-1 items-center gap-2.5 py-2 pl-2.5 text-left hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Chevron className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
          {code && <span className="shrink-0 text-xs font-semibold text-primary tabular-nums">{code}</span>}
          <span className="min-w-0 truncate text-sm font-semibold">{file.name}</span>
          <span className="shrink-0">
            <FileLine file={file} work={fileWork} analysing={details.analysing} />
          </span>
        </button>
        {fileWork !== undefined && (
          <span className="flex shrink-0 items-center gap-1">
            <FileWorkActions
              work={fileWork}
              onCancel={actions.cancelJob}
              onRetry={actions.retryJob}
              onReveal={() => actions.revealRemuxed(file.path)}
            />
          </span>
        )}
        <Button
          size="sm"
          variant="outline"
          className="h-7 shrink-0 px-2 text-xs"
          onClick={() => actions.remux(file.path)}
          disabled={file.status.status !== "ready" || locked}
        >
          <Shuffle aria-hidden />
          {fileWork?.state === "done" ? "Remux again" : "Remux"}
        </Button>
      </div>
      {open && (
        <FileDetails {...details} file={file} work={fileWork} reveal={reveal} onRevealed={onRevealed ?? (() => {})} embedded />
      )}
    </li>
  );
}
