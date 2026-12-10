import { useEffect, useState, type KeyboardEvent } from "react";
import { CircleAlert, Pause, Play, RotateCcw, Tv } from "lucide-react";
import { commands, type CueRow, type ManualSyncMode, type VisualLines_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { cueCache, useCues } from "@/hooks/use-cues";
import { messageOf, unwrap } from "@/lib/backend";
import { parseShift, shiftSamples, shiftText } from "@/lib/manual-sync";
import type { BatchRow } from "@/lib/subtitle-batch";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";
import type { SceneKey, VisualSync } from "@/lib/visual-sync";
import { VisualSyncMode } from "./visual-sync-mode";

/** How long the shift has to stay still before mpv's preview follows it. */
const PREVIEW_DELAY_MS = 300;
/** "Show in mpv" starts this long before the line it shows, to hear it come. */
const LEAD_IN_MS = 2000;
const PANEL_HEADING = "text-2xs font-semibold tracking-wider text-muted-foreground uppercase";
const STEPS = [
  { label: "−1 s", ms: -1000 },
  { label: "−0.1 s", ms: -100 },
  { label: "+0.1 s", ms: 100 },
  { label: "+1 s", ms: 1000 },
] as const;
const MODES: { value: ManualSyncMode; label: string }[] = [
  { value: "shift", label: "Shift" },
  { value: "visual", label: "Visual sync" },
];

/** What both modes work on: the subtitle in the editor, its audio track, and whether it can be moved. */
type RowContext = {
  row: BatchRow;
  audio: number | null;
  /** Why the subtitle cannot be moved now (no SRT, busy, in a remux); null when it can. */
  blocked: string | null;
  /** Why mpv cannot play (missing); null when it can. */
  playBlocked: string | null;
  onShowMpvTools: () => void;
};

/**
 * "Manual sync" (D104, D105), the "Timing" tab of the editor of one subtitle (D108): "Shift"
 * moves every line by the same time, "Visual sync" puts two lines where they are spoken. mpv shows
 * the video; Muxo's copy changes only on "Apply", and "Restore original" (D103) undoes that.
 * Mounted per row (`key`), so nothing carries over to another subtitle. The cues come from the
 * store shared with the cue list and read ahead (plan 23).
 */
export function ManualSyncPanel({
  row,
  cuesVersion,
  audio,
  blocked,
  playBlocked,
  onShowMpvTools,
  mode,
  onMode,
  visual,
  onVisual,
  lines,
  playMs,
  onPlayMs,
}: {
  row: BatchRow | null;
  /** The version of Muxo's copy of `row` (cue count, newest job, restore): another reads the cues again. */
  cuesVersion: string;
  /** The audio track of the row (column "Audio", D100). */
  audio: number | null;
  blocked: string | null;
  playBlocked: string | null;
  onShowMpvTools: () => void;
  mode: ManualSyncMode;
  onMode: (mode: ManualSyncMode) => void;
  /** The two scenes of Visual sync for this row, kept by the tab (the cue list picks them too). */
  visual: VisualSync | null;
  onVisual: (update: (visual: VisualSync) => VisualSync) => void;
  /** The lines Visual sync starts on (setting, D105 addendum). */
  lines: VisualLines_Serialize;
  /** How long "Play … and back" plays per scene (setting, D106), and saving another length. */
  playMs: Record<SceneKey, number>;
  onPlayMs: (which: SceneKey, ms: number) => Promise<void>;
}) {
  const read = useCues(row, cuesVersion);
  // A subtitle without cues to show (no SRT, copy missing) has none to move: said as before.
  const cues = read.unavailable === null ? read.cues : [];
  const error = read.error ?? (row === null ? null : read.unavailable);

  if (row === null || visual === null) {
    return (
      <p className="text-sm text-muted-foreground">No subtitle is open.</p>
    );
  }
  const context: RowContext = { row, audio, blocked, playBlocked, onShowMpvTools };
  // "Apply" moved the lines: the cue count stays, so the version shows no change; read again.
  const onApplied = () => void cueCache.refresh(row.path, row.trackId);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <div role="group" aria-label="Manual sync mode" className="flex">
          {MODES.map((m, i) => (
            <Button
              key={m.value}
              variant="outline"
              size="sm"
              aria-pressed={mode === m.value}
              className={cn(
                i === 0 ? "rounded-r-none" : "-ml-px rounded-l-none",
                mode === m.value && "border-primary/50 bg-accent",
              )}
              onClick={() => onMode(m.value)}
            >
              {m.label}
            </Button>
          ))}
        </div>
      </div>
      {blocked !== null && (
        <p role="status" className="flex items-center gap-1.5 text-xs text-warning">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {blocked}
        </p>
      )}
      {mode === "shift" ? (
        <ShiftMode {...context} cues={cues} onApplied={onApplied} />
      ) : (
        <VisualSyncMode {...context} cues={cues} visual={visual} onVisual={onVisual} onApplied={onApplied} lines={lines} playMs={playMs} onPlayMs={onPlayMs} />
      )}
      {error !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      )}
    </div>
  );
}

/**
 * "Shift" (D104): every line earlier or later by the same time. mpv shows a preview of it live;
 * "Apply shift" writes Muxo's copy. Play/Pause (D186) checks it: the first Play is "Show in mpv",
 * later ones go on where mpv stands; Pause stops it there.
 */
export function ShiftMode({
  row,
  audio,
  blocked,
  playBlocked,
  onShowMpvTools,
  cues,
  onApplied,
}: RowContext & { cues: CueRow[] | null; onApplied: () => void }) {
  const [offset, setOffset] = useState(0);
  // The field's text while it is typed in; null shows the shift.
  const [typed, setTyped] = useState<string | null>(null);
  const [mpvShowing, setMpvShowing] = useState(false);
  // What Play/Pause last told mpv; pausing in mpv itself is not seen (a Pause there only stops).
  const [playing, setPlaying] = useState(false);
  const [busy, setBusy] = useState(false);
  const [mpvNote, setMpvNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [applying, setApplying] = useState(false);
  const { path, trackId } = row;

  // mpv's preview follows the shift once it stays still for a moment.
  useEffect(() => {
    if (!mpvShowing) return;
    const timer = window.setTimeout(() => {
      void unwrap(() => commands.mpvPreview(path, trackId, { kind: "shift", ms: offset }), "The preview failed")
        .then((shown) => {
          if (!shown) {
            setMpvShowing(false);
            setPlaying(false);
            setMpvNote("mpv shows something else or was closed; “Show in mpv” opens the preview again.");
          }
        })
        .catch((e: unknown) => setError(messageOf(e)));
    }, PREVIEW_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, [offset, mpvShowing, path, trackId]);

  const disabled = blocked !== null || applying;
  const samples = shiftSamples(cues ?? [], offset);
  const typedShift = typed === null ? offset : parseShift(typed);
  const shiftBy = (ms: number) => {
    setTyped(null);
    setOffset((now) => now + ms);
  };
  const takeTyped = () => {
    if (typed === null) return;
    const ms = parseShift(typed);
    if (ms === null) return;
    setOffset(ms);
    setTyped(null);
  };
  const onFieldKey = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") takeTyped();
    if (event.key === "Escape") setTyped(null);
  };

  function showInMpv() {
    if (cues === null || cues.length === 0) return;
    const middle = cues[Math.floor((cues.length - 1) / 2)];
    setError(null);
    setMpvNote(null);
    void unwrap(
      () =>
        commands.mpvShowAt({
          path,
          trackId,
          audioTrackId: audio,
          atMs: Math.max(0, middle.startMs + offset - LEAD_IN_MS),
          paused: false,
          retime: { kind: "shift", ms: offset },
        }),
      "mpv could not be started",
    )
      .then(() => {
        setMpvShowing(true);
        setPlaying(true);
      })
      .catch((e: unknown) => setError(messageOf(e)));
  }

  /** Play goes on where mpv stands (the preview not shown yet: "Show in mpv"); Pause stops there. */
  function playOrPause() {
    if (!mpvShowing) {
      showInMpv();
      return;
    }
    const paused = playing;
    setBusy(true);
    setError(null);
    setMpvNote(null);
    void (async () => {
      const now = await unwrap(() => commands.mpvPosition(), "mpv could not be asked");
      if (now === null) {
        setMpvShowing(false);
        setPlaying(false);
        setMpvNote("mpv was closed; “Play” opens the preview again.");
        return;
      }
      await unwrap(
        () =>
          commands.mpvShowAt({
            path,
            trackId,
            audioTrackId: audio,
            atMs: now,
            paused,
            retime: { kind: "shift", ms: offset },
          }),
        "mpv could not be started",
      );
      setPlaying(!paused);
    })()
      .catch((e: unknown) => setError(messageOf(e)))
      .finally(() => setBusy(false));
  }

  function apply() {
    if (offset === 0) return;
    const ms = offset;
    const name = row.fileName;
    setApplying(true);
    setError(null);
    void unwrap(() => commands.retimeSubtitle(path, trackId, { kind: "shift", ms }), "Moving the lines failed")
      .then(() => {
        setOffset(0);
        setTyped(null);
        onApplied();
        showToast(`Moved every line of ${name} by ${shiftText(ms)}. “Restore original” undoes it.`, "info");
      })
      .catch((e: unknown) => setError(messageOf(e)))
      .finally(() => setApplying(false));
  }

  return (
    <>
      <div className="grid items-start gap-3 [grid-template-columns:repeat(auto-fill,minmax(22rem,1fr))]">
        <section aria-label="Shift" className="flex flex-col gap-3 rounded-md border bg-card p-3">
          <h3 className={PANEL_HEADING}>Shift every line</h3>
          <div className="flex flex-wrap items-center gap-1.5">
            {STEPS.slice(0, 2).map((step) => (
              <Button key={step.label} variant="outline" size="sm" disabled={disabled} onClick={() => shiftBy(step.ms)}>
                {step.label}
              </Button>
            ))}
            <label className="sr-only" htmlFor="manual-shift">
              Shift in seconds
            </label>
            <input
              id="manual-shift"
              inputMode="decimal"
              className={cn(
                "h-8 w-28 rounded-md border bg-background px-2 text-center font-mono text-sm tabular-nums",
                "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50",
                typedShift === null && "border-destructive",
              )}
              aria-invalid={typedShift === null}
              aria-describedby="manual-shift-hint"
              disabled={disabled}
              value={typed ?? (offset / 1000).toFixed(3)}
              onChange={(e) => setTyped(e.target.value)}
              onBlur={takeTyped}
              onKeyDown={onFieldKey}
            />
            {STEPS.slice(2).map((step) => (
              <Button key={step.label} variant="outline" size="sm" disabled={disabled} onClick={() => shiftBy(step.ms)}>
                {step.label}
              </Button>
            ))}
            <Button variant="ghost" size="sm" disabled={disabled || (offset === 0 && typed === null)} onClick={() => shiftBy(-offset)}>
              <RotateCcw aria-hidden />
              Reset
            </Button>
          </div>
          <p id="manual-shift-hint" className={cn("text-xs", typedShift === null ? "text-destructive" : "text-muted-foreground")}>
            {typedShift === null
              ? "Enter seconds, e.g. 1.5 or -0.25."
              : offset === 0
                ? "Seconds; a negative shift shows the lines earlier. Enter takes a typed value."
                : `Every line shows ${offset > 0 ? "later" : "earlier"} by ${shiftText(offset)}.`}
          </p>
        </section>

        <section aria-label="Before and after" className="flex flex-col gap-2 rounded-md border bg-card p-3">
          <h3 className={PANEL_HEADING}>Before → after</h3>
          {cues === null ? (
            <p className="text-xs text-muted-foreground">Reading the lines…</p>
          ) : (
            <ul className="flex flex-col gap-1 font-mono text-xs tabular-nums">
              {samples.map((s) => (
                <li key={s.index} className="flex gap-3">
                  <span className="w-12 text-muted-foreground">#{s.index}</span>
                  <span className="text-muted-foreground">{s.before}</span>
                  <span aria-hidden>→</span>
                  <span className={cn(offset !== 0 && "font-medium")}>{s.after}</span>
                </li>
              ))}
            </ul>
          )}
          <p className="text-xs text-muted-foreground">Times below zero become 00:00:00,000.</p>
        </section>
      </div>

      <div className="flex flex-wrap items-center gap-2 rounded-md border bg-card px-3 py-2">
        <p className="min-w-0 flex-1 text-sm font-medium">
          {offset === 0 ? "Nothing to apply yet" : `Shift all ${cues?.length ?? "…"} lines by ${shiftText(offset)}`}
        </p>
        {playBlocked === null && (
          <Button
            variant="outline"
            size="sm"
            disabled={blocked !== null || cues === null || cues.length === 0 || busy}
            title={
              playing
                ? "Pauses mpv where it stands"
                : mpvShowing
                  ? "Plays on from where mpv stands, with the lines shifted"
                  : "Plays from shortly before a line in the middle, with the lines shifted"
            }
            onClick={playOrPause}
          >
            {playing ? <Pause aria-hidden /> : <Play aria-hidden />}
            {playing ? "Pause" : "Play"}
          </Button>
        )}
        {playBlocked === null ? (
          <Button
            variant="outline"
            size="sm"
            disabled={blocked !== null || cues === null || cues.length === 0}
            title="Plays from shortly before a line in the middle, with the lines shifted; mpv follows every change"
            onClick={showInMpv}
          >
            <Tv aria-hidden />
            {mpvShowing ? "Showing in mpv" : "Show in mpv"}
          </Button>
        ) : (
          <Button variant="outline" size="sm" title={playBlocked} onClick={onShowMpvTools}>
            <Tv aria-hidden />
            Show mpv in Tools
          </Button>
        )}
        <Button size="sm" disabled={disabled || offset === 0} onClick={apply}>
          Apply shift
        </Button>
      </div>
      {mpvNote !== null && <p className="text-xs text-muted-foreground">{mpvNote}</p>}
      {error !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          {error}
        </p>
      )}
    </>
  );
}
