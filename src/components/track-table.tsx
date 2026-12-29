import { createContext, useContext, useEffect, useId, useState, type CSSProperties, type KeyboardEvent } from "react";
import {
  AudioLines,
  AudioWaveform,
  Captions,
  Check,
  ChevronDown,
  ChevronRight,
  ChevronUp,
  CircleAlert,
  CopyPlus,
  Ellipsis,
  Eraser,
  FileDown,
  FilePlus,
  FilePlus2,
  FileQuestion,
  Film,
  FolderOpen,
  Info,
  Link2,
  GitCompareArrows,
  ListOrdered,
  Pencil,
  Play,
  Redo2,
  RotateCcw,
  Settings2,
  Trash2,
  TriangleAlert,
  Undo2,
} from "lucide-react";
import type {
  Decision_Serialize,
  ExtractMode,
  HistoryState_Serialize,
  ExternalSource_Serialize,
  FlagStyle,
  MoveDirection,
  Proposal_Serialize,
  ReasonSource,
  TrackChange_Deserialize,
  TrackFlag,
  TrackKind,
  TrackProposal_Serialize,
  SubtitleCheck_Serialize,
  Track_Serialize,
} from "@/bindings";
import { trackLabel } from "@/components/cues-dialog";
import { RowMotion } from "@/components/row-motion";
import { Button } from "@/components/ui/button";
import { Pill } from "@/components/ui/chip";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { ContextMenuArea, DropdownMenuEntries, type MenuEntry } from "@/components/ui/menu-entries";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { splitForMiddleTruncation } from "@/lib/folder-sidebar";
import { compareBlocked as compareBlockedFor, compareTracks, type CompareTrack } from "@/lib/cue-compare";
import { ROW_SELECTED } from "@/lib/selection-styles";
import { LINKED_FRAME, markLinked, revealedStart, type TrackReveal } from "@/lib/linked";
import { sourceTarget } from "@/lib/reason-source";
import { changeRows, kindPillShown, SUBTITLE_KIND, type ChangeRow } from "@/lib/track-changes";
import { carries, FLAG_KEYS, FLAGS } from "@/lib/track-flags";
import { flagColumns, SHOWN_FLAGS, tableColumns, tableMinWidth } from "@/lib/track-columns";
import { formatFrameRate } from "@/lib/frame-rate";
import type { HistoryAction } from "@/lib/history";
import { FOCUS_RING } from "@/lib/focus";
import { blockedProps } from "@/lib/blocked";
import { cn } from "@/lib/utils";

// position, action, ID, type (with codec and channels or cues below, issue #1), language (with
// "was …"), title, the flags (five letter columns, D39, or one column of words, D42), why. What
// changes against the file is in the "Why" part of a row, so the table stays narrow. The widths
// come from one list in `lib/track-columns.ts` (D206).
/** The gap between all columns of the head and the rows (`COLUMN_GAP_REM`). */
const COLUMN_GAP = "gap-x-2";

/** How the flags show (setting, D42); read by the head, the rows and the legend. */
const FlagStyleContext = createContext<FlagStyle>("letters");

function useColumns(): CSSProperties {
  return { gridTemplateColumns: tableColumns(useContext(FlagStyleContext)) };
}

const FOCUS = FOCUS_RING;

/** Heading of a part of an open row ("Why", "Changes"), as the section heads of the legend. */
const PART_HEADING = "text-2xs font-semibold tracking-wider text-muted-foreground uppercase";

const KIND: Record<TrackKind, { label: string; icon: typeof Film; className: string }> = {
  video: { label: "Video", icon: Film, className: "text-category-video" },
  audio: { label: "Audio", icon: AudioLines, className: "text-category-audio" },
  subtitles: { label: "Subtitles", icon: Captions, className: "text-category-subtitle" },
  other: { label: "Other", icon: FileQuestion, className: "text-muted-foreground" },
};

/** True if the user set anything for this track. */
export function hasManual(proposal: TrackProposal_Serialize): boolean {
  return (
    proposal.keepManual ||
    proposal.positionManual ||
    proposal.language.manual ||
    proposal.name.manual ||
    FLAG_KEYS.some((key) => proposal[key].manual)
  );
}

/** One change of the user; resolves to an error message, or `null` when it was applied. */
type OnChange = (change: TrackChange_Deserialize) => Promise<string | null>;

type TrackTableProps = {
  fileName: string;
  tracks: Track_Serialize[];
  proposal: Proposal_Serialize;
  /** What each subtitle track allows, from the backend (D85); none for a file without them. */
  subtitleChecks?: SubtitleCheck_Serialize[];
  /** One change of the user to a track (D23). */
  onChange: (trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  /** Drops the user's changes to a track, or to the whole file (`null`). */
  onRevert: (trackId: number | null) => void;
  /** Moves a kept track one place within its kind. */
  onMove: (trackId: number, direction: MoveDirection) => void;
  /** Opens the dialog that applies the changes to files with the same tracks (D62). */
  onApplyToOthers?: () => void;
  /** Plays the file with a subtitle track in mpv (D64); without it no play buttons. */
  onPlay?: (trackId: number) => void;
  /** Why playing is not possible now (mpv missing), or `null`. */
  playBlocked?: string | null;
  /** Saves a subtitle track as SRT (D65), also without HI or added as a track (D66); without it no menu. */
  onExtract?: (trackId: number, mode: ExtractMode) => void;
  /** Syncs an added subtitle to the audio (D68), in a dialog. */
  onSync?: (trackId: number) => void;
  /** Opens the folder of Muxo's working copies of the added subtitles (D96). */
  onOpenWorkingFolder?: () => void;
  /** Shows the cues of a subtitle track in a dialog (D97). */
  onViewCues?: (trackId: number) => void;
  /**
   * Compares the cues of a subtitle track with another of the file in a dialog (D159): with
   * `other` when the user picked both with Ctrl+click (D216), else with Muxo's guess.
   */
  onCompareCues?: (trackId: number, other?: number) => void;
  /** What undo and redo would change, across all files (D63); without it no buttons. */
  history?: HistoryState_Serialize;
  onHistory?: (action: HistoryAction) => void;
  /** While the file waits for or is in a remux (Inventar 3.10): shown, but not usable. */
  locked?: boolean;
  /** The removed tracks start collapsed (setting, D32); a click on their group toggles them. */
  removedCollapsed?: boolean;
  /** The flags as letters in six columns or as words in one (setting, D42). */
  flagStyle?: FlagStyle;
  /** Rows glide to their new place and new rows fade in (setting "Animate changes", D99). */
  animate?: boolean;
  /** Takes an added subtitle file away (D34). */
  onRemoveExternal?: (trackId: number) => void;
  /** Puts an added subtitle back as it was added (D103). */
  onRestoreExternal?: (trackId: number) => void;
  /** Opens an added subtitle in the Subtitles tab's editor (UI audit P8). */
  onEditExternal?: (trackId: number) => void;
  /** Why an added subtitle cannot be removed now (a sync of it runs, D68 addendum); null when it can. */
  removeBlocked?: (trackId: number) => string | null;
  /** Opens the setting behind a reason (D54); without it the reasons have no links. */
  onOpenSource?: (source: ReasonSource, trackId: number) => void;
  /** Follows a link at a track to another part of the app (D80); without it no such links. */
  onLink?: (link: TrackLink, trackId: number) => void;
  /**
   * The track to show (`TrackReveal`): scrolled into view and framed for a moment, its row open
   * when the user comes back to it from a link (D54 addendum); `onRevealed` says it was shown.
   */
  reveal?: TrackReveal | null;
  onRevealed?: () => void;
};

/**
 * Links at a track to another part of the app (D80): mpv in the Tools view (from the play button
 * while mpv is missing), and the rules of "without HI" (from the subtitle menu).
 */
export type TrackLink = "mpv" | "hiRules";

type Field = "name" | "language";

/**
 * Tracks of one file as the remux writes them (D22, D23), all at a glance: kept tracks first in
 * the proposed order, then the removed ones; each row with its values and "was …", and on request
 * why and what changes against the file ("Why"). Rows as a grid with table roles (style guide 6).
 * No keys of its own (D47): Tab reaches every control in order, as anywhere else.
 */
export function TrackTable({
  fileName,
  tracks,
  proposal,
  subtitleChecks = [],
  onChange,
  onRevert,
  onMove,
  onApplyToOthers,
  onPlay,
  playBlocked = null,
  onExtract,
  onSync,
  onOpenWorkingFolder,
  onViewCues,
  onCompareCues,
  history,
  onHistory,
  locked = false,
  removedCollapsed = false,
  flagStyle = "letters",
  animate = false,
  onRemoveExternal,
  onRestoreExternal,
  onEditExternal,
  removeBlocked,
  onOpenSource,
  onLink,
  reveal = null,
  onRevealed,
}: TrackTableProps) {
  const [start] = useState(() => revealedStart(reveal, proposal.tracks));
  const [open, setOpen] = useState<ReadonlySet<number>>(() => new Set(start.open));
  const [editing, setEditing] = useState<{ id: number; field: Field } | null>(null);
  // `null` follows the setting until the user toggles the group of this file.
  const [removedHidden, setRemovedHidden] = useState<boolean | null>(start.removedHidden);
  const hideRemoved = removedHidden ?? removedCollapsed;
  const removedGroupId = useId();
  const byId = new Map(tracks.map((track) => [track.id, track]));
  const comparable = compareTracks(tracks, proposal.tracks, subtitleChecks, trackLabel);
  // Subtitle tracks picked with Ctrl+click (D216): two of them are compared with each other.
  const [picked, setPicked] = useState<ReadonlySet<number>>(new Set());
  const pick = (id: number) =>
    setPicked((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  // Esc takes back every pick at once (D216 addendum), unless a dialog or menu is open or a field
  // has the focus: their Esc comes first.
  useEffect(() => {
    if (picked.size === 0) return;
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      if (document.querySelector("[role='dialog'], [role='menu'], [role='listbox'][data-state='open']") !== null) return;
      const target = event.target;
      if (target instanceof HTMLElement && target.closest("input, textarea, select, [contenteditable='true']") !== null) return;
      setPicked(new Set());
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [picked]);
  const partnerOf = (id: number) => (picked.size === 2 && picked.has(id) ? [...picked].find((other) => other !== id) : undefined);
  const kept = proposal.tracks.filter((p) => p.keep);
  const removed = proposal.tracks.filter((p) => !p.keep);

  useEffect(() => {
    if (reveal === null) return;
    const row = document.querySelector<HTMLElement>(`[data-track-row="${reveal.trackId}"]`);
    if (row) {
      row.scrollIntoView({ block: "center" });
      markLinked(row);
    }
    onRevealed?.();
  }, [reveal, onRevealed]);

  function toggle(id: number) {
    setOpen((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  const row = (p: TrackProposal_Serialize) => {
    const track = byId.get(p.id);
    if (!track) return null;
    // Where it stands and where it can move come from the backend (D89).
    const position = p.changes.position;
    return (
      <TrackRow
        key={p.id}
        track={track}
        check={subtitleChecks.find((c) => c.track === track.id)}
        proposal={p}
        position={position?.proposed ?? null}
        rows={changeRows(p, proposal.profileIndex)}
        profileName={proposal.profile}
        onOpenSource={onOpenSource && ((source) => onOpenSource(source, p.id))}
        onLink={onLink && ((link) => onLink(link, p.id))}
        expanded={open.has(p.id)}
        editing={editing?.id === p.id ? editing.field : null}
        canMoveUp={p.movable.up}
        canMoveDown={p.movable.down}
        onEdit={(field, refocus) => {
          const closed = editing?.id === p.id ? editing.field : null;
          setEditing(field === null ? null : { id: p.id, field });
          // After Enter or Esc the focus goes back to what opened the field, once it is shown again.
          if (field === null && refocus && closed !== null) {
            requestAnimationFrame(() =>
              document.querySelector<HTMLElement>(`[data-edit-opener="${p.id}-${closed}"]`)?.focus(),
            );
          }
        }}
        onMove={(direction) => onMove(p.id, direction)}
        onPlay={onPlay && (() => onPlay(p.id))}
        playBlocked={playBlocked}
        onExtract={onExtract && ((mode) => onExtract(p.id, mode))}
        onSync={onSync && (() => onSync(p.id))}
        onOpenWorkingFolder={onOpenWorkingFolder}
        onViewCues={onViewCues && (() => onViewCues(p.id))}
        onCompareCues={
          onCompareCues &&
          (() => {
            const other = partnerOf(p.id);
            if (other === undefined) onCompareCues(p.id);
            else onCompareCues(p.id, other);
          })
        }
        compareBlocked={pairBlocked(
          partnerOf(p.id),
          comparable,
          compareBlockedFor(p.id, subtitleChecks.find((c) => c.track === p.id)?.cuesBlocked ?? null, comparable),
        )}
        picked={picked.has(p.id)}
        onPick={track.kind === "subtitles" && onCompareCues ? () => pick(p.id) : undefined}
        onToggle={() => toggle(p.id)}
        onChange={(change) => onChange(p.id, change)}
        onRevert={() => onRevert(p.id)}
        onRemoveExternal={onRemoveExternal && (() => onRemoveExternal(p.id))}
        removeBlocked={removeBlocked?.(p.id) ?? null}
        onRestoreExternal={onRestoreExternal && (() => onRestoreExternal(p.id))}
        onEditExternal={onEditExternal && (() => onEditExternal(p.id))}
      />
    );
  };

  return (
    // `inert` takes the whole table out of focus and clicks while it is locked; the state line
    // beside the title says why on hover, the bottom bar shows the progress (D125).
    <FlagStyleContext.Provider value={flagStyle}>
    <div className={cn("flex min-w-fit flex-col", locked && "opacity-60")} inert={locked}>
      <ProposalSummary
        proposal={proposal}
        onRevertAll={() => onRevert(null)}
        onApplyToOthers={onApplyToOthers}
        history={history}
        onHistory={onHistory}
      />
      <RowMotion animate={animate}>
      <div
        role="table"
        aria-label={`Tracks of ${fileName}`}
        style={{ minWidth: tableMinWidth(flagStyle) }}
      >
        <TableHeader />
        {kept.map(row)}
        {removed.length > 0 && (
          <div role="row" data-motion="removed-group" className="border-b bg-muted/40 px-2 py-0.5">
            <span role="cell">
              <button
                type="button"
                aria-expanded={!hideRemoved}
                aria-controls={removedGroupId}
                onClick={() => setRemovedHidden(!hideRemoved)}
                className="flex items-center gap-1.5 rounded-md px-2 py-1 text-2xs font-semibold uppercase tracking-wider text-muted-foreground outline-hidden hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
              >
                {hideRemoved ? (
                  <ChevronRight className="h-3.5 w-3.5" aria-hidden />
                ) : (
                  <ChevronDown className="h-3.5 w-3.5" aria-hidden />
                )}
                Removed <span className="tabular-nums opacity-70">{removed.length}</span>
                {hideRemoved && <span className="normal-case tracking-normal font-normal">· hidden</span>}
              </button>
            </span>
          </div>
        )}
        <div id={removedGroupId} role="rowgroup" className="contents">
          {!hideRemoved && removed.map(row)}
        </div>
      </div>
      </RowMotion>
    </div>
    </FlagStyleContext.Provider>
  );
}

function TableHeader() {
  const columns = useColumns();
  const words = useContext(FlagStyleContext) === "words";
  return (
    <div
      role="row"
      className={cn(
        "sticky top-0 z-10 grid h-8 items-center border-b bg-card px-4",
        COLUMN_GAP,
        "text-2xs font-semibold uppercase tracking-wider text-muted-foreground",
      )}
      style={columns}
    >
      <span role="columnheader" title="Position after the remux">
        #
      </span>
      <span role="columnheader">Action</span>
      <span role="columnheader" title="Track ID in the file">
        ID
      </span>
      <span
        role="columnheader"
        title="Kind of track; below it the codec and the channels, for subtitles the number of entries (few entries usually mean forced subtitles)"
      >
        Type
      </span>
      <span
        role="columnheader"
        title="The language tag of the file (IETF), unless you changed it; click to change it"
      >
        Lang
      </span>
      <span role="columnheader">Title</span>
      {words ? (
        <span role="columnheader" title="Click a flag to switch it; Default is one per kind (audio, subtitles)">
          Flags
        </span>
      ) : (
        <span role="columnheader" className="grid justify-items-center" style={flagColumns("letters")}>
          <span className="sr-only">Flags</span>
          {SHOWN_FLAGS.map((key) => (
            <span
              key={key}
              aria-hidden
              title={
                key === "default"
                  ? "Default track: one per kind (audio, subtitles). Click to choose; click again to clear."
                  : `${FLAGS[key].title}. Click to switch.`
              }
            >
              {FLAGS[key].short}
            </span>
          ))}
        </span>
      )}
      <span role="columnheader">
        <span className="sr-only">Reasons and changes</span>
      </span>
    </div>
  );
}

/**
 * Which profile applies, warnings and the user's changes. The original language and where it
 * comes from stand in the row above (D40).
 */
function ProposalSummary({
  proposal,
  onRevertAll,
  onApplyToOthers,
  history,
  onHistory,
}: {
  proposal: Proposal_Serialize;
  onRevertAll: () => void;
  onApplyToOthers?: () => void;
  history?: HistoryState_Serialize;
  onHistory?: (action: HistoryAction) => void;
}) {
  return (
    <div className="flex flex-col gap-1 border-b px-4 py-2 text-xs">
      <p>
        <span className="font-semibold">Profile:</span> {proposal.profile ?? "none"}{" "}
        <span className="text-muted-foreground">· {proposal.profileReason}</span>
      </p>
      {proposal.warnings.map((warning) => (
        <p key={warning} role="status" className="flex items-center gap-1.5 text-warning">
          <TriangleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {warning}
        </p>
      ))}
      <p className="flex items-center gap-2">
        {/* A fixed width, so the buttons after it do not move with the text (D38). */}
        <span className="w-28 shrink-0 tabular-nums text-muted-foreground">
          {proposal.editCount === 0
            ? "No changes by you"
            : `${proposal.editCount} ${proposal.editCount === 1 ? "change" : "changes"} by you`}
        </span>
        {history && onHistory && (
          <span className="flex items-center">
            <Button
              size="icon-sm"
              variant="ghost"
              className="h-7 w-7"
              aria-label={history.undo === null ? "Undo" : `Undo: ${history.undo}`}
              aria-keyshortcuts="Control+Z"
              title={history.undo === null ? "Nothing to undo" : `Undo: ${history.undo} (Ctrl+Z)`}
              disabled={history.undo === null}
              onClick={() => onHistory("undo")}
            >
              <Undo2 aria-hidden />
            </Button>
            <Button
              size="icon-sm"
              variant="ghost"
              className="h-7 w-7"
              aria-label={history.redo === null ? "Redo" : `Redo: ${history.redo}`}
              aria-keyshortcuts="Control+Y Control+Shift+Z"
              title={history.redo === null ? "Nothing to redo" : `Redo: ${history.redo} (Ctrl+Y)`}
              disabled={history.redo === null}
              onClick={() => onHistory("redo")}
            >
              <Redo2 aria-hidden />
            </Button>
          </span>
        )}
        <Button
          size="sm"
          variant="outline"
          className="h-7 px-2 text-xs"
          disabled={proposal.editCount === 0}
          onClick={onRevertAll}
        >
          <RotateCcw aria-hidden />
          Revert all changes
        </Button>
        {onApplyToOthers && (
          <Button
            size="sm"
            variant="outline"
            className="h-7 px-2 text-xs"
            disabled={proposal.editCount === 0}
            onClick={onApplyToOthers}
          >
            <CopyPlus aria-hidden />
            Apply to other files…
          </Button>
        )}
        <TrackLegend />
      </p>
    </div>
  );
}

/**
 * What the marks, flag letters and keys of the table mean, behind a button so they take no room
 * above the table (D39). The flag letters come from the same list as the column heads.
 */
function TrackLegend() {
  const words = useContext(FlagStyleContext) === "words";
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button size="sm" variant="ghost" className="h-7 px-2 text-xs">
          <Info aria-hidden />
          Legend
        </Button>
      </PopoverTrigger>
      <PopoverContent align="start" className="flex w-96 flex-col gap-3 text-xs">
        <section aria-label="Marks" className="flex flex-col gap-1.5">
          <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Marks</h3>
          <span className="flex items-center gap-2">
            <span className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-sm border border-primary bg-primary text-primary-foreground">
              <Check className="h-2.5 w-2.5" aria-hidden />
            </span>
            Flag on
          </span>
          <span className="flex items-center gap-2">
            <span className="inline-flex h-3.5 w-3.5 items-center justify-center rounded-full border border-primary">
              <span className="h-1.5 w-1.5 rounded-full bg-primary" />
            </span>
            Default track (one per kind)
          </span>
          <span className="flex items-center gap-2">
            <span className="inline-flex h-3.5 w-3.5 items-center justify-center" aria-hidden>
              <span className="h-1.5 w-1.5 rounded-full bg-primary" />
            </span>
            Set by you
          </span>
          <span className="flex items-center gap-2">
            <Pill variant="outlined">VI</Pill>
            Visual impaired (audio description)
          </span>
        </section>
        <section aria-label="Flags" className="flex flex-col gap-1.5">
          <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Flags</h3>
          <dl className={cn("grid gap-x-2 gap-y-1", words ? "grid-cols-[4rem_1fr]" : "grid-cols-[2rem_1fr]")}>
            {SHOWN_FLAGS.map((key) => (
              <div key={key} className="contents">
                <dt className={cn("font-semibold", !words && "font-mono")}>{words ? FLAGS[key].word : FLAGS[key].short}</dt>
                <dd>{FLAGS[key].title}</dd>
              </div>
            ))}
          </dl>
        </section>
        <section aria-label="Changing" className="flex flex-col gap-1.5">
          <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Changing</h3>
          <p>
            Click a language or the pencil to change it. Click a value you set again to return to the
            proposal.
          </p>
        </section>
      </PopoverContent>
    </Popover>
  );
}

/**
 * Plays the file with this subtitle track in mpv, in mpv's own window (D64). Blocked with the
 * reason in its tooltip while mpv is missing or the copy of an added subtitle is gone. While mpv
 * is missing it leads to mpv in the Tools view instead, if `onShowMpv` is given (D80).
 */
function PlayButton({
  track,
  blocked,
  onPlay,
  onShowMpv,
}: {
  track: Track_Serialize;
  blocked: string | null;
  onPlay: () => void;
  onShowMpv?: () => void;
}) {
  const why = blocked ?? (track.external?.missing ? "Muxo's copy of this subtitle is missing" : null);
  const label = `Play with subtitle track ${track.id} (mpv)`;
  if (blocked !== null && onShowMpv) {
    return (
      <Button
        size="icon-sm"
        variant="ghost"
        className="h-6 w-6 text-muted-foreground hover:text-foreground"
        aria-label={`${label}: ${blocked}. Show mpv in Tools`}
        title={`${blocked}: click to show it in Tools`}
        onClick={onShowMpv}
      >
        <Play className="size-3.5" aria-hidden />
      </Button>
    );
  }
  // Blocked with its reason in the tooltip (style guide §7, G5), not `disabled`.
  const off = blockedProps(why, label, "Play the file with this subtitle in mpv", "ghost");
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      {...off}
      aria-label={off["aria-label"] ?? label}
      className={cn("h-6 w-6 text-muted-foreground hover:text-foreground", off.className)}
      onClick={() => {
        if (why === null) onPlay();
      }}
    >
      <Play className="size-3.5" aria-hidden />
    </Button>
  );
}

/**
 * What else can be done with a subtitle track of the file: save it as SRT (D65), also without the
 * text for the hearing impaired, or add that as a track (D66); blocked with the backend's reason
 * (D85) for an image subtitle. `onHiRules` opens the rules of "without HI" in the settings (D80).
 */
function subtitleMenu(
  blocked: string | null,
  onExtract: (mode: ExtractMode) => void,
  onHiRules?: () => void,
  cues?: CuesEntry,
): MenuEntry[] {
  const item = ({ mode, label, Icon }: (typeof EXTRACT_ITEMS)[number]): MenuEntry => ({
    kind: "item",
    key: mode,
    label,
    icon: Icon,
    blocked,
    onSelect: () => onExtract(mode),
  });
  // Adding first, the exports below it (wish of the user, D97).
  const [add, ...exports] = EXTRACT_ITEMS;
  return [
    ...(add ? [item(add), { kind: "separator" as const, key: "export-line" }] : []),
    ...exports.map(item),
    ...(blocked !== null ? [{ kind: "note" as const, key: "why", text: blocked }] : []),
    ...cuesEntries(cues, blocked),
    ...(onHiRules
      ? [
          { kind: "separator" as const, key: "rules-line" },
          { kind: "item" as const, key: "rules", label: "Rules for “without HI”…", icon: Settings2, onSelect: onHiRules },
        ]
      : []),
  ];
}

/**
 * What can be done with an added subtitle (D68): sync it to the audio, blocked with the backend's
 * reason (D85) while Muxo's copy is missing or it is no SRT; and show where Muxo keeps its copy
 * (D96).
 */
function addedSubtitleMenu(
  blocked: string | null,
  onSync: () => void,
  onOpenWorkingFolder?: () => void,
  cues?: CuesEntry,
  restore?: RestoreEntry,
  onEdit?: () => void,
): MenuEntry[] {
  return [
    // Timing, the HI preview and the batch live in the Subtitles tab; one way there (UI audit P8).
    ...(onEdit
      ? [
          { kind: "item" as const, key: "edit", label: "Edit in Subtitles tab…", icon: Captions, onSelect: onEdit },
          { kind: "separator" as const, key: "edit-line" },
        ]
      : []),
    { kind: "item", key: "sync", label: "Sync to audio…", icon: AudioWaveform, blocked, onSelect: onSync },
    ...(blocked !== null ? [{ kind: "note" as const, key: "why", text: blocked }] : []),
    ...(restore ? [restoreItem(restore)] : []),
    ...cuesEntries(cues, blocked),
    ...(onOpenWorkingFolder
      ? [
          { kind: "separator" as const, key: "folder-line" },
          {
            kind: "item" as const,
            key: "folder",
            label: "Open working folder",
            icon: FolderOpen,
            onSelect: onOpenWorkingFolder,
          },
        ]
      : []),
  ];
}

/** "Restore original" of an added subtitle (D103), blocked with the backend's reason. */
type RestoreEntry = { blocked: string | null; onSelect: () => void };

/** Puts the subtitle back as it was added; the reason it cannot is its tooltip (D103). */
function restoreItem(restore: RestoreEntry): MenuEntry {
  return {
    kind: "item",
    key: "restore",
    label: "Restore original",
    icon: Undo2,
    blocked: restore.blocked,
    onSelect: restore.onSelect,
  };
}

/**
 * Why "Compare cues…" cannot compare two picked tracks (D216): the other one has no readable cues.
 * Without a picked partner, the reason of the row itself.
 */
function pairBlocked(partner: number | undefined, comparable: readonly CompareTrack[], own: string | null): string | null {
  if (partner === undefined || own !== null) return own;
  return comparable.some((t) => t.id === partner) ? null : `Track ${partner} has no cues Muxo can read.`;
}

/** "View cues…" of a subtitle track (D97), blocked with the backend's reason. */
type CuesEntry = {
  blocked: string | null;
  onSelect: () => void;
  /** "Compare cues…" (D159), when the table offers it. */
  compare?: { blocked: string | null; onSelect: () => void };
};

/**
 * "View cues…" below a line, to check whether Muxo took a track for forced, SDH or commentary
 * rightly (D97). Its reason is a note only when the menu does not say it already (`shown`).
 */
function cuesEntries(cues: CuesEntry | undefined, shown: string | null): MenuEntry[] {
  if (!cues) return [];
  return [
    { kind: "separator", key: "cues-line" },
    { kind: "item", key: "cues", label: "View cues…", icon: ListOrdered, blocked: cues.blocked, onSelect: cues.onSelect },
    ...(cues.compare
      ? [
          {
            kind: "item" as const,
            key: "compare-cues",
            label: "Compare cues…",
            icon: GitCompareArrows,
            blocked: cues.compare.blocked,
            onSelect: cues.compare.onSelect,
          },
        ]
      : []),
    ...(cues.blocked !== null && cues.blocked !== shown
      ? [{ kind: "note" as const, key: "cues-why", text: cues.blocked }]
      : []),
    // Its own reason only when the line above does not give it already.
    ...(cues.compare?.blocked != null && cues.compare.blocked !== cues.blocked && cues.compare.blocked !== shown
      ? [{ kind: "note" as const, key: "compare-why", text: cues.compare.blocked }]
      : []),
  ];
}

/** "⋯" at a subtitle track: the same entries as a right-click on its row (D94). */
function TrackMenuButton({ track, entries }: { track: Track_Serialize; entries: readonly MenuEntry[] }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          className="h-6 w-6 text-muted-foreground hover:text-foreground"
          aria-label={`More for subtitle track ${track.id}`}
          title="More for this subtitle"
        >
          <Ellipsis className="size-3.5" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        <DropdownMenuEntries entries={entries} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/**
 * The menu's ways to take a subtitle track out (D65, D66): exported to a place the user chooses,
 * or added as a track, which leaves only Muxo's copy (D96).
 */
const EXTRACT_ITEMS: { mode: ExtractMode; label: string; Icon: typeof FileDown }[] = [
  { mode: "addNoHi", label: "Add as track without HI", Icon: FilePlus2 },
  { mode: "srt", label: "Export as SRT…", Icon: FileDown },
  { mode: "noHi", label: "Export as SRT without HI…", Icon: Eraser },
];

type TrackRowProps = {
  track: Track_Serialize;
  /** What the subtitle track allows, from the backend (D85); `undefined` for other tracks. */
  check: SubtitleCheck_Serialize | undefined;
  proposal: TrackProposal_Serialize;
  /** Position after the remux; `null` for a removed track. */
  position: number | null;
  /** What the remux writes for the track and why, line by line (`changeRows`). */
  rows: ChangeRow[];
  expanded: boolean;
  /** The field open for typing, if any. */
  editing: Field | null;
  canMoveUp: boolean;
  canMoveDown: boolean;
  /** Opens a field, or closes it (`null`); `refocus` puts the focus back on what opened it. */
  onEdit: (field: Field | null, refocus: boolean) => void;
  onMove: (direction: MoveDirection) => void;
  onToggle: () => void;
  onChange: OnChange;
  onRevert: () => void;
  /** Takes an added subtitle file away (D34); only for such tracks. */
  onRemoveExternal?: () => void;
  /** Why it cannot be taken away now (a sync of it runs, D68 addendum); null when it can. */
  removeBlocked: string | null;
  /** Puts an added subtitle back as it was added (D103); only for such tracks. */
  onRestoreExternal?: () => void;
  /** Opens it in the Subtitles tab's editor; only for added subtitles (UI audit P8). */
  onEditExternal?: () => void;
  /** Plays the file with this subtitle track in mpv (D64). */
  onPlay?: () => void;
  playBlocked: string | null;
  /** Saves this subtitle track as SRT (D65, D66); only for the file's own subtitle tracks. */
  onExtract?: (mode: ExtractMode) => void;
  /** Syncs this added subtitle to the audio (D68). */
  onSync?: () => void;
  /** Opens the folder of Muxo's working copies (D96). */
  onOpenWorkingFolder?: () => void;
  /** Shows the cues of this subtitle track (D97). */
  onViewCues?: () => void;
  /** Compares its cues with another subtitle track (D159), blocked with this reason. */
  onCompareCues?: () => void;
  compareBlocked?: string | null;
  /** Picked with Ctrl+click for "Compare cues…" (D216). */
  picked?: boolean;
  /** Ctrl+click on the row picks it or takes it out; only subtitle tracks. */
  onPick?: () => void;
  /** The profile that applies, to name a link to it. */
  profileName: string | null;
  onOpenSource?: (source: ReasonSource) => void;
  onLink?: (link: TrackLink) => void;
};

function TrackRow({
  track,
  check,
  proposal,
  position,
  rows,
  expanded,
  editing,
  canMoveUp,
  canMoveDown,
  onEdit,
  onMove,
  onToggle,
  onChange,
  onRevert,
  onRemoveExternal,
  removeBlocked,
  onRestoreExternal,
  onEditExternal,
  onPlay,
  playBlocked,
  onExtract,
  onSync,
  onOpenWorkingFolder,
  onViewCues,
  onCompareCues,
  compareBlocked = null,
  picked = false,
  onPick,
  profileName,
  onOpenSource,
  onLink,
}: TrackRowProps) {
  const columns = useColumns();
  const words = useContext(FlagStyleContext) === "words";
  const kind = KIND[track.kind];
  const Icon = kind.icon;
  const frameRate = formatFrameRate(track.frameDurationNs);
  const reasonsId = `track-reasons-${track.id}`;
  const changes = rows.filter((line) => line.changed).map((line) => line.label);
  const cues: CuesEntry | undefined = onViewCues && {
    blocked: check?.cuesBlocked ?? null,
    onSelect: onViewCues,
    compare: onCompareCues && { blocked: compareBlocked, onSelect: onCompareCues },
  };
  // The subtitle's menu, for "⋯" and a right-click on the row (D94); other tracks have none.
  const menu =
    track.kind !== "subtitles"
      ? null
      : !track.external && onExtract
        ? subtitleMenu(check?.saveBlocked ?? null, onExtract, onLink && (() => onLink("hiRules")), cues)
        : track.external && onSync
          ? addedSubtitleMenu(
              check?.processBlocked ?? null,
              onSync,
              onOpenWorkingFolder,
              cues,
              onRestoreExternal && { blocked: check?.restoreBlocked ?? null, onSelect: onRestoreExternal },
              onEditExternal,
            )
          : null;

  return (
    <>
      <ContextMenuArea entries={menu}>
        <div
          role="row"
          // Found again by a link back from the settings (D54 addendum).
          data-track-row={track.id}
          // Glides to its new place after a change (D99).
          data-motion={`track-${track.id}`}
          // Ctrl+click (⌘ on a Mac) picks a subtitle track for "Compare cues…" (D216); not on its
          // buttons and fields.
          onClick={(e) => {
            if (!onPick || !(e.ctrlKey || e.metaKey)) return;
            if (e.target instanceof Element && e.target.closest("button, input, select, a, [role='menuitem']") !== null) return;
            onPick();
          }}
          onMouseDown={(e) => onPick && (e.ctrlKey || e.metaKey) && e.preventDefault()}
          aria-selected={onPick ? picked : undefined}
          className={cn(
            // One height for every row (issue #1): no cell takes more than two lines.
            "group grid h-12 items-center border-b px-4 py-1.5 text-sm",
            picked ? ROW_SELECTED : "hover:bg-accent/50",
            LINKED_FRAME,
            "data-[linked]:ring-inset",
            COLUMN_GAP,
            // Removed tracks stay readable (G16, D212): grey text, not a faded row; the group
            // "Removed" sets them apart.
            !proposal.keep && "text-muted-foreground",
          )}
          style={columns}
        >
          <span role="cell" className="flex items-center gap-1 tabular-nums">
            {position ?? <span className="text-muted-foreground">–</span>}
            {proposal.positionManual && <ManualDot />}
            {proposal.keep && (
              <span className="ml-auto flex flex-col opacity-0 group-focus-within:opacity-100 group-hover:opacity-100">
                <MoveButton direction="up" trackId={track.id} disabled={!canMoveUp} onMove={onMove} />
                <MoveButton direction="down" trackId={track.id} disabled={!canMoveDown} onMove={onMove} />
              </span>
            )}
          </span>
          <span role="cell">
            {track.external ? (
              <AddedMark source={track.external} onRemove={onRemoveExternal} blocked={removeBlocked} />
            ) : (
              <KeepSwitch
                track={track}
                proposal={proposal}
                onSwitch={() => void onChange({ flag: "keep", value: !proposal.keep })}
              />
            )}
          </span>
          <span role="cell" className="tabular-nums text-muted-foreground">
            {track.id}
          </span>
          <span role="cell" className="flex min-w-0 flex-col">
            <span className="flex items-center gap-1.5">
              <Icon className={cn("h-4 w-4 shrink-0", kind.className)} aria-hidden />
              {kind.label}
              {track.kind === "subtitles" && onPlay && (
                <PlayButton
                  track={track}
                  blocked={playBlocked}
                  onPlay={onPlay}
                  onShowMpv={onLink && (() => onLink("mpv"))}
                />
              )}
              {menu !== null && <TrackMenuButton track={track} entries={menu} />}
            </span>
            {/* Codec and the frame rate (D163), the channels or, for subtitles, the cues under the kind
                instead of columns of their own (issue #1). */}
            <span className="truncate text-2xs text-muted-foreground" title={typeDetail(track, proposal)}>
              {proposal.codec}
              {frameRate !== null && ` · ${frameRate}`}
              {proposal.channels !== null && ` · ${proposal.channels}`}
              {track.kind === "subtitles" && (
                <>
                  {" · "}
                  <CueCount track={track} /> {track.cues === 1 ? "cue" : "cues"}
                </>
              )}
            </span>
          </span>
          <span role="cell" className="min-w-0">
            <LanguageCell
              track={track}
              proposal={proposal}
              editing={editing === "language"}
              onEdit={(open, refocus) => onEdit(open ? "language" : null, refocus)}
              onChange={onChange}
            />
          </span>
          <span role="cell" className="min-w-0">
            <NameCell
              track={track}
              proposal={proposal}
              editing={editing === "name"}
              onEdit={(open, refocus) => onEdit(open ? "name" : null, refocus)}
              onChange={onChange}
            />
          </span>
          {words ? (
            // One fixed place per flag, the same in every row, so a word always sits in the same place.
            <span role="cell" className="grid" style={flagColumns("words")}>
              {SHOWN_FLAGS.map((key) =>
                carries(track.kind, key) ? (
                  <FlagWord
                    key={key}
                    flag={key}
                    trackId={track.id}
                    kept={proposal.keep}
                    decision={proposal[key]}
                    onSwitch={() => void onChange({ flag: key, value: !proposal[key].value })}
                  />
                ) : (
                  <span key={key} aria-hidden />
                ),
              )}
            </span>
          ) : (
            <span role="cell" className="grid items-center justify-items-center" style={flagColumns("letters")}>
              {SHOWN_FLAGS.map((key) => (
                <FlagCell
                  key={key}
                  flag={key}
                  trackId={track.id}
                  applicable={carries(track.kind, key)}
                  kept={proposal.keep}
                  decision={proposal[key]}
                  onSwitch={() => void onChange({ flag: key, value: !proposal[key].value })}
                />
              ))}
            </span>
          )}
          <span role="cell">
            <Button
              size="sm"
              variant="ghost"
              className="h-6 px-2 text-xs"
              aria-expanded={expanded}
              aria-controls={reasonsId}
              aria-label={`Why: reasons and changes for track ${track.id}`}
              // The changes without opening the row; the open row lists them beside the reasons.
              title={changes.length > 0 ? changes.join("\n") : "No changes"}
              onClick={onToggle}
            >
              Why
            </Button>
          </span>
        </div>
      </ContextMenuArea>
      {expanded && (
        <div role="row" id={reasonsId} data-motion={`why-${track.id}`} className="flex items-start gap-6 border-b bg-muted/40 px-4 py-2 text-xs">
          {/* One line per value: on the left what the remux writes (changes in medium weight,
              values that stay muted), on the right why, so each reason sits beside its value. */}
          <div
            role="cell"
            className="grid min-w-0 flex-1 grid-cols-[minmax(12rem,max-content)_1fr] gap-x-6 gap-y-0.5 select-text"
          >
            <span className={PART_HEADING} title="What the remux writes; changes against the file stand out">
              Changes
            </span>
            <span className={PART_HEADING}>Why</span>
            {rows.map((line) => (
              <div key={line.label} className="contents">
                <span className={cn("min-w-0", line.changed ? "font-medium" : "text-muted-foreground")}>
                  {line.label}
                  {line.changed && <span className="sr-only"> (changed)</span>}
                </span>
                <span className="flex min-w-0 items-start gap-1">
                  <span className="min-w-0">
                    <span className="sr-only">Why: </span>
                    {line.reason ?? <span className="text-muted-foreground">–</span>}
                  </span>
                  {line.source !== null && onOpenSource && (
                    <SourceLink source={line.source} profileName={profileName} onOpen={onOpenSource} />
                  )}
                </span>
              </div>
            ))}
          </div>
          {hasManual(proposal) && (
            <span role="cell">
              <Button size="sm" variant="outline" className="h-7 px-2 text-xs" onClick={onRevert}>
                <RotateCcw aria-hidden />
                Reset this track
              </Button>
            </span>
          )}
        </div>
      )}
    </>
  );
}

/**
 * A small link behind a reason to the setting it comes from (D54): the settings page at its
 * section, or for the original language the file's own dialog. Named in its label and tooltip.
 */
function SourceLink({
  source,
  profileName,
  onOpen,
}: {
  source: ReasonSource;
  profileName: string | null;
  onOpen: (source: ReasonSource) => void;
}) {
  const { label } = sourceTarget(source, profileName);
  return (
    <Button
      size="icon"
      variant="ghost"
      className="size-5 shrink-0 text-muted-foreground hover:text-foreground"
      aria-label={`Open setting: ${label}`}
      title={`Open setting: ${label}`}
      onClick={() => onOpen(source)}
    >
      <Link2 className="size-3" aria-hidden />
    </Button>
  );
}

/**
 * The tooltip of the codec line: the codec (and mkvmerge's name if it differs, with ffprobe's
 * profile that adds Atmos or DTS:X, D178), the frame rate (D163) and the channels.
 */
export function typeDetail(track: Track_Serialize, proposal: TrackProposal_Serialize): string {
  const profile = track.audioProfile ? `, profile "${track.audioProfile}"` : "";
  const codec =
    proposal.codec === track.codec && profile === ""
      ? track.codec
      : `${proposal.codec} (${track.codec} in the file${profile})`;
  const frameRate = formatFrameRate(track.frameDurationNs);
  const withRate = frameRate === null ? codec : `${codec}, ${frameRate}`;
  return track.channels == null ? withRate : `${withRate}, ${track.channels} channels`;
}

/**
 * An added subtitle file in the place of the keep switch (D34 addendum, as in the old app): it is
 * kept until the bin takes it away. "Added" names it, with the file name in the tooltip; "Missing"
 * when Muxo's copy is gone (the remux is refused then; the tooltip says so).
 */
function AddedMark({
  source,
  onRemove,
  blocked,
}: {
  source: ExternalSource_Serialize;
  onRemove?: () => void;
  /** Why it cannot be removed now (D68 addendum); null when it can. */
  blocked: string | null;
}) {
  const label = `Remove the added subtitle ${source.fileName}`;
  const off = blockedProps(blocked, label, "Remove this added subtitle (the file on disk stays)", "ghost");
  return (
    <span className="flex items-center gap-1">
      {onRemove ? (
        <Button
          size="sm"
          variant="ghost"
          {...off}
          aria-label={off["aria-label"] ?? label}
          className={cn(
            "h-6 w-8 shrink-0 p-0 text-destructive hover:bg-destructive/10 hover:text-destructive",
            off.className,
          )}
          onClick={() => {
            if (blocked === null) onRemove();
          }}
        >
          <Trash2 className="size-3.5" aria-hidden />
        </Button>
      ) : (
        <FilePlus className="mx-2 size-3.5 shrink-0 text-muted-foreground" aria-hidden />
      )}
      {source.missing ? (
        <span
          className="flex min-w-0 items-center gap-1 text-xs text-warning"
          title={`${source.fileName}: Muxo's copy is gone. The remux is refused until it is back or removed.`}
        >
          <TriangleAlert className="size-3 shrink-0" aria-hidden />
          <span className="truncate">Missing</span>
        </span>
      ) : (
        <span className="truncate" title={`Added from ${source.fileName}`}>
          Added
        </span>
      )}
    </span>
  );
}

/** One of the two small arrows that move a kept track within its kind. */
function MoveButton({
  direction,
  trackId,
  disabled,
  onMove,
}: {
  direction: MoveDirection;
  trackId: number;
  disabled: boolean;
  onMove: (direction: MoveDirection) => void;
}) {
  const Arrow = direction === "up" ? ChevronUp : ChevronDown;
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={() => onMove(direction)}
      aria-label={`Move track ${trackId} ${direction}`}
      title={direction === "up" ? "Move up" : "Move down"}
      // 18 × 24 px, as much as two stacked arrows get in a row (G21, D212), with the app's focus ring.
      className={cn(
        "flex h-4.5 w-6 items-center justify-center rounded-sm text-muted-foreground hover:bg-accent hover:text-foreground disabled:opacity-30",
        FOCUS,
      )}
    >
      <Arrow className="h-3 w-3" aria-hidden />
    </button>
  );
}

type CellEditProps = {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  /** The field is open (by a click). */
  editing: boolean;
  /** Opens or closes the field; `refocus` puts the focus back on what opened it. */
  onEdit: (open: boolean, refocus: boolean) => void;
  onChange: OnChange;
};

/** The track's language: click to type another code (Enter saves, Esc cancels, empty: the file's). */
function LanguageCell({ track, proposal, editing, onEdit, onChange }: CellEditProps) {
  const { language } = proposal;
  const was = language.value !== language.inFile ? `was ${(language.inFile ?? "und").toUpperCase()}` : null;
  if (editing) {
    return (
      <TextEdit
        label={`Language of track ${track.id}`}
        initial={language.value ?? ""}
        placeholder="e.g. de"
        mono
        onSave={(value) => onChange({ flag: "language", value: value.trim() === "" ? null : value.trim() })}
        onDone={(refocus) => onEdit(false, refocus)}
      />
    );
  }
  return (
    <span className="flex min-w-0 items-center gap-1.5">
      <button
        type="button"
        data-edit-opener={`${track.id}-language`}
        onClick={() => onEdit(true, false)}
        aria-label={`Language of track ${track.id}: ${language.value ?? "und"}. Change`}
        title="Click to change the language"
        className={cn("flex items-center gap-1 rounded-sm hover:bg-accent", FOCUS)}
      >
        <LanguageBadge code={language.value} />
        {language.manual && <ManualDot />}
      </button>
      {was && <span className="truncate text-2xs whitespace-nowrap text-muted-foreground">{was}</span>}
    </span>
  );
}

/**
 * The track's name: the pencil opens a field (Enter saves, Esc cancels, empty: no title).
 * A name that differs from the file shows the file's below it, as in the old app (D42); a click
 * on it takes it, as if typed by hand.
 */
function NameCell({ track, proposal, editing, onEdit, onChange }: CellEditProps) {
  const { name } = proposal;
  const changed = (name.value ?? "") !== (name.inFile ?? "");
  if (editing) {
    return (
      <TextEdit
        label={`Name of track ${track.id}`}
        initial={name.value ?? ""}
        placeholder="No title"
        onSave={(value) => onChange({ flag: "name", value })}
        onDone={(refocus) => onEdit(false, refocus)}
      />
    );
  }
  const fileName = name.inFile;
  return (
    <span className="flex min-w-0 flex-col">
      <span className="flex min-w-0 items-center gap-1.5">
        {name.value === null ? (
          <span className="text-muted-foreground">No title</span>
        ) : (
          <MiddleTruncated text={name.value} />
        )}
        {name.manual && <ManualDot />}
        {/* The kind only where the title does not say it already (W4, D206). */}
        {proposal.subtitleKind && kindPillShown(proposal.subtitleKind, name.value) && (
          <Pill>{SUBTITLE_KIND[proposal.subtitleKind]}</Pill>
        )}
        {track.flags.visualImpaired && (
          <Pill variant="outlined" title="Visual impaired (audio description)">
            VI
          </Pill>
        )}
        {/* Small and only under the mouse or with focus in the row (D39); it keeps its place while
            hidden, so nothing moves. */}
        <Button
          size="sm"
          variant="ghost"
          data-edit-opener={`${track.id}-name`}
          className="h-5 w-5 shrink-0 p-0 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
          aria-label={`Rename track ${track.id}`}
          title="Rename"
          onClick={() => onEdit(true, false)}
        >
          <Pencil className="size-3" aria-hidden />
        </Button>
      </span>
      {changed &&
        (fileName ? (
          <button
            type="button"
            title="Click to use the title from the file"
            onClick={() => onChange({ flag: "name", value: fileName })}
            // A renamed title is normal work, not a case to check: muted, not yellow (G10, D206).
            className={cn("self-start truncate rounded-sm text-2xs text-muted-foreground underline-offset-2 hover:underline", FOCUS)}
          >
            was “{fileName}”
          </button>
        ) : (
          <span className="truncate text-2xs text-muted-foreground">no title in the file</span>
        ))}
    </span>
  );
}

/**
 * A field typed in a table cell: Enter saves (the backend checks the value and answers with a
 * message shown below), Esc or leaving the field cancels. After Enter or Esc the focus goes back
 * to the button that opened it (`onDone(true)`); leaving the field leaves it where the user put it.
 */
function TextEdit({
  label,
  initial,
  placeholder,
  mono = false,
  onSave,
  onDone,
}: {
  label: string;
  initial: string;
  placeholder: string;
  mono?: boolean;
  onSave: (value: string) => Promise<string | null>;
  onDone: (refocus: boolean) => void;
}) {
  const [value, setValue] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const errorId = useId();

  async function save() {
    setBusy(true);
    const message = await onSave(value);
    setBusy(false);
    if (message === null) onDone(true);
    else setError(message);
  }

  function keyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      void save();
    } else if (event.key === "Escape") {
      event.preventDefault();
      onDone(true);
    }
  }

  return (
    // The message floats below the field, so the row keeps its height (style guide "Eingabe in
    // der Tabelle").
    <span className="relative flex min-w-0">
      <input
        // Opened on purpose (a click); the field is what the user works on now.
        autoFocus
        type="text"
        value={value}
        disabled={busy}
        onChange={(event) => {
          setValue(event.target.value);
          setError(null);
        }}
        onKeyDown={keyDown}
        onBlur={() => {
          if (!busy) onDone(false);
        }}
        aria-label={`${label}. Enter saves, Escape cancels`}
        title="Enter saves, Esc cancels"
        aria-invalid={error !== null}
        aria-describedby={error ? errorId : undefined}
        placeholder={placeholder}
        className={cn(
          "h-6 w-full min-w-0 rounded-md border bg-background px-1.5 text-xs placeholder:text-muted-foreground",
          "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
          "aria-[invalid=true]:border-destructive",
          mono && "font-mono",
        )}
      />
      {error && (
        <span
          id={errorId}
          role="alert"
          className="absolute top-full left-0 z-20 mt-1 flex w-max max-w-xs items-start gap-1 rounded-md border bg-popover px-2 py-1 text-2xs text-destructive shadow-md"
        >
          <CircleAlert className="mt-px h-3 w-3 shrink-0" aria-hidden />
          {error}
        </span>
      )}
    </span>
  );
}

/** Keep or remove the track; a dot marks a choice the user made. */
function KeepSwitch({
  track,
  proposal,
  onSwitch,
}: {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  onSwitch: () => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={proposal.keep}
      aria-label={`Keep track ${track.id}`}
      title={proposal.keep ? "Kept – click to remove" : "Removed – click to keep"}
      onClick={onSwitch}
      className={cn("inline-flex items-center gap-1.5 rounded-md px-1 py-0.5 hover:bg-accent", FOCUS)}
    >
      <span
        aria-hidden
        className={cn(
          "relative h-4 w-7 shrink-0 rounded-pill transition-colors",
          proposal.keep ? "bg-success" : "bg-muted-foreground/40",
        )}
      >
        <span
          className={cn(
            "absolute top-0.5 h-3 w-3 rounded-pill bg-background transition-all",
            proposal.keep ? "left-3.5" : "left-0.5",
          )}
        />
      </span>
      {proposal.keep ? "Keep" : "Remove"}
      {proposal.keepManual && <ManualDot />}
    </button>
  );
}

type FlagCellProps = {
  flag: TrackFlag;
  trackId: number;
  /** False for flags the kind of track cannot carry (e.g. Forced on audio). */
  applicable: boolean;
  /** A removed track can be changed too; its tooltip says what that does (D97). */
  kept: boolean;
  decision: Decision_Serialize;
  onSwitch: () => void;
};

/**
 * One flag of one track, a place in the row's flag grid: a checkbox (ticked = on), for Default a
 * round choice, since a player takes one default track per kind. A dot on its corner if the user
 * set the value (style guide "Flag-Spalten").
 */
function FlagCell({ flag, trackId, applicable, kept, decision, onSwitch }: FlagCellProps) {
  if (!applicable) {
    return (
      <span className="text-muted-foreground">
        <span aria-hidden>–</span>
        <span className="sr-only">{FLAGS[flag].title}: not applicable</span>
      </span>
    );
  }
  const { title } = FLAGS[flag];
  // On a removed track the backend gives the file's value or the user's (D97).
  const on = decision.value;
  const choice = flag === "default";
  return (
    <span className="flex items-center">
      {/* The dot "set by you" sits on the box's corner, as on the flag words, so the place stays narrow. */}
      <span className="relative inline-flex">
        <button
          type="button"
          // Default is chosen per kind but can also be cleared, so a pressed button, not a radio.
          {...(choice ? { "aria-pressed": on } : { role: "checkbox", "aria-checked": on })}
          aria-label={`${title}, track ${trackId}`}
          onClick={onSwitch}
          title={flagTitle(title, on, kept, decision)}
          className={cn(
            "inline-flex h-4 w-4 shrink-0 items-center justify-center border disabled:opacity-50",
            choice ? "rounded-full" : "rounded-sm",
            FOCUS,
            // Grey at a removed track: its flags say what the file has, nothing is written (D224).
            on && !choice && (kept ? "border-primary bg-primary text-primary-foreground" : "border-muted-foreground bg-muted-foreground text-background"),
            on && choice && (kept ? "border-primary" : "border-muted-foreground"),
            !on && "border-muted-foreground bg-background",
          )}
        >
          {on && !choice && <Check className="h-3 w-3" aria-hidden />}
          {on && choice && (
            <span className={cn("h-2 w-2 rounded-full", kept ? "bg-primary" : "bg-muted-foreground")} aria-hidden />
          )}
        </button>
        {decision.manual && (
          <>
            <span
              className="pointer-events-none absolute -top-1 -right-1 h-2 w-2 rounded-full border-2 border-card bg-primary"
              aria-hidden
            />
            <span className="sr-only"> (set by you)</span>
          </>
        )}
      </span>
    </span>
  );
}

/**
 * The tooltip of a flag. On a removed track it says what a click does (D97): the flag is kept
 * for when the track is kept, and Forced, SDH or Commentary may place it in a slot, so it may be
 * kept by the rules; nothing keeps it by force.
 */
export function flagTitle(title: string, on: boolean, kept: boolean, decision: Decision_Serialize): string {
  const value = `${title}: ${on ? "on" : "off"}`;
  if (kept) return `${value}${decision.reason ? ` – ${decision.reason}` : ""}`;
  // The backend gives a removed track's flags as the file has them or the user set them (D97).
  return `${value}${decision.manual ? ", set by you" : " in the file"}. The track is removed: switching on Default or Original keeps it; Forced, SDH and Commentary let the rules place it again.`;
}

/**
 * One flag as a word on a button (setting "Words", D42), as in the old app: tinted when on, the dot
 * "set by you" in its corner. Same meaning, title and keys as `FlagCell`.
 */
function FlagWord({ flag, trackId, kept, decision, onSwitch }: Omit<FlagCellProps, "applicable">) {
  const { title, word } = FLAGS[flag];
  const on = decision.value;
  const choice = flag === "default";
  return (
    <button
      type="button"
      {...(choice ? { "aria-pressed": on } : { role: "checkbox", "aria-checked": on })}
      aria-label={`${title}, track ${trackId}`}
      onClick={onSwitch}
      title={flagTitle(title, on, kept, decision)}
      className={cn(
        "relative inline-flex h-6 w-full items-center justify-center rounded-md border px-1 text-2xs font-medium transition-colors disabled:opacity-50",
        FOCUS,
        on
          ? kept
            ? "border-primary/45 bg-primary/10 text-primary hover:bg-primary/20"
            : "border-muted-foreground text-foreground hover:bg-accent"
          : "border-border text-muted-foreground hover:bg-accent hover:text-foreground",
      )}
    >
      {word}
      {decision.manual && (
        <>
          <span className="absolute -top-1 -right-1 h-2 w-2 rounded-full border-2 border-card bg-primary" aria-hidden />
          <span className="sr-only"> (set by you)</span>
        </>
      )}
    </button>
  );
}

/** Characters a long title keeps at its end ("…1080p, AC3 5.1"). */
const TITLE_TAIL = 14;

/**
 * A long title cut in the middle: its start shrinks with "…", its end stays readable. The whole
 * title is in the tooltip and is copied as one text.
 */
function MiddleTruncated({ text }: { text: string }) {
  const { head, tail } = splitForMiddleTruncation(text, TITLE_TAIL);
  return (
    <span className="flex min-w-0 select-text" title={text}>
      {head && <span className="min-w-0 truncate">{head}</span>}
      <span className="shrink-0 whitespace-pre">{tail}</span>
    </span>
  );
}

/** Style guide "changed value": a dot in the primary colour, named for screen readers. */
function ManualDot() {
  return (
    <>
      <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-primary" aria-hidden />
      <span className="sr-only"> (set by you)</span>
    </>
  );
}

/** Entries of a subtitle track: "~" marks an estimate from the index, "?" an unknown count. */
function CueCount({ track }: { track: Track_Serialize }) {
  if (track.cues === null) {
    return <span title="The number of entries could not be determined.">?</span>;
  }
  const count = track.cues.toLocaleString();
  return track.cuesEstimated ? (
    <span title="Estimated from the file's index">~{count}</span>
  ) : (
    <>{count}</>
  );
}

function LanguageBadge({ code }: { code: string | null }) {
  return (
    // 12 px, one step above the 11 px of the other marks: still lower than the row's 20 px line.
    <span className="inline-flex min-w-6 justify-center rounded-sm bg-muted px-1 font-mono text-xs font-semibold uppercase">
      {code ?? "und"}
    </span>
  );
}
