import { Fragment, type FocusEvent, type KeyboardEvent, useId, useRef, useState } from "react";
import { Captions, Check, ChevronDown, ChevronRight, Ellipsis, FilePlus2, Minus, Settings2, X } from "lucide-react";
import type { TrackEdit_Deserialize } from "@/bindings";
import { RowMotion } from "@/components/row-motion";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { ContextMenuArea, DropdownMenuEntries, type MenuEntry } from "@/components/ui/menu-entries";
import { addedKeys } from "@/lib/subtitle-batch";

/** The rows of the Subtitles tab by key, and opening some of them there, ticked (UI audit P8). */
export type AddedSubtitles = { keys: ReadonlySet<string>; open: (keys: string[]) => void };
import {
  BULK_FLAG_TITLES,
  type BulkCell,
  type BulkColumn,
  type BulkFlag,
  type BulkFlagCell,
  type BulkFlagRow,
  type BulkHold,
  type BulkLayout,
  type BulkRow,
  bulkColumns,
  bulkSections,
  bulkView,
  holdOf,
  cacheBulkLayout,
  cachedBulkLayout,
  flagEdits,
  flagEditsText,
  keepEdits,
  keepEditsText,
  languageEdits,
  languageEditsText,
  type NoHiPlan,
  noHiBlocked,
  noHiLabel,
  noHiNote,
  noHiPlan,
  rowTitle,
} from "@/lib/bulk-tracks";
import type { ShownGroup } from "@/lib/group-view";
import { cn } from "@/lib/utils";

/**
 * The bulk editor of a season or series (D128): every track its episodes share as a row, where
 * it is as a cell per episode (a season per cell for a series), or as a count. A click keeps or
 * removes the row's tracks in every episode or in one cell; each click is one step of the history.
 * An opened row shows its language and the flags Default and Original below it (Enabled left, D206), set the
 * same way (D128 addendum, D157); a video row only its language.
 *
 * Rows removed in every episode stand below the others under "Removed N", which opens and closes
 * like the group in the track table (D136). While the pointer or the keyboard focus is in the
 * table the order holds, so a click never moves another row under the pointer; leaving it lets
 * the rows glide to their places.
 *
 * A subtitle row has a menu, by a right-click or its "⋯" (D94, D164): "Add as track without HI"
 * for every episode that has the track, as at a single track (D66).
 */
export function BulkEditor({
  group,
  onEdit,
  onOpenGroup,
  onAddWithoutHi,
  onHiRules,
  added,
  removedCollapsed = false,
  animate = false,
}: {
  group: ShownGroup;
  /** Sends the changes; `text` says what they do, for a warning about left-out files. */
  onEdit: (edits: TrackEdit_Deserialize[], text: string) => void;
  /** Shows one season of a series, episode by episode. */
  onOpenGroup: (id: string) => void;
  /** Adds the subtitle tracks of a row without HI as tracks (D164); without it, no row menu. */
  onAddWithoutHi?: (plan: NoHiPlan) => void;
  /** Opens the rules of "without HI" in the settings (D80). */
  onHiRules?: () => void;
  /** The rows of the Subtitles tab (`keys`) and opening some of them there, ticked (UI audit P8). */
  added?: AddedSubtitles;
  /** The removed rows start collapsed (setting "Removed tracks", D32). */
  removedCollapsed?: boolean;
  /** The setting "Animate changes" (D99). */
  animate?: boolean;
}) {
  const [layout, setLayout] = useState<BulkLayout>(() => cachedBulkLayout());
  // Rows opened to their flags, by key; not kept across a restart.
  const [open, setOpen] = useState<ReadonlySet<string>>(() => new Set());
  // `null` follows the setting until the user toggles the group; not kept across a restart.
  const [removedHidden, setRemovedHidden] = useState<boolean | null>(null);
  const hideRemoved = removedHidden ?? removedCollapsed;
  const removedGroupId = useId();
  // The order shown while the pointer or the keyboard focus is in the table.
  const [hold, setHold] = useState<BulkHold | null>(null);
  const pointerInside = useRef(false);
  const focusInside = useRef(false);
  const view = bulkView(bulkColumns(group));
  const sections = bulkSections(view.rows, hold);
  const season = group.kind === "season";
  const holdOrder = () => setHold((now) => now ?? holdOf(sections));
  const releaseOrder = () => {
    if (!pointerInside.current && !focusInside.current) setHold(null);
  };
  const enterPointer = () => {
    pointerInside.current = true;
    holdOrder();
  };
  const leavePointer = () => {
    pointerInside.current = false;
    releaseOrder();
  };
  // Only focus from the keyboard holds the order: a click leaves the focus on the button it hit,
  // which held the order until something else was clicked (D136 addendum).
  const enterFocus = (event: FocusEvent<HTMLElement>) => {
    if (!event.target.matches(":focus-visible")) return;
    focusInside.current = true;
    holdOrder();
  };
  const leaveFocus = (event: FocusEvent<HTMLElement>) => {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    focusInside.current = false;
    releaseOrder();
  };
  const choose = (next: BulkLayout) => {
    setLayout(next);
    cacheBulkLayout(next);
  };
  const send = (row: BulkRow, column: BulkColumn | null) => {
    const edits = keepEdits(row, column);
    if (edits.length === 0) return;
    onEdit(
      edits.map((e) => ({ path: e.path, trackId: e.trackId, change: { flag: "keep", value: e.keep } })),
      keepEditsText(row, edits),
    );
  };
  const sendFlag = (row: BulkRow, flag: BulkFlag, column: BulkColumn | null) => {
    const edits = flagEdits(row, flag, column);
    if (edits.length === 0) return;
    onEdit(
      edits.map((e) => ({ path: e.path, trackId: e.trackId, change: { flag: e.flag, value: e.value } })),
      flagEditsText(row, edits),
    );
  };
  const sendLanguage = (row: BulkRow, typed: string) => {
    const edits = languageEdits(row, typed);
    if (edits.length === 0) return;
    onEdit(
      edits.map((e) => ({ path: e.path, trackId: e.trackId, change: { flag: "language", value: e.language } })),
      languageEditsText(row, edits),
    );
  };
  const toggle = (key: string) =>
    setOpen((now) => {
      const next = new Set(now);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  const renderRow = (row: BulkRow) => (
    <Fragment key={row.key}>
      <BulkRowView
        row={row}
        columns={view.columns}
        episodes={view.episodes}
        layout={layout}
        season={season}
        open={open.has(row.key)}
        menu={rowMenu(row, view.columns, onAddWithoutHi, onHiRules, added)}
        onToggle={() => toggle(row.key)}
        onClick={send}
      />
      {open.has(row.key) && row.opens && (
        <BulkLanguageRowView
          row={row}
          columns={view.columns}
          layout={layout}
          onSet={(typed) => sendLanguage(row, typed)}
        />
      )}
      {open.has(row.key) &&
        row.flags.map((flagRow) => (
          <BulkFlagRowView
            key={flagRow.flag}
            row={row}
            flagRow={flagRow}
            columns={view.columns}
            layout={layout}
            season={season}
            onClick={(column) => sendFlag(row, flagRow.flag, column)}
          />
        ))}
    </Fragment>
  );

  return (
    <div className="flex flex-col gap-2.5 p-3">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-muted-foreground">
        <div role="group" aria-label="Layout" className="flex overflow-hidden rounded-md border">
          {(["matrix", "compact"] as const).map((value) => (
            <button
              key={value}
              type="button"
              aria-pressed={layout === value}
              onClick={() => choose(value)}
              className={cn(
                "h-7 px-2.5 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                value === "compact" && "border-l",
                layout === value ? "bg-accent font-semibold text-foreground" : "hover:bg-accent/60",
              )}
            >
              {value === "matrix" ? "Matrix" : "Compact"}
            </button>
          ))}
        </div>
        {layout === "matrix" && (
          <span className="flex flex-wrap items-center gap-3">
            <LegendSwatch className={STATE_CLASS.kept} label="kept" />
            <LegendSwatch className={STATE_CLASS.removed} mark={REMOVED_MARK} label="removed" />
            <LegendSwatch className={STATE_CLASS.partly} mark={season ? "1/2" : PARTLY_MARK} label="partly" />
            <LegendSwatch className="border-dashed" label={season ? "not in this episode" : "in no episode"} />
            {open.size > 0 && <LegendSwatch className={FLAG_STATE_CLASS.on} mark={season ? ON_MARK : undefined} label="flag on" />}
            <span className="flex items-center gap-1.5">
              <span className="h-1.5 w-1.5 rounded-full bg-primary" aria-hidden />
              set by you
            </span>
          </span>
        )}
        <span className="min-w-0 flex-1 text-right">Each click is one step you can undo.</span>
      </div>
      {view.unknown > 0 && (
        <p className="text-xs text-warning">
          {view.unknown} {view.unknown === 1 ? "episode is" : "episodes are"} not analysed yet; their tracks are not
          counted here.
        </p>
      )}
      {view.rows.length === 0 ? (
        <p className="py-6 text-center text-sm text-muted-foreground">No episode is analysed yet.</p>
      ) : (
        // The matrix keeps its natural width: stretched, the leftover width spread over a few
        // narrow columns and pushed them far apart and far right.
        <RowMotion animate={animate}>
        <div
          className={cn("overflow-x-auto rounded-md border", layout === "matrix" && "w-fit max-w-full")}
          onPointerEnter={enterPointer}
          onPointerDown={enterPointer}
          onPointerLeave={leavePointer}
          onFocus={enterFocus}
          onBlur={leaveFocus}
        >
          {/* Separate borders on the cells, not the rows: with collapsed borders the table paints
              them itself and they stay put while a row glides (D157). */}
          <table className={cn("border-separate border-spacing-0 text-sm", layout !== "matrix" && "w-full")}>
            <thead>
              <tr className="bg-muted/40 *:border-b text-left text-xs font-semibold text-muted-foreground">
                <th scope="col" className="w-12 px-2 py-1.5 font-semibold">
                  Keep
                </th>
                {/* Fixed in the matrix, so its columns start at the same place in every series. */}
                <th scope="col" className={cn("px-2 py-1.5 font-semibold", layout === "matrix" && "w-80")}>
                  Track
                </th>
                {layout === "matrix" ? (
                  view.columns.map((column) => (
                    <th key={column.id} scope="col" className="px-0.5 py-1.5 text-center font-semibold">
                      {season ? (
                        <span title={column.title} className="text-2xs tabular-nums">
                          {column.label.replace(/^E/, "")}
                        </span>
                      ) : (
                        <button
                          type="button"
                          title={`Show ${column.title} episode by episode`}
                          onClick={() => onOpenGroup(column.id)}
                          className="inline-flex h-6 items-center rounded-md border px-1.5 text-2xs text-foreground hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                        >
                          {column.label}
                          <ChevronRight className="h-3 w-3" aria-hidden />
                        </button>
                      )}
                    </th>
                  ))
                ) : (
                  <th scope="col" className="px-2 py-1.5 font-semibold">
                    In
                  </th>
                )}
              </tr>
            </thead>
            <tbody>
              {sections.kept.map(renderRow)}
              {sections.removed.length > 0 && (
                <tr data-motion="removed-group" className={cn("bg-muted/40", !hideRemoved && "*:border-b")}>
                  <td colSpan={layout === "matrix" ? 2 + view.columns.length : 3} className="px-2 py-0.5">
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
                      Removed <span className="tabular-nums opacity-70">{sections.removed.length}</span>
                      {hideRemoved && <span className="normal-case tracking-normal font-normal">· hidden</span>}
                    </button>
                  </td>
                </tr>
              )}
            </tbody>
            <tbody id={removedGroupId}>{!hideRemoved && sections.removed.map(renderRow)}</tbody>
          </table>
        </div>
        </RowMotion>
      )}
      <p className="text-xs text-muted-foreground">
        Keep changes a track in every episode that has it; a cell changes it in one{" "}
        {season ? "episode" : "season"} only. Changes become each episode&apos;s own, as in its track table, and
        are written with the next remux. Open a row to set the language of its tracks, or Default, Original or Enabled
        the same way; Default on one track clears it on the other tracks of its kind in that episode.
      </p>
    </div>
  );
}

// What a cell shows besides its colour, so the state never hangs on the colour alone (style guide 1, D224).
const REMOVED_MARK = "×";
const PARTLY_MARK = "−";
const ON_MARK = "✓";

/** `mark`: what the cells of this state show, too. */
function LegendSwatch({ className, label, mark }: { className: string; label: string; mark?: string }) {
  return (
    <span className="flex items-center gap-1.5">
      <span
        className={cn("inline-flex h-3.5 min-w-3.5 items-center justify-center rounded-sm border px-px text-2xs leading-none", className)}
        aria-hidden
      >
        {mark}
      </span>
      {label}
    </span>
  );
}

/** Kept everywhere, nowhere, or in some of its places. */
type KeepState = "kept" | "removed" | "partly";

function keepState(kept: number, tracks: number): KeepState {
  if (kept === tracks) return "kept";
  return kept === 0 ? "removed" : "partly";
}

// Coloured text on its 15 % tint with a full border: the pair the contrast test holds to 4.5:1 in
// every scheme. A /20 tint fell below it (audit 2026-12-11 ta05 D7, G24), and `foreground` on a
// stronger tint did too in the dark Solarized and Everforest. Hover marks the border, the same in
// every scheme (not `brightness`).
const STATE_CLASS: Record<KeepState, string> = {
  kept: "border-success bg-success/15 text-success",
  removed: "border-destructive bg-destructive/15 text-destructive",
  partly: "border-warning bg-warning/15 text-warning",
};
const HOVER = "hover:border-foreground";

/** A flag on everywhere, nowhere, or in some places. */
type FlagState = "on" | "off" | "partly";

function flagState(on: number, places: number): FlagState {
  if (places > 0 && on === places) return "on";
  return on === 0 ? "off" : "partly";
}

// Filled in the accent colour, so it does not read as kept or removed; the mark or count in the
// cell says the same without the colour (D224).
const FLAG_STATE_CLASS: Record<FlagState, string> = {
  on: `border-primary bg-primary/15 text-primary ${HOVER}`,
  off: `border-border text-muted-foreground ${HOVER}`,
  partly: `border-warning bg-warning/15 text-warning ${HOVER}`,
};

function BulkRowView({
  row,
  columns,
  episodes,
  layout,
  season,
  open,
  menu,
  onToggle,
  onClick,
}: {
  row: BulkRow;
  columns: BulkColumn[];
  episodes: number;
  layout: BulkLayout;
  season: boolean;
  open: boolean;
  /** Its menu by a right-click and "⋯" (D164); `null` for none. */
  menu: readonly MenuEntry[] | null;
  onToggle: () => void;
  onClick: (row: BulkRow, column: BulkColumn | null) => void;
}) {
  const title = rowTitle(row);
  const state = keepState(row.kept, row.tracks);
  const Icon = state === "kept" ? Check : state === "removed" ? X : Minus;
  const action = state === "removed" ? "Keep" : "Remove";
  const keepLabel = row.fixed ? `${title} is not changed here` : `${action} ${title} in every episode that has it`;
  const detail = [
    row.codecs.join(", "),
    row.frameRates.join(", "),
    row.names.slice(0, 2).map((n) => `“${n}”`).join(", "),
  ]
    .filter((part) => part !== "")
    .join(" · ");
  const removed = row.tracks - row.kept;
  return (
    <ContextMenuArea entries={menu}>
      <tr data-motion={`row:${row.key}`} className="*:border-b last:*:border-b-0">
        <td className="px-2 py-1.5 align-middle">
          <button
            type="button"
            aria-label={keepLabel}
            title={keepLabel}
            disabled={row.fixed}
            onClick={() => onClick(row, null)}
            className={cn(
              "flex h-6 w-8 items-center justify-center rounded-md border focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
              STATE_CLASS[state],
              row.fixed ? "cursor-default opacity-50" : HOVER,
            )}
          >
            <Icon className="h-3.5 w-3.5" aria-hidden />
          </button>
        </td>
        <td className="max-w-80 px-2 py-1.5 align-middle">
          <div className="flex items-center gap-1">
            {row.opens ? (
              <button
                type="button"
                aria-expanded={open}
                aria-label={row.fixed ? `Language of ${title}` : `Language and flags of ${title}`}
                title={`${open ? "Hide" : "Show"} the language${row.fixed ? "" : " and the flags"}`}
                onClick={onToggle}
                className="flex h-5 w-5 shrink-0 items-center justify-center rounded-sm text-muted-foreground hover:bg-accent hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
              >
                <ChevronRight className={cn("h-3.5 w-3.5 transition-transform", open && "rotate-90")} aria-hidden />
              </button>
            ) : (
              <span className="w-5 shrink-0" aria-hidden />
            )}
            <div className="min-w-0">
              <div className={cn("truncate font-semibold", state === "removed" && "text-muted-foreground line-through")}>
                {title}
              </div>
              {detail !== "" && (
                <div className="truncate text-xs text-muted-foreground" title={detail}>
                  {detail}
                </div>
              )}
            </div>
            {menu !== null && <RowMenuButton title={title} entries={menu} />}
          </div>
        </td>
        {layout === "matrix" ? (
          columns.map((column, i) => (
            <td key={column.id} className="px-0.5 py-1.5 text-center align-middle">
              <MatrixCell
                row={row}
                title={title}
                column={column}
                cell={row.cells[i]}
                season={season}
                onClick={() => onClick(row, column)}
              />
            </td>
          ))
        ) : (
          <td className="px-2 py-1.5 align-middle text-xs whitespace-nowrap tabular-nums">
            <span className={row.episodes < episodes ? "font-semibold text-warning" : "text-muted-foreground"}>
              {row.episodes} of {episodes} {episodes === 1 ? "episode" : "episodes"}
            </span>
            {removed > 0 && <span className="text-destructive"> · {removed} removed</span>}
          </td>
        )}
      </tr>
    </ContextMenuArea>
  );
}

/**
 * The menu of a subtitle row (D164): "Add as track without HI" for the episodes that have the
 * track, with what it leaves out and why below it, and the rules of "without HI" (D80). `null`
 * for other rows, and without `onAddWithoutHi`.
 */
function rowMenu(
  row: BulkRow,
  columns: readonly BulkColumn[],
  onAddWithoutHi?: (plan: NoHiPlan) => void,
  onHiRules?: () => void,
  added?: AddedSubtitles,
): MenuEntry[] | null {
  if (row.kind !== "subtitles" || !onAddWithoutHi) return null;
  const plan = noHiPlan(row, columns);
  const blocked = noHiBlocked(plan);
  const note = blocked ?? noHiNote(plan);
  // Its added subtitles are rows of the Subtitles tab: Remove HI, sync and timing are there.
  const keys = added ? addedKeys(row.members, added.keys) : [];
  return [
    ...(added && keys.length > 0
      ? [
          {
            kind: "item" as const,
            key: "open-added",
            label: `Open ${keys.length} added subtitle${keys.length === 1 ? "" : "s"} in Subtitles tab`,
            icon: Captions,
            onSelect: () => added.open(keys),
          },
          { kind: "separator" as const, key: "open-added-line" },
        ]
      : []),
    {
      kind: "item",
      key: "add-no-hi",
      label: noHiLabel(plan),
      icon: FilePlus2,
      blocked,
      onSelect: () => onAddWithoutHi(plan),
    },
    ...(note !== null ? [{ kind: "note" as const, key: "left-out", text: note }] : []),
    ...(onHiRules
      ? [
          { kind: "separator" as const, key: "rules-line" },
          { kind: "item" as const, key: "rules", label: "Rules for “without HI”…", icon: Settings2, onSelect: onHiRules },
        ]
      : []),
  ];
}

/** "⋯" at a row: the same entries as a right-click on it (D94), reachable by the keyboard. */
function RowMenuButton({ title, entries }: { title: string; entries: readonly MenuEntry[] }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          className="h-6 w-6 shrink-0 text-muted-foreground hover:text-foreground"
          aria-label={`More for ${title}`}
          title="More for this row"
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

function MatrixCell({
  row,
  title,
  column,
  cell,
  season,
  onClick,
}: {
  row: BulkRow;
  title: string;
  column: BulkColumn;
  cell: BulkCell;
  season: boolean;
  onClick: () => void;
}) {
  const width = cellWidth(season);
  if (cell.tracks === 0) {
    const unknown = cell.unknown > 0 && cell.unknown === cell.size;
    return <EmptyCell title={title} column={column} unknown={unknown} season={season} />;
  }
  const state = keepState(cell.kept, cell.tracks);
  const where = season ? column.title : `${column.title} (${cell.episodes} of ${cell.size} episodes)`;
  const kept = state === "kept" ? "kept" : state === "removed" ? "removed" : `${cell.kept} of ${cell.tracks} kept`;
  const now = cell.manual ? `${kept} (set by you)` : kept;
  const label = row.fixed
    ? `${title} in ${where}: ${now}`
    : `${title} in ${where}: ${now}. Click to ${state === "removed" ? "keep" : "remove"} it there`;
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      disabled={row.fixed}
      onClick={onClick}
      className={cn(
        "relative inline-flex h-6 items-center align-middle justify-center rounded-sm border text-2xs tabular-nums focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
        width,
        STATE_CLASS[state],
        row.fixed ? "cursor-default opacity-50" : HOVER,
      )}
    >
      {matrixCellText(cell, season)}
      {cell.manual && (
        <span className="absolute top-0.5 right-0.5 h-1.5 w-1.5 rounded-full bg-primary" aria-hidden />
      )}
    </button>
  );
}

/**
 * What a cell shows (D224): in a season the number of tracks if there are several, in a series how
 * many episodes have the track; with "×" when removed. A mark tells a partly kept one, in a season
 * "1/2" kept, so no state hangs on the colour alone.
 */
export function matrixCellText(cell: Pick<BulkCell, "tracks" | "kept" | "episodes" | "size">, season: boolean): string {
  const state = keepState(cell.kept, cell.tracks);
  if (season && state === "partly") return `${cell.kept}/${cell.tracks}`;
  const count = !season ? `${cell.episodes}/${cell.size}` : cell.tracks > 1 ? String(cell.tracks) : "";
  if (state === "kept") return count;
  return `${state === "removed" ? REMOVED_MARK : PARTLY_MARK}${season || count === "" ? "" : " "}${count}`;
}

/**
 * The width of a cell. Cells are inline boxes and carry `align-middle`: an empty one would sit on
 * the text baseline and make its row taller than a row whose cells show text, so rows jumped when
 * a click changed what their cells show.
 */
function cellWidth(season: boolean): string {
  return season ? "w-6" : "w-13";
}

/** A cell where the row has no track: dashed, or "?" while the episodes are not analysed. */
function EmptyCell({
  title,
  column,
  unknown,
  season,
}: {
  title: string;
  column: BulkColumn;
  unknown: boolean;
  season: boolean;
}) {
  const label = unknown ? `${column.title}: not analysed yet` : `${title}: not in ${column.title}`;
  return (
    <span
      title={label}
      aria-label={label}
      className={cn(
        "inline-flex h-6 items-center justify-center rounded-sm border border-dashed align-middle text-2xs text-muted-foreground",
        cellWidth(season),
      )}
    >
      {unknown ? "?" : season ? "" : "–"}
    </span>
  );
}

/**
 * The language of an opened row (D157): a code for all its tracks in every episode. Enter sets it,
 * Esc puts back the row's own; empty returns each track to the language in its file.
 */
function BulkLanguageRowView({
  row,
  columns,
  layout,
  onSet,
}: {
  row: BulkRow;
  columns: BulkColumn[];
  layout: BulkLayout;
  onSet: (typed: string) => void;
}) {
  const title = rowTitle(row);
  const own = row.language ?? "";
  const [typed, setTyped] = useState(own);
  const changed = typed.trim() !== own;
  const key = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter" && changed) {
      event.preventDefault();
      onSet(typed);
    } else if (event.key === "Escape" && changed) {
      event.stopPropagation();
      setTyped(own);
    }
  };
  return (
    <tr data-motion={`language:${row.key}`} className="bg-muted/20 *:border-b last:*:border-b-0">
      <td className="px-2 py-1 align-middle" />
      <td className="py-1 pr-2 pl-8 align-middle text-xs text-muted-foreground">Language</td>
      <td colSpan={layout === "matrix" ? columns.length : 1} className="px-2 py-1 align-middle">
        <span className="flex items-center gap-2">
          <input
            type="text"
            spellCheck={false}
            maxLength={35}
            aria-label={`Language of ${title} in every episode`}
            title="A code such as no, de or pt-BR for every track of this row. Empty: each track's language in its file"
            placeholder="e.g. no"
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            onKeyDown={key}
            className="h-6 w-24 rounded-md border bg-background px-1.5 font-mono text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
          />
          <button
            type="button"
            disabled={!changed}
            onClick={() => onSet(typed)}
            className="h-6 rounded-md border px-2 text-xs hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
          >
            Set
          </button>
        </span>
      </td>
    </tr>
  );
}

/** One flag of an opened row: a button for every episode, then a cell per episode or season. */
function BulkFlagRowView({
  row,
  flagRow,
  columns,
  layout,
  season,
  onClick,
}: {
  row: BulkRow;
  flagRow: BulkFlagRow;
  columns: BulkColumn[];
  layout: BulkLayout;
  season: boolean;
  onClick: (column: BulkColumn | null) => void;
}) {
  const title = rowTitle(row);
  const flag = BULK_FLAG_TITLES[flagRow.flag];
  const state = flagState(flagRow.on, flagRow.places);
  const label = `${state === "on" ? "Clear" : "Set"} ${flag} on ${title} in every episode that has it`;
  const Icon = state === "on" ? Check : state === "partly" ? Minus : null;
  return (
    <tr data-motion={`flag:${row.key}:${flagRow.flag}`} className="bg-muted/20 *:border-b last:*:border-b-0">
      <td className="px-2 py-1 align-middle">
        <button
          type="button"
          aria-label={label}
          title={label}
          onClick={() => onClick(null)}
          className={cn(
            "ml-2 flex h-5 w-6 items-center justify-center rounded-md border focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
            FLAG_STATE_CLASS[state],
          )}
        >
          {Icon && <Icon className="h-3 w-3" aria-hidden />}
        </button>
      </td>
      <td className="py-1 pr-2 pl-8 align-middle text-xs text-muted-foreground">{flag}</td>
      {layout === "matrix" ? (
        columns.map((column, i) => (
          <td key={column.id} className="px-0.5 py-1 text-center align-middle">
            <FlagMatrixCell
              title={`${flag} of ${title}`}
              column={column}
              cell={flagRow.cells[i]}
              season={season}
              onClick={() => onClick(column)}
            />
          </td>
        ))
      ) : (
        <td className="px-2 py-1 align-middle text-xs whitespace-nowrap text-muted-foreground tabular-nums">
          on in {flagRow.onEpisodes} of {row.episodes} {row.episodes === 1 ? "episode" : "episodes"}
        </td>
      )}
    </tr>
  );
}

function FlagMatrixCell({
  title,
  column,
  cell,
  season,
  onClick,
}: {
  title: string;
  column: BulkColumn;
  cell: BulkFlagCell;
  season: boolean;
  onClick: () => void;
}) {
  if (cell.places === 0) {
    const unknown = cell.unknown > 0 && cell.unknown === cell.size;
    return <EmptyCell title={title} column={column} unknown={unknown} season={season} />;
  }
  const state = flagState(cell.on, cell.places);
  const now = state === "partly" ? `on in ${cell.on} of ${cell.places}` : state;
  const shown = cell.manual ? `${now} (set by you)` : now;
  const label = `${title} in ${column.title}: ${shown}. Click to switch it ${state === "on" ? "off" : "on"} there`;
  const text = season
    ? { on: ON_MARK, off: "", partly: PARTLY_MARK }[state]
    : `${cell.on}/${cell.places}`;
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={onClick}
      className={cn(
        "relative inline-flex h-6 items-center align-middle justify-center rounded-sm border text-2xs tabular-nums focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
        cellWidth(season),
        FLAG_STATE_CLASS[state],
      )}
    >
      {text}
      {cell.manual && (
        // On the accent fill an accent dot would vanish.
        <span
          className={cn(
            "absolute top-0.5 right-0.5 h-1.5 w-1.5 rounded-full",
            state === "off" ? "bg-primary" : "bg-foreground",
          )}
          aria-hidden
        />
      )}
    </button>
  );
}
