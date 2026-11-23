import { createContext, useContext, useId, useRef, useState, type KeyboardEvent } from "react";
import {
  AudioLines,
  Captions,
  Check,
  ChevronDown,
  ChevronRight,
  ChevronUp,
  CircleAlert,
  FilePlus,
  FileQuestion,
  Film,
  Info,
  Pencil,
  RotateCcw,
  TriangleAlert,
  X,
} from "lucide-react";
import type {
  Decision_Serialize,
  ExternalSource_Serialize,
  FlagStyle,
  MoveDirection,
  Proposal_Serialize,
  SubtitleKind,
  TrackChange_Deserialize,
  TrackKind,
  TrackProposal_Serialize,
  Track_Serialize,
} from "@/bindings";
import { Button } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { splitForMiddleTruncation } from "@/lib/folder-sidebar";
import { changesOf, keptPositions } from "@/lib/track-changes";
import { FLAG_KEYS, FLAGS, flagsFor, type FlagKey } from "@/lib/track-flags";
import { ROW_SHORTCUTS, rowAction, type RowAction } from "@/lib/track-keys";
import { cn } from "@/lib/utils";

// position, action, ID, type (with codec and cues below), language (with "was …"), title, channels,
// the flags (six letter columns, D39, or one column of words, D42; 1rem of room after them before
// the changes), changes against the file, why
const COLUMNS_LETTERS =
  "grid-cols-[3rem_6.5rem_2rem_9rem_8.75rem_minmax(14rem,1fr)_3rem_9.5rem_16rem_4rem]";
const COLUMNS_WORDS =
  "grid-cols-[3rem_6.5rem_2rem_9rem_8.75rem_minmax(14rem,1fr)_3rem_21rem_16rem_4rem]";
/** The gap between all columns of the head and the rows. */
const COLUMN_GAP = "gap-x-2";
/**
 * The table's least width: the columns, 9 gaps of 0.5rem and the 2rem padding. Fixed instead of
 * `min-w-max`, so the title column takes what is left and not the width of the longest title:
 * every file shows its columns in the same places (D39).
 */
const MIN_WIDTH_LETTERS = "min-w-[82.25rem]";
const MIN_WIDTH_WORDS = "min-w-[93.75rem]";

/**
 * The six flag boxes in one column with their own grid (8.5rem), so they sit 24 px apart instead of
 * a column each with the table's 12 px gap between (D39); the head uses the same grid.
 */
const FLAG_LETTER_COLUMNS = "grid-cols-[repeat(6,1rem)] gap-x-2 justify-items-center";

/** One place per flag word, sized to the word (Default, Forced, SDH, Comm., Original, Enabled). */
const FLAG_WORD_COLUMNS = "grid-cols-[3.25rem_3rem_2.5rem_3rem_3.5rem_3.5rem] gap-1";

/** How the flags show (setting, D42); read by the head, the rows and the legend. */
const FlagStyleContext = createContext<FlagStyle>("letters");

function useColumns(): string {
  return useContext(FlagStyleContext) === "words" ? COLUMNS_WORDS : COLUMNS_LETTERS;
}

const FOCUS = "outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50";

const KIND: Record<TrackKind, { label: string; icon: typeof Film; className: string }> = {
  video: { label: "Video", icon: Film, className: "text-category-video" },
  audio: { label: "Audio", icon: AudioLines, className: "text-category-audio" },
  subtitles: { label: "Subtitles", icon: Captions, className: "text-category-subtitle" },
  other: { label: "Other", icon: FileQuestion, className: "text-muted-foreground" },
};

const SUBTITLE_KIND: Record<SubtitleKind, string> = {
  forced: "Forced",
  full: "Full",
  sdh: "SDH",
  commentary: "Commentary",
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

/** Every line of "Why" for one track. */
export function reasons(proposal: TrackProposal_Serialize): string[] {
  const lines = [proposal.keepReason];
  if (proposal.subtitleKind && proposal.subtitleKindReason) {
    lines.push(`Kind ${SUBTITLE_KIND[proposal.subtitleKind]}: ${proposal.subtitleKindReason}`);
  }
  if (proposal.language.reason) lines.push(`Language: ${proposal.language.reason}`);
  if (proposal.name.reason) lines.push(`Name: ${proposal.name.reason}`);
  for (const key of FLAG_KEYS) {
    const decision: Decision_Serialize = proposal[key];
    if (decision.reason) lines.push(`${FLAGS[key].label} ${decision.value ? "on" : "off"}: ${decision.reason}`);
  }
  return lines;
}

/** One change of the user; resolves to an error message, or `null` when it was applied. */
type OnChange = (change: TrackChange_Deserialize) => Promise<string | null>;

type TrackTableProps = {
  fileName: string;
  tracks: Track_Serialize[];
  proposal: Proposal_Serialize;
  /** One change of the user to a track (D23). */
  onChange: (trackId: number, change: TrackChange_Deserialize) => Promise<string | null>;
  /** Drops the user's changes to a track, or to the whole file (`null`). */
  onRevert: (trackId: number | null) => void;
  /** Moves a kept track one place within its kind. */
  onMove: (trackId: number, direction: MoveDirection) => void;
  /** While the file waits for or is in a remux (Inventar 3.10): shown, but not usable. */
  locked?: boolean;
  /** The removed tracks start collapsed (setting, D32); a click on their group toggles them. */
  removedCollapsed?: boolean;
  /** The flags as letters in six columns or as words in one (setting, D42). */
  flagStyle?: FlagStyle;
  /** Takes an added subtitle file away (D34). */
  onRemoveExternal?: (trackId: number) => void;
};

type Field = "name" | "language";

/**
 * Tracks of one file as the remux writes them (D22, D23), all at a glance: kept tracks first in
 * the proposed order, then the removed ones; each row with its values, what changes against the
 * file ("Changes", "was …") and, on request, why. Rows as a grid with table roles (style guide 6).
 * One tab stop: the arrow keys move between rows, other keys act on the focused row (track-keys).
 */
export function TrackTable({
  fileName,
  tracks,
  proposal,
  onChange,
  onRevert,
  onMove,
  locked = false,
  removedCollapsed = false,
  flagStyle = "letters",
  onRemoveExternal,
}: TrackTableProps) {
  const [open, setOpen] = useState<ReadonlySet<number>>(new Set());
  const [active, setActive] = useState<number | null>(null);
  const [editing, setEditing] = useState<{ id: number; field: Field } | null>(null);
  // `null` follows the setting until the user toggles the group of this file.
  const [removedHidden, setRemovedHidden] = useState<boolean | null>(null);
  const hideRemoved = removedHidden ?? removedCollapsed;
  const removedGroupId = useId();
  const rows = useRef(new Map<number, HTMLDivElement>());
  const byId = new Map(tracks.map((track) => [track.id, track]));
  const positions = keptPositions(proposal);
  const kept = proposal.tracks.filter((p) => p.keep);
  const removed = proposal.tracks.filter((p) => !p.keep);
  // Collapsed rows are not shown, so the arrow keys skip them.
  const shown = [...kept, ...(hideRemoved ? [] : removed)].map((p) => p.id);
  const tabStop = active !== null && shown.includes(active) ? active : shown[0];

  function toggle(id: number) {
    setOpen((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  function focusRow(id: number | undefined) {
    if (id === undefined) return;
    setActive(id);
    rows.current.get(id)?.focus();
  }

  /** Where a kept track stands among the kept tracks of its kind, for the move buttons. */
  function movable(p: TrackProposal_Serialize): { up: boolean; down: boolean } {
    const kind = byId.get(p.id)?.kind;
    const ofKind = kept.filter((k) => byId.get(k.id)?.kind === kind).map((k) => k.id);
    const index = ofKind.indexOf(p.id);
    return { up: p.keep && index > 0, down: p.keep && index >= 0 && index < ofKind.length - 1 };
  }

  function act(p: TrackProposal_Serialize, action: RowAction) {
    const index = shown.indexOf(p.id);
    switch (action) {
      case "previous":
        return focusRow(shown[index - 1]);
      case "next":
        return focusRow(shown[index + 1]);
      case "first":
        return focusRow(shown[0]);
      case "last":
        return focusRow(shown[shown.length - 1]);
      case "toggleKeep":
        return void onChange(p.id, { flag: "keep", value: !p.keep });
      case "rename":
        return setEditing({ id: p.id, field: "name" });
      case "language":
        return setEditing({ id: p.id, field: "language" });
      case "moveUp":
        return movable(p).up ? onMove(p.id, "up") : undefined;
      case "moveDown":
        return movable(p).down ? onMove(p.id, "down") : undefined;
      case "toggleWhy":
        return toggle(p.id);
    }
  }

  const row = (p: TrackProposal_Serialize) => {
    const track = byId.get(p.id);
    if (!track) return null;
    const position = positions.get(p.id);
    const canMove = movable(p);
    return (
      <TrackRow
        key={p.id}
        rowRef={(element) => {
          if (element) rows.current.set(p.id, element);
          else rows.current.delete(p.id);
        }}
        tabStop={p.id === tabStop}
        track={track}
        proposal={p}
        position={position?.proposed ?? null}
        changes={changesOf(track, p, position)}
        expanded={open.has(p.id)}
        editing={editing?.id === p.id ? editing.field : null}
        canMoveUp={canMove.up}
        canMoveDown={canMove.down}
        onFocusRow={() => setActive(p.id)}
        onAction={(action) => act(p, action)}
        onEdit={(field, refocus) => {
          setEditing(field === null ? null : { id: p.id, field });
          if (field === null && refocus) rows.current.get(p.id)?.focus();
        }}
        onMove={(direction) => onMove(p.id, direction)}
        onToggle={() => toggle(p.id)}
        onChange={(change) => onChange(p.id, change)}
        onRevert={() => onRevert(p.id)}
        onRemoveExternal={onRemoveExternal && (() => onRemoveExternal(p.id))}
      />
    );
  };

  return (
    // `inert` takes the whole table out of focus and clicks while it is locked; the notice above
    // it says why (FileRemuxNotice).
    <FlagStyleContext.Provider value={flagStyle}>
    <div className={cn("flex min-w-fit flex-col", locked && "opacity-60")} inert={locked}>
      <ProposalSummary proposal={proposal} onRevertAll={() => onRevert(null)} />
      <div
        role="table"
        aria-label={`Tracks of ${fileName}`}
        className={flagStyle === "words" ? MIN_WIDTH_WORDS : MIN_WIDTH_LETTERS}
      >
        <TableHeader />
        {kept.map(row)}
        {removed.length > 0 && (
          <div role="row" className="border-b bg-muted/40 px-2 py-0.5">
            <span role="cell">
              <button
                type="button"
                aria-expanded={!hideRemoved}
                aria-controls={removedGroupId}
                onClick={() => setRemovedHidden(!hideRemoved)}
                className="flex items-center gap-1.5 rounded-md px-2 py-1 text-2xs font-semibold uppercase tracking-wider text-muted-foreground outline-hidden hover:bg-accent hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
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
        columns,
      )}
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
        title="Kind of track; below it the codec and, for subtitles, the number of entries (few entries usually mean forced subtitles)"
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
      <span role="columnheader">Ch.</span>
      {words ? (
        <span role="columnheader" title="Click a flag to switch it; Default is one per kind (audio, subtitles)">
          Flags
        </span>
      ) : (
        <span role="columnheader" className={cn("grid", FLAG_LETTER_COLUMNS)}>
          <span className="sr-only">Flags</span>
          {FLAG_KEYS.map((key) => (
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
      <span role="columnheader" title="What the remux writes differently from the file now">
        Changes
      </span>
      <span role="columnheader">
        <span className="sr-only">Reasons</span>
      </span>
    </div>
  );
}

/**
 * Which profile applies, warnings and the user's changes. The original language and where it
 * comes from stand in the row above (D40).
 */
function ProposalSummary({ proposal, onRevertAll }: { proposal: Proposal_Serialize; onRevertAll: () => void }) {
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
        <span className="tabular-nums text-muted-foreground">
          {proposal.editCount === 0
            ? "No changes by you"
            : `${proposal.editCount} ${proposal.editCount === 1 ? "change" : "changes"} by you`}
        </span>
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
            <span className="rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground">VI</span>
            Visual impaired (audio description)
          </span>
        </section>
        <section aria-label="Flags" className="flex flex-col gap-1.5">
          <h3 className="text-2xs font-semibold tracking-wider text-muted-foreground uppercase">Flags</h3>
          <dl className={cn("grid gap-x-2 gap-y-1", words ? "grid-cols-[4rem_1fr]" : "grid-cols-[2rem_1fr]")}>
            {FLAG_KEYS.map((key) => (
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
          <p className="text-muted-foreground">
            Keys on a row: ↑ ↓ row · Space keep / remove · F2 name · Ctrl+L language · Alt+↑ ↓ move · Enter why
          </p>
        </section>
      </PopoverContent>
    </Popover>
  );
}

type TrackRowProps = {
  rowRef: (element: HTMLDivElement | null) => void;
  /** The one row Tab reaches (the table is a single tab stop). */
  tabStop: boolean;
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  /** Position after the remux; `null` for a removed track. */
  position: number | null;
  /** What the remux writes differently from the file. */
  changes: string[];
  expanded: boolean;
  /** The field open for typing, if any. */
  editing: Field | null;
  canMoveUp: boolean;
  canMoveDown: boolean;
  onFocusRow: () => void;
  onAction: (action: RowAction) => void;
  /** Opens a field, or closes it (`null`); `refocus` puts the focus back on the row. */
  onEdit: (field: Field | null, refocus: boolean) => void;
  onMove: (direction: MoveDirection) => void;
  onToggle: () => void;
  onChange: OnChange;
  onRevert: () => void;
  /** Takes an added subtitle file away (D34); only for such tracks. */
  onRemoveExternal?: () => void;
};

function TrackRow({
  rowRef,
  tabStop,
  track,
  proposal,
  position,
  changes,
  expanded,
  editing,
  canMoveUp,
  canMoveDown,
  onFocusRow,
  onAction,
  onEdit,
  onMove,
  onToggle,
  onChange,
  onRevert,
  onRemoveExternal,
}: TrackRowProps) {
  const columns = useColumns();
  const words = useContext(FlagStyleContext) === "words";
  const kind = KIND[track.kind];
  const Icon = kind.icon;
  const reasonsId = `track-reasons-${track.id}`;
  // The row's controls are reached with Tab only in the active row, so Tab does not walk
  // through every control of every row (style guide "Tastatur in der Spurtabelle").
  const inner = tabStop ? 0 : -1;

  function keyDown(event: KeyboardEvent<HTMLDivElement>) {
    // Fields and buttons in the row keep their own keys.
    if (event.target !== event.currentTarget) return;
    const action = rowAction(event);
    if (action === null) return;
    event.preventDefault();
    onAction(action);
  }

  return (
    <>
      <div
        ref={rowRef}
        role="row"
        tabIndex={tabStop ? 0 : -1}
        aria-keyshortcuts={ROW_SHORTCUTS}
        onFocus={onFocusRow}
        onKeyDown={keyDown}
        className={cn(
          "group grid items-center border-b px-4 py-1.5 text-sm hover:bg-accent/50",
          COLUMN_GAP,
          "outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
          !proposal.keep && "opacity-70",
          columns,
        )}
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
          <KeepSwitch
            track={track}
            proposal={proposal}
            tabIndex={inner}
            onSwitch={() => void onChange({ flag: "keep", value: !proposal.keep })}
          />
        </span>
        <span role="cell" className="tabular-nums text-muted-foreground">
          {track.id}
        </span>
        <span role="cell" className="flex min-w-0 flex-col">
          <span className="flex items-center gap-1.5">
            <Icon className={cn("h-4 w-4 shrink-0", kind.className)} aria-hidden />
            {kind.label}
          </span>
          {/* Codec and, for subtitles, the cues under the kind instead of columns of their own. */}
          <span
            className="truncate text-2xs text-muted-foreground"
            title={proposal.codec === track.codec ? track.codec : `${proposal.codec} (${track.codec} in the file)`}
          >
            {proposal.codec}
            {track.kind === "subtitles" && (
              <>
                {" · "}
                <CueCount track={track} /> {track.cues === 1 ? "cue" : "cues"}
              </>
            )}
          </span>
          {track.external && (
            <ExternalMark source={track.external} tabIndex={inner} onRemove={onRemoveExternal} />
          )}
        </span>
        <span role="cell" className="min-w-0">
          <LanguageCell
            track={track}
            proposal={proposal}
            editing={editing === "language"}
            tabIndex={inner}
            onEdit={(open, refocus) => onEdit(open ? "language" : null, refocus)}
            onChange={onChange}
          />
        </span>
        <span role="cell" className="min-w-0">
          <NameCell
            track={track}
            proposal={proposal}
            editing={editing === "name"}
            tabIndex={inner}
            onEdit={(open, refocus) => onEdit(open ? "name" : null, refocus)}
            onChange={onChange}
          />
        </span>
        <span
          role="cell"
          className="truncate tabular-nums text-muted-foreground"
          title={track.channels == null ? undefined : `${track.channels} channels`}
        >
          {proposal.channels ?? "–"}
        </span>
        {words ? (
          // One fixed place per flag, the same in every row, so a word always sits in the same place.
          <span role="cell" className={cn("grid", FLAG_WORD_COLUMNS)}>
            {FLAG_KEYS.map((key) =>
              flagsFor(track.kind).includes(key) ? (
                <FlagWord
                  key={key}
                  flag={key}
                  trackId={track.id}
                  kept={proposal.keep}
                  inFile={track.flags[key]}
                  decision={proposal[key]}
                  tabIndex={inner}
                  onSwitch={() => void onChange({ flag: key, value: !proposal[key].value })}
                />
              ) : (
                <span key={key} aria-hidden />
              ),
            )}
          </span>
        ) : (
          <span role="cell" className={cn("grid items-center", FLAG_LETTER_COLUMNS)}>
            {FLAG_KEYS.map((key) => (
              <FlagCell
                key={key}
                flag={key}
                trackId={track.id}
                applicable={flagsFor(track.kind).includes(key)}
                kept={proposal.keep}
                inFile={track.flags[key]}
                decision={proposal[key]}
                tabIndex={inner}
                onSwitch={() => void onChange({ flag: key, value: !proposal[key].value })}
              />
            ))}
          </span>
        )}
        <span
          role="cell"
          className="truncate text-xs text-muted-foreground"
          title={changes.length > 0 ? changes.join("\n") : undefined}
        >
          {changes.join(" · ")}
        </span>
        <span role="cell">
          <Button
            size="sm"
            variant="ghost"
            className="h-6 px-2 text-xs"
            tabIndex={inner}
            aria-expanded={expanded}
            aria-controls={reasonsId}
            aria-label={`Why: reasons for track ${track.id}`}
            onClick={onToggle}
          >
            Why
          </Button>
        </span>
      </div>
      {expanded && (
        <div role="row" id={reasonsId} className="flex items-start gap-6 border-b bg-muted/40 px-4 py-2 text-xs">
          <ul role="cell" className="flex flex-1 list-disc flex-col gap-0.5 pl-5 select-text">
            {reasons(proposal).map((reason) => (
              <li key={reason}>{reason}</li>
            ))}
          </ul>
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
 * Marks a track from an added subtitle file (D34): its file name, "file not found" when Muxo's
 * copy is gone (the remux is refused then), and a button to take it away.
 */
function ExternalMark({
  source,
  tabIndex,
  onRemove,
}: {
  source: ExternalSource_Serialize;
  tabIndex: number;
  onRemove?: () => void;
}) {
  return (
    <span className="flex min-w-0 items-center gap-1 text-2xs text-muted-foreground">
      {source.missing ? (
        <span className="flex min-w-0 items-center gap-1 text-warning" title={source.fileName}>
          <TriangleAlert className="h-3 w-3 shrink-0" aria-hidden />
          <span className="truncate">file not found</span>
        </span>
      ) : (
        <span className="flex min-w-0 items-center gap-1" title={`Added from ${source.fileName}`}>
          <FilePlus className="h-3 w-3 shrink-0" aria-hidden />
          <span className="truncate">{source.fileName}</span>
        </span>
      )}
      {onRemove && (
        <Button
          size="icon"
          variant="ghost"
          className="size-5 shrink-0"
          tabIndex={tabIndex}
          aria-label={`Remove the added subtitle ${source.fileName}`}
          title="Remove this added subtitle (the file on disk stays)"
          onClick={onRemove}
        >
          <X className="size-3" aria-hidden />
        </Button>
      )}
    </span>
  );
}

/** One of the two small arrows that move a kept track within its kind (Alt+↑ / Alt+↓). */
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
      tabIndex={-1}
      disabled={disabled}
      onClick={() => onMove(direction)}
      aria-label={`Move track ${trackId} ${direction}`}
      title={direction === "up" ? "Move up (Alt+↑)" : "Move down (Alt+↓)"}
      className="flex h-3 w-4 items-center justify-center rounded-sm text-muted-foreground hover:bg-accent hover:text-foreground disabled:opacity-30"
    >
      <Arrow className="h-3 w-3" aria-hidden />
    </button>
  );
}

type CellEditProps = {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  /** The field is open (by a click, F2 or Ctrl+L). */
  editing: boolean;
  /** 0 in the active row, else -1 (see `TrackRow`). */
  tabIndex: number;
  /** Opens or closes the field; `refocus` puts the focus back on the row. */
  onEdit: (open: boolean, refocus: boolean) => void;
  onChange: OnChange;
};

/** The track's language: click (or Ctrl+L) to type another code (Enter saves, Esc cancels, empty: the file's). */
function LanguageCell({ track, proposal, editing, tabIndex, onEdit, onChange }: CellEditProps) {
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
        tabIndex={tabIndex}
        onClick={() => onEdit(true, false)}
        aria-label={`Language of track ${track.id}: ${language.value ?? "und"}. Change`}
        title="Click or Ctrl+L to change the language"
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
 * The track's name: the pencil (or F2) opens a field (Enter saves, Esc cancels, empty: no title).
 * A name that differs from the file shows the file's below it, as in the old app (D42); a click
 * on it takes it, as if typed by hand.
 */
function NameCell({ track, proposal, editing, tabIndex, onEdit, onChange }: CellEditProps) {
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
        {proposal.subtitleKind && (
          <span className="shrink-0 rounded-pill bg-muted px-1.5 text-2xs font-medium text-muted-foreground">
            {SUBTITLE_KIND[proposal.subtitleKind]}
          </span>
        )}
        {track.flags.visualImpaired && (
          <span
            title="Visual impaired (audio description)"
            className="shrink-0 rounded-pill border px-1.5 text-2xs font-medium text-muted-foreground"
          >
            VI
          </span>
        )}
        {/* Small and only in the active row, under the mouse or with focus (D39); it keeps its place
            while hidden, so nothing moves. F2 opens the field as well. */}
        <Button
          size="sm"
          variant="ghost"
          tabIndex={tabIndex}
          className={cn(
            "h-5 w-5 shrink-0 p-0 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100",
            tabIndex === 0 && "opacity-100",
          )}
          aria-label={`Rename track ${track.id}`}
          title="Rename (F2)"
          onClick={() => onEdit(true, false)}
        >
          <Pencil className="size-3" aria-hidden />
        </Button>
      </span>
      {changed &&
        (fileName ? (
          <button
            type="button"
            tabIndex={tabIndex}
            title="Click to use the title from the file"
            onClick={() => onChange({ flag: "name", value: fileName })}
            className={cn("self-start truncate rounded-sm text-2xs text-warning underline-offset-2 hover:underline", FOCUS)}
          >
            was “{fileName}”
          </button>
        ) : (
          <span className="truncate text-2xs text-warning">no title in the file</span>
        ))}
    </span>
  );
}

/**
 * A field typed in a table cell: Enter saves (the backend checks the value and answers with a
 * message shown below), Esc or leaving the field cancels. After Enter or Esc the focus goes back
 * to the row (`onDone(true)`); leaving the field leaves it where the user put it.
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
        // Opened on purpose (click, F2, Ctrl+L); the field is what the user works on now.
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
  tabIndex,
  onSwitch,
}: {
  track: Track_Serialize;
  proposal: TrackProposal_Serialize;
  tabIndex: number;
  onSwitch: () => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      tabIndex={tabIndex}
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
  flag: FlagKey;
  trackId: number;
  /** False for flags the kind of track cannot carry (e.g. Forced on audio). */
  applicable: boolean;
  /** A removed track shows its flags as they are in the file, not to be changed. */
  kept: boolean;
  inFile: boolean;
  decision: Decision_Serialize;
  /** 0 in the active row, else -1 (see `TrackRow`). */
  tabIndex: number;
  onSwitch: () => void;
};

/**
 * One flag of one track, a place in the row's flag grid: a checkbox (ticked = on), for Default a
 * round choice, since a player takes one default track per kind. A dot on its corner if the user
 * set the value (style guide "Flag-Spalten").
 */
function FlagCell({ flag, trackId, applicable, kept, inFile, decision, tabIndex, onSwitch }: FlagCellProps) {
  if (!applicable) {
    return (
      <span className="text-muted-foreground">
        <span aria-hidden>–</span>
        <span className="sr-only">{FLAGS[flag].title}: not applicable</span>
      </span>
    );
  }
  const { title } = FLAGS[flag];
  const on = kept ? decision.value : inFile;
  const choice = flag === "default";
  return (
    <span className="flex items-center">
      {/* The dot "set by you" sits on the box's corner, as on the flag words, so the place stays narrow. */}
      <span className="relative inline-flex">
        <button
          type="button"
          // Default is chosen per kind but can also be cleared, so a pressed button, not a radio.
          tabIndex={tabIndex}
          {...(choice ? { "aria-pressed": on } : { role: "checkbox", "aria-checked": on })}
          aria-label={`${title}, track ${trackId}`}
          disabled={!kept}
          onClick={onSwitch}
          title={
            kept
              ? `${title}: ${on ? "on" : "off"}${decision.reason ? ` – ${decision.reason}` : ""}`
              : `${title} in the file. Keep the track to change its flags.`
          }
          className={cn(
            "inline-flex h-4 w-4 shrink-0 items-center justify-center border disabled:opacity-50",
            choice ? "rounded-full" : "rounded-sm",
            FOCUS,
            on && !choice && "border-primary bg-primary text-primary-foreground",
            on && choice && "border-primary",
            !on && "border-input bg-background",
          )}
        >
          {on && !choice && <Check className="h-3 w-3" aria-hidden />}
          {on && choice && <span className="h-2 w-2 rounded-full bg-primary" aria-hidden />}
        </button>
        {kept && decision.manual && (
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
 * One flag as a word on a button (setting "Words", D42), as in the old app: tinted when on, the dot
 * "set by you" in its corner. Same meaning, title and keys as `FlagCell`.
 */
function FlagWord({ flag, trackId, kept, inFile, decision, tabIndex, onSwitch }: Omit<FlagCellProps, "applicable">) {
  const { title, word } = FLAGS[flag];
  const on = kept ? decision.value : inFile;
  const choice = flag === "default";
  return (
    <button
      type="button"
      tabIndex={tabIndex}
      {...(choice ? { "aria-pressed": on } : { role: "checkbox", "aria-checked": on })}
      aria-label={`${title}, track ${trackId}`}
      disabled={!kept}
      onClick={onSwitch}
      title={
        kept
          ? `${title}: ${on ? "on" : "off"}${decision.reason ? ` – ${decision.reason}` : ""}`
          : `${title} in the file. Keep the track to change its flags.`
      }
      className={cn(
        "relative inline-flex h-6 w-full items-center justify-center rounded-md border px-1 text-2xs font-medium transition-colors disabled:opacity-50",
        FOCUS,
        on
          ? "border-primary/45 bg-primary/10 text-primary hover:bg-primary/20"
          : "border-border text-muted-foreground hover:bg-accent hover:text-foreground",
      )}
    >
      {word}
      {kept && decision.manual && (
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
