import type { ReactNode } from "react";
import { AudioWaveform, ChevronRight, CircleAlert, CircleCheck, LoaderCircle, Plus, Square, Trash2, TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { CHECKBOX, TriBox } from "@/components/tri-box";
import { SELECT } from "@/components/sync-dialog";
import { confidenceOf, fileName, shownStatus, type Pair, type PairFacts, type TrackUse } from "@/lib/audio-batch";
import { formatOffset, type Slot, type TrackOption } from "@/lib/audio-sync";
import { cn } from "@/lib/utils";

const HEAD = "px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

export type BatchRow = { pair: Pair; facts: PairFacts };

/** The audio tracks of one file of a row and the one in use (D152). */
export type TrackPick = {
  options: readonly TrackOption[];
  use: TrackUse;
  loading: boolean;
  error: string | null;
  /** The track added when it is not the measured one (D156), and whether the kind to add is missing. */
  adds?: string | null;
  addMissing?: boolean;
};

/**
 * The list of Audio sync (D150): the references and the files whose tracks are added, paired by
 * episode, with the measured offset and how far it can be trusted. A row opens the single view.
 */
export function AudioBatchList({
  header,
  rows,
  error,
  trackBar,
  writeBar,
  checkedOf,
  blockedOf,
  trackPickOf,
  measureAllOff,
  busyAny,
  clearOff,
  onAdd,
  onClear,
  onMeasureAll,
  onStop,
  onOpen,
  onTick,
  onTickAll,
  onTrack,
}: {
  /** The tab's title, back button and description. */
  header: ReactNode;
  rows: readonly BatchRow[];
  error: string | null;
  /** The tracks every row measures with and adds (D152, D156). */
  trackBar: ReactNode;
  /** Language, name and target of the new tracks and "Add tracks to N files" (D151). */
  writeBar: ReactNode;
  checkedOf: (row: BatchRow) => boolean;
  /** Why "Add tracks to N files" leaves the row out; `null` when it writes it. */
  blockedOf: (row: BatchRow) => string | null;
  trackPickOf: (row: BatchRow, slot: Slot) => TrackPick;
  /** Why "Measure all" is off; `null` when there is something to measure. */
  measureAllOff: string | null;
  /** A measurement or a track being added of the list waits or runs. */
  busyAny: boolean;
  /** Why "Clear" is off (a track is being added); `null` when it is on. */
  clearOff: string | null;
  onAdd: (slot: Slot) => void;
  onClear: (slot: Slot) => void;
  onMeasureAll: () => void;
  onStop: () => void;
  onOpen: (id: number) => void;
  onTick: (id: number, on: boolean) => void;
  onTickAll: (on: boolean) => void;
  /** A track chosen for one episode, or `null`: as for all episodes (D152). */
  onTrack: (id: number, slot: Slot, track: number | null) => void;
}) {
  const tickedCount = rows.filter(checkedOf).length;
  const allTicked = tickedCount === 0 ? false : tickedCount === rows.length ? true : "indeterminate";
  const references = rows.filter((r) => r.pair.reference !== null).length;
  const others = rows.filter((r) => r.pair.other !== null).length;
  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="flex shrink-0 flex-col gap-3 border-b px-6 py-4">
        {header}
        <div className="flex flex-wrap items-center gap-2">
          <Button size="sm" variant="outline" onClick={() => onAdd("reference")}>
            <Plus aria-hidden />
            Add references…
          </Button>
          <Button size="sm" variant="outline" onClick={() => onAdd("other")}>
            <Plus aria-hidden />
            Add other releases…
          </Button>
          <Button
            size="sm"
            variant="ghost"
            {...blockedProps(
              clearOff,
              "Clear references",
              "Removes the references from the list; the files stay as they are",
              "ghost",
            )}
            disabled={clearOff === null && references === 0}
            onClick={() => {
              if (clearOff === null) onClear("reference");
            }}
          >
            <Trash2 aria-hidden />
            Clear references
          </Button>
          <Button
            size="sm"
            variant="ghost"
            {...blockedProps(
              clearOff,
              "Clear other releases",
              "Removes the other releases from the list; the files stay as they are",
              "ghost",
            )}
            disabled={clearOff === null && others === 0}
            onClick={() => {
              if (clearOff === null) onClear("other");
            }}
          >
            <Trash2 aria-hidden />
            Clear other releases
          </Button>
          <span className="flex-1" />
          <span className="text-xs text-muted-foreground tabular-nums">
            {rows.length} episodes · {references} references · {others} other releases
          </span>
          {busyAny && (
            <Button
              size="sm"
              variant="ghost"
              onClick={onStop}
              title="Cancels the measurements and the tracks being added of the list that wait or run"
            >
              <Square aria-hidden />
              Stop
            </Button>
          )}
          <Button
            size="sm"
            {...blockedProps(
              measureAllOff,
              "Measure all",
              "Measures every pair not measured yet, one after the other",
              "default",
            )}
            onClick={() => {
              if (measureAllOff === null) onMeasureAll();
            }}
          >
            <AudioWaveform aria-hidden />
            Measure all
          </Button>
        </div>
        {trackBar}
        {writeBar}
        {error !== null && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
      </div>
      <div className="min-h-0 flex-1 overflow-auto">
        <table className="w-full min-w-[56rem] table-fixed text-xs">
          <colgroup>
            <col className="w-9" />
            <col className="w-28" />
            <col />
            <col />
            <col className="w-24" />
            <col className="w-40" />
            <col className="w-52" />
            <col className="w-20" />
          </colgroup>
          <thead className="sticky top-0 z-10 border-b bg-card">
            <tr>
              <th className={HEAD}>
                <TriBox state={allTicked} label="Tick all episodes, or none" onChange={onTickAll} />
              </th>
              <th className={HEAD}>Episode</th>
              <th className={HEAD}>Reference</th>
              <th className={HEAD}>Other release</th>
              <th className={cn(HEAD, "text-right")}>Offset</th>
              <th className={HEAD} title="Share of the measured windows that agree on the offset, and how far apart they lie">
                Confidence
              </th>
              <th className={HEAD}>Status</th>
              <th className={HEAD}>
                <span className="sr-only">Open</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row, index) => {
              const { pair, facts } = row;
              const checked = checkedOf(row);
              return (
                <tr
                  key={pair.id}
                  // A double-click on the row, not on its box or button, opens it (as in the Subtitles tab, D108).
                  onDoubleClick={(e) => {
                    if (!(e.target instanceof Element) || e.target.closest("button, input, select") === null) onOpen(pair.id);
                  }}
                  className="border-b hover:bg-muted/50"
                >
                  <td className="px-2 py-1.5">
                    <input
                      type="checkbox"
                      className={CHECKBOX}
                      aria-label={`Add the track of ${pair.code ?? `episode ${index + 1}`}`}
                      title="Ticked rows are added with “Add tracks to N files”"
                      checked={checked}
                      onChange={(e) => onTick(pair.id, e.target.checked)}
                    />
                  </td>
                  <td className="px-2 py-1.5 font-mono text-2xs tabular-nums">{pair.code ?? `#${index + 1}`}</td>
                  <td className="min-w-0 px-2 py-1.5">
                    <FileCell
                      path={pair.reference}
                      label="reference"
                      pick={trackPickOf(row, "reference")}
                      onTrack={(track) => onTrack(pair.id, "reference", track)}
                    />
                  </td>
                  <td className="min-w-0 px-2 py-1.5">
                    <FileCell
                      path={pair.other}
                      label="other release"
                      pick={trackPickOf(row, "other")}
                      onTrack={(track) => onTrack(pair.id, "other", track)}
                    />
                  </td>
                  <td className="px-2 py-1.5 text-right tabular-nums">
                    {pair.reference === null || pair.other === null
                      ? ""
                      : facts.offsetMs === null || !facts.offsetChosen
                        ? "—"
                        : formatOffset(facts.offsetMs)}
                  </td>
                  <td className="px-2 py-1.5">
                    <ConfidenceCell facts={facts} />
                  </td>
                  <td className="min-w-0 px-2 py-1.5">
                    <StatusCell pair={pair} facts={facts} blocked={checked ? blockedOf(row) : null} />
                  </td>
                  <td className="px-2 py-1.5">
                    <div className="flex justify-end">
                      <Button
                        size="sm"
                        variant="outline"
                        className="h-6 gap-0.5 px-2 text-xs"
                        title="Open this episode: its files, the waves and Add track"
                        onClick={() => onOpen(pair.id)}
                      >
                        Open
                        <ChevronRight className="size-3.5" aria-hidden />
                      </Button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}

/** A file of a row with the audio track it uses; another can be chosen for this episode (D152). Below, the track added when it differs (D156). */
function FileCell({
  path,
  label,
  pick,
  onTrack,
}: {
  path: string | null;
  label: string;
  pick: TrackPick;
  onTrack: (track: number | null) => void;
}) {
  if (path === null) {
    return (
      <span className="flex items-center gap-1 text-warning">
        <TriangleAlert className="h-3 w-3 shrink-0" aria-hidden />
        Missing
      </span>
    );
  }
  const inUse = pick.options.find((option) => option.id === pick.use.id)?.label ?? "none";
  return (
    <span className="flex min-w-0 flex-col gap-0.5">
      <span className="block truncate font-mono text-2xs" title={path}>
        {fileName(path)}
      </span>
      {pick.loading ? (
        <span className="text-2xs text-muted-foreground">Reading the tracks…</span>
      ) : pick.error !== null ? (
        <span className="truncate text-2xs text-destructive" title={pick.error}>
          {pick.error}
        </span>
      ) : pick.options.length === 0 ? (
        <span className="text-2xs text-destructive">No audio track</span>
      ) : (
        <select
          aria-label={`Audio track of the ${label} of ${fileName(path)}`}
          title={pick.use.own ? `Chosen for this episode: ${inUse}` : `As for all episodes: ${inUse}`}
          className={cn(SELECT, "h-6 px-1 text-2xs", pick.use.own && "border-primary font-medium")}
          value={pick.use.own ? String(pick.use.id) : "all"}
          onChange={(e) => onTrack(e.target.value === "all" ? null : Number(e.target.value))}
        >
          <option value="all">As for all: {pick.use.own ? "back to the choice for all" : inUse}</option>
          {pick.options.map((option) => (
            <option key={option.id} value={option.id}>
              {option.label}
            </option>
          ))}
        </select>
      )}
      {!pick.use.own && pick.use.kindMissing && (
        <span className="flex items-center gap-1 text-2xs text-warning">
          <TriangleAlert className="h-3 w-3 shrink-0" aria-hidden />
          No such track here; default used
        </span>
      )}
      {pick.adds != null && (
        <span className="truncate text-2xs text-muted-foreground" title={`Measured with the track above, adds ${pick.adds}`}>
          Adds: {pick.adds}
        </span>
      )}
      {pick.addMissing === true && (
        <span className="flex items-center gap-1 text-2xs text-warning">
          <TriangleAlert className="h-3 w-3 shrink-0" aria-hidden />
          No track of the kind to add here
        </span>
      )}
    </span>
  );
}

/** A bar of the agreeing windows with the percent, or what kept the offset from being sure. */
function ConfidenceCell({ facts }: { facts: PairFacts }) {
  if (facts.result === null) return null;
  const confidence = confidenceOf(facts.result);
  const color = confidence.tone === "success" ? "bg-success" : "bg-warning";
  return (
    <span className="flex min-w-0 items-center gap-2" title={confidence.detail}>
      {confidence.share !== null && (
        <span className="h-1.5 w-14 shrink-0 overflow-hidden rounded-pill bg-muted" aria-hidden>
          <span className={cn("block h-full", color)} style={{ width: `${Math.round(confidence.share * 100)}%` }} />
        </span>
      )}
      <span
        className={cn(
          "truncate tabular-nums",
          confidence.tone === "success" ? "text-success" : "text-warning",
        )}
      >
        {confidence.label}
      </span>
      <span className="sr-only">{confidence.detail}</span>
    </span>
  );
}

function StatusCell({ pair, facts, blocked }: { pair: Pair; facts: PairFacts; blocked: string | null }) {
  const status = shownStatus(pair, facts, blocked);
  const running = facts.mergePhase?.phase === "running" || facts.alignPhase?.phase === "running";
  const Icon = running
    ? LoaderCircle
    : status.tone === "success"
      ? CircleCheck
      : status.tone === "error"
        ? CircleAlert
        : status.tone === "warning"
          ? TriangleAlert
          : null;
  return (
    <span
      className={cn(
        "flex min-w-0 items-center gap-1.5",
        status.tone === "success"
          ? "text-success"
          : status.tone === "error"
            ? "text-destructive"
            : status.tone === "warning"
              ? "text-warning"
              : "text-muted-foreground",
      )}
      title={status.text}
    >
      {Icon !== null && <Icon className={cn("h-3.5 w-3.5 shrink-0", running && "animate-spin text-primary")} aria-hidden />}
      <span className="truncate">{status.text}</span>
    </span>
  );
}
