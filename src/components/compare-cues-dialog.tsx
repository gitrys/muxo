import { useId, useMemo, useState } from "react";
import type { CueRow } from "@/bindings";
import { CuesLoading } from "@/components/cues-loading";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { useTrackCues } from "@/hooks/use-track-cues";
import {
  compareCues,
  countsText,
  defaultPartner,
  shownRows,
  timingText,
  type ComparedRow,
  type CompareTrack,
  type CueStatus,
} from "@/lib/cue-compare";
import { cn } from "@/lib/utils";

const HEAD = "sticky top-0 border-b bg-card px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

/** The status as a word at the row's start, so it never rests on colour alone. */
const STATUS: Record<CueStatus, { label: string; row: string; word: string }> = {
  same: { label: "Same", row: "", word: "text-muted-foreground" },
  text: { label: "Text", row: "bg-warning/10", word: "text-warning" },
  time: { label: "Time", row: "bg-warning/10", word: "text-warning" },
  onlyA: { label: "Only A", row: "bg-primary/10", word: "text-primary" },
  onlyB: { label: "Only B", row: "bg-primary/10", word: "text-primary" },
};

function shiftText(ms: number): string {
  return `${ms > 0 ? "+" : "−"}${(Math.abs(ms) / 1000).toFixed(1)} s`;
}

function Cell({ cue }: { cue: CueRow | null }) {
  return (
    <>
      <td className="px-2 py-1.5 font-mono text-2xs whitespace-nowrap text-muted-foreground">
        {cue !== null && (
          <>
            <span className="tabular-nums">{cue.index}</span> {cue.start}
          </>
        )}
      </td>
      <td className="px-2 py-1.5 break-words whitespace-pre-wrap select-text">{cue?.text}</td>
    </>
  );
}

function Row({ row }: { row: ComparedRow }) {
  const status = STATUS[row.status];
  return (
    <tr className={cn("border-b align-top", status.row)}>
      <td className={cn("px-2 py-1.5 text-2xs font-semibold whitespace-nowrap", status.word)}>
        {status.label}
        {row.status === "time" && row.shiftMs !== null && (
          <span className="block font-normal tabular-nums">{shiftText(row.shiftMs)}</span>
        )}
      </td>
      <Cell cue={row.a} />
      <Cell cue={row.b} />
    </tr>
  );
}

/**
 * Two subtitle tracks of a file cue by cue (D159): the same cues side by side on one row, a cue
 * only one track has with a gap on the other side, so the columns never drift apart; another
 * text or time is marked. The timing of B against A (an offset, or one that grows) is taken out
 * first and named above. A is the track the menu was opened on; B can be changed.
 */
export function CompareCuesDialog({
  path,
  fileName,
  tracks,
  first,
  second: chosen,
  onClose,
}: {
  path: string;
  fileName: string;
  /** The subtitle tracks whose cues can be read. */
  tracks: CompareTrack[];
  first: CompareTrack;
  /** The track to compare with, when the user picked both (W3); else Muxo's guess. */
  second?: number;
  onClose: () => void;
}) {
  const others = tracks.filter((t) => t.id !== first.id);
  const [second, setSecond] = useState<number>(
    () => (others.some((t) => t.id === chosen) ? chosen : undefined) ?? defaultPartner(first, tracks) ?? others[0]?.id ?? first.id,
  );
  const [onlyDifferences, setOnlyDifferences] = useState(false);
  const [filter, setFilter] = useState("");
  const loadingA = useTrackCues(path, first.id);
  const loadingB = useTrackCues(path, second);
  const selectId = useId();

  const a = loadingA.state.kind === "ready" ? loadingA.state.cues : null;
  const b = loadingB.state.kind === "ready" ? loadingB.state.cues : null;
  const comparison = useMemo(() => (a !== null && b !== null ? compareCues(a, b) : null), [a, b]);
  const shown = useMemo(
    () => (comparison === null ? [] : shownRows(comparison.rows, onlyDifferences, filter)),
    [comparison, onlyDifferences, filter],
  );
  const span = a !== null && a.length > 0 ? (a[a.length - 1]?.startMs ?? 0) - a[0].startMs : 0;

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[46rem] max-h-[88vh] w-[72rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Compare cues</DialogTitle>
          <DialogDescription>
            Two subtitle tracks of <span className="font-mono text-2xs select-text">{fileName}</span>, cue by cue: the
            same cues on one row, a cue only one has with a gap beside it.
          </DialogDescription>
          <div className="grid grid-cols-[auto_1fr] items-center gap-x-2 gap-y-1 text-sm">
            <span className="font-semibold">A</span>
            <span className="truncate">
              {first.label}
              {a !== null && <span className="text-muted-foreground"> · {a.length} cues</span>}
            </span>
            <label htmlFor={selectId} className="font-semibold">
              B
            </label>
            <span className="flex min-w-0 items-center gap-2">
              <select
                id={selectId}
                value={second}
                onChange={(e) => setSecond(Number(e.target.value))}
                className="h-7 min-w-0 max-w-full rounded-md border bg-background px-1.5 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
              >
                {others.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.label}
                  </option>
                ))}
              </select>
              {b !== null && <span className="shrink-0 text-muted-foreground">{b.length} cues</span>}
            </span>
          </div>
          {comparison !== null && (
            <>
              <p role="status" className="text-sm">
                {countsText(comparison.counts)} · {timingText(comparison.timing, span)}
              </p>
              <div className="flex items-center gap-3">
                <input
                  type="search"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  placeholder="Filter by text, time or number…"
                  aria-label="Filter the cues"
                  className="h-8 flex-1 rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
                />
                <label className="flex shrink-0 items-center gap-1.5 text-sm">
                  <input
                    type="checkbox"
                    checked={onlyDifferences}
                    onChange={(e) => setOnlyDifferences(e.target.checked)}
                    className="h-3.5 w-3.5 accent-primary"
                  />
                  Only differences
                </label>
              </div>
            </>
          )}
        </div>
        {comparison === null ? (
          <div className="flex flex-1 flex-col gap-4">
            <CuesLoading loading={loadingA} what="A: " />
            <CuesLoading loading={loadingB} what="B: " />
          </div>
        ) : comparison.rows.length === 0 ? (
          <p className="flex flex-1 items-center justify-center text-sm text-muted-foreground">Neither track has cues.</p>
        ) : (
          <div className="min-h-0 flex-1 overflow-auto rounded-md border">
            <table className="w-full table-fixed text-xs">
              <colgroup>
                <col className="w-16" />
                <col className="w-32" />
                <col />
                <col className="w-32" />
                <col />
              </colgroup>
              <thead>
                <tr>
                  <th className={HEAD}>Status</th>
                  <th className={HEAD}># · Time A</th>
                  <th className={HEAD}>Text A</th>
                  <th className={HEAD}># · Time B</th>
                  <th className={HEAD}>Text B</th>
                </tr>
              </thead>
              <tbody>
                {shown.map((row, i) => (
                  <Row key={`${row.a?.index ?? "-"}:${row.b?.index ?? "-"}:${i}`} row={row} />
                ))}
                {shown.length === 0 && (
                  <tr>
                    <td colSpan={5} className="px-3 py-6 text-center text-sm text-muted-foreground">
                      {onlyDifferences && filter.trim() === "" ? "The tracks have the same cues." : "No cue matches the filter."}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
