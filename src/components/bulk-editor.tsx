import { useState } from "react";
import { Check, ChevronRight, Minus, X } from "lucide-react";
import type { TrackEdit_Deserialize } from "@/bindings";
import {
  type BulkCell,
  type BulkColumn,
  type BulkLayout,
  type BulkRow,
  bulkColumns,
  bulkView,
  cacheBulkLayout,
  cachedBulkLayout,
  keepEdits,
  keepEditsText,
  rowTitle,
} from "@/lib/bulk-tracks";
import type { ShownGroup } from "@/lib/group-view";
import { cn } from "@/lib/utils";

/**
 * The bulk editor of a season or series (D128): every track its episodes share as a row, where
 * it is as a cell per episode (a season per cell for a series), or as a count. A click keeps or
 * removes the row's tracks in every episode or in one cell; each click is one step of the history.
 */
export function BulkEditor({
  group,
  onEdit,
  onOpenGroup,
}: {
  group: ShownGroup;
  /** Sends the changes; `text` says what they do, for a warning about left-out files. */
  onEdit: (edits: TrackEdit_Deserialize[], text: string) => void;
  /** Shows one season of a series, episode by episode. */
  onOpenGroup: (id: string) => void;
}) {
  const [layout, setLayout] = useState<BulkLayout>(() => cachedBulkLayout());
  const view = bulkView(bulkColumns(group));
  const season = group.kind === "season";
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
            <LegendSwatch className="border-success/50 bg-success/20" label="kept" />
            <LegendSwatch className="border-destructive/60 bg-destructive/20" label="removed" />
            <LegendSwatch className="border-warning/60 bg-warning/20" label="partly" />
            <LegendSwatch className="border-dashed" label={season ? "not in this episode" : "in no episode"} />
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
        <div className="overflow-x-auto rounded-md border">
          <table className="w-full border-collapse text-sm">
            <thead>
              <tr className="border-b bg-muted/40 text-left text-xs font-semibold text-muted-foreground">
                <th scope="col" className="w-12 px-2 py-1.5 font-semibold">
                  Keep
                </th>
                <th scope="col" className="px-2 py-1.5 font-semibold">
                  Track
                </th>
                {layout === "matrix" ? (
                  view.columns.map((column) => (
                    <th key={column.id} scope="col" className="px-0.5 py-1.5 text-center font-semibold">
                      {season ? (
                        <span title={column.title} className="text-[10px] tabular-nums">
                          {column.label.replace(/^E/, "")}
                        </span>
                      ) : (
                        <button
                          type="button"
                          title={`Show ${column.title} episode by episode`}
                          onClick={() => onOpenGroup(column.id)}
                          className="inline-flex h-6 items-center rounded-md border px-1.5 text-[11px] text-foreground hover:bg-accent focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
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
              {view.rows.map((row) => (
                <BulkRowView
                  key={row.key}
                  row={row}
                  columns={view.columns}
                  episodes={view.episodes}
                  layout={layout}
                  season={season}
                  onClick={send}
                />
              ))}
            </tbody>
          </table>
        </div>
      )}
      <p className="text-xs text-muted-foreground">
        Keep changes a track in every episode that has it; a cell changes it in one{" "}
        {season ? "episode" : "season"} only. Changes become each episode&apos;s own, as in its track table, and
        are written with the next remux.
      </p>
    </div>
  );
}

function LegendSwatch({ className, label }: { className: string; label: string }) {
  return (
    <span className="flex items-center gap-1.5">
      <span className={cn("h-3.5 w-3.5 rounded-sm border", className)} aria-hidden />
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

const STATE_CLASS: Record<KeepState, string> = {
  kept: "border-success/50 bg-success/20 text-success",
  removed: "border-destructive/60 bg-destructive/20 text-destructive",
  partly: "border-warning/60 bg-warning/20 text-warning",
};

function BulkRowView({
  row,
  columns,
  episodes,
  layout,
  season,
  onClick,
}: {
  row: BulkRow;
  columns: BulkColumn[];
  episodes: number;
  layout: BulkLayout;
  season: boolean;
  onClick: (row: BulkRow, column: BulkColumn | null) => void;
}) {
  const title = rowTitle(row);
  const state = keepState(row.kept, row.tracks);
  const Icon = state === "kept" ? Check : state === "removed" ? X : Minus;
  const action = state === "removed" ? "Keep" : "Remove";
  const keepLabel = row.fixed ? `${title} is not changed here` : `${action} ${title} in every episode that has it`;
  const detail = [row.codecs.join(", "), row.names.slice(0, 2).map((n) => `“${n}”`).join(", ")]
    .filter((part) => part !== "")
    .join(" · ");
  const removed = row.tracks - row.kept;
  return (
    <tr className="border-b last:border-b-0">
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
            row.fixed ? "cursor-default opacity-50" : "hover:brightness-125",
          )}
        >
          <Icon className="h-3.5 w-3.5" aria-hidden />
        </button>
      </td>
      <td className="max-w-80 px-2 py-1.5 align-middle">
        <div className={cn("truncate font-semibold", state === "removed" && "text-muted-foreground line-through")}>
          {title}
        </div>
        {detail !== "" && (
          <div className="truncate text-xs text-muted-foreground" title={detail}>
            {detail}
          </div>
        )}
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
  const width = season ? "w-[22px]" : "w-[52px]";
  if (cell.tracks === 0) {
    const unknown = cell.unknown > 0 && cell.unknown === cell.size;
    const label = unknown ? `${column.title}: not analysed yet` : `${title}: not in ${column.title}`;
    return (
      <span
        title={label}
        aria-label={label}
        className={cn(
          "inline-flex h-[22px] items-center justify-center rounded-sm border border-dashed text-[11px] text-muted-foreground",
          width,
        )}
      >
        {unknown ? "?" : season ? "" : "–"}
      </span>
    );
  }
  const state = keepState(cell.kept, cell.tracks);
  const where = season ? column.title : `${column.title} (${cell.episodes} of ${cell.size} episodes)`;
  const kept = state === "kept" ? "kept" : state === "removed" ? "removed" : `${cell.kept} of ${cell.tracks} kept`;
  const now = cell.manual ? `${kept} (set by you)` : kept;
  const label = row.fixed
    ? `${title} in ${where}: ${now}`
    : `${title} in ${where}: ${now}. Click to ${state === "removed" ? "keep" : "remove"} it there`;
  const text = season ? (cell.tracks > 1 ? String(cell.tracks) : state === "removed" ? "×" : "") : `${cell.episodes}/${cell.size}`;
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      disabled={row.fixed}
      onClick={onClick}
      className={cn(
        "relative inline-flex h-[22px] items-center justify-center rounded-sm border text-[11px] tabular-nums focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
        width,
        STATE_CLASS[state],
        row.fixed ? "cursor-default opacity-50" : "hover:brightness-125",
      )}
    >
      {text}
      {cell.manual && (
        <span className="absolute top-0.5 right-0.5 h-1.5 w-1.5 rounded-full bg-primary" aria-hidden />
      )}
    </button>
  );
}
