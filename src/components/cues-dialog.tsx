import { useCallback, useEffect, useMemo, useState } from "react";
import { CircleAlert, LoaderCircle, RotateCcw, X } from "lucide-react";
import { commands, type CueRow, type Job_Serialize, type Track_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { useDelayed } from "@/hooks/use-delayed";
import { useJobs } from "@/hooks/use-jobs";
import { filterCues } from "@/lib/removed-segments";

const HEAD = "sticky top-0 border-b bg-card px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

/** Where the dialog stands: asking, a job reading the track out, the cues, or why there are none. */
type CuesState =
  | { kind: "asking" }
  | { kind: "reading"; job: number }
  | { kind: "ready"; cues: CueRow[] }
  | { kind: "failed"; message: string; again: boolean };

/** Why the reading job `job` ended without cues, or null while it waits, runs or succeeded. */
function jobEnd(job: Job_Serialize | undefined): CuesState | null {
  if (job?.state === "cancelled") return { kind: "failed", message: "Reading the cues was cancelled.", again: true };
  if (job?.state === "failed" || job?.state === "interrupted")
    return { kind: "failed", message: job.error ?? job.message ?? "Reading the cues stopped.", again: true };
  return null;
}

/** The track as the table names it: number, language and name. */
function trackLabel(track: Track_Serialize): string {
  const parts = [`Subtitle track ${track.id}`, track.language, track.name && `“${track.name}”`];
  return parts.filter(Boolean).join(" · ");
}

/**
 * The cues of one subtitle track (D97), to check whether Muxo took it for forced, SDH or
 * commentary rightly: number, time and text, with a filter. An added subtitle comes from Muxo's
 * copy at once; a track of the file is read out by a job (the whole file), which "Cancel" stops.
 * The backend keeps what it read until the file changes or Muxo starts again.
 */
export function CuesDialog({
  path,
  fileName,
  track,
  onClose,
}: {
  path: string;
  fileName: string;
  track: Track_Serialize;
  onClose: () => void;
}) {
  const [state, setState] = useState<CuesState>({ kind: "asking" });
  const [filter, setFilter] = useState("");
  const [cancelError, setCancelError] = useState<string | null>(null);
  const { jobs } = useJobs();

  // Sets the state only once the answer is there (not while an effect runs).
  const ask = useCallback(() => {
    let active = true;
    commands
      .readTrackCues(path, track.id)
      .then((result) => {
        if (!active) return;
        if (result.status === "error") setState({ kind: "failed", message: result.error.message, again: false });
        else if (result.data.kind === "ready") setState({ kind: "ready", cues: result.data.cues });
        else setState({ kind: "reading", job: result.data.job });
      })
      .catch((e: unknown) => {
        if (active) setState({ kind: "failed", message: `The cues could not be read: ${String(e)}`, again: true });
      });
    return () => {
      active = false;
    };
  }, [path, track.id]);

  useEffect(() => ask(), [ask]);

  // The job, from the backend's job list. Done → ask again (now from the cache); ended otherwise → why.
  const job = state.kind === "reading" ? jobs.find((j) => j.id === state.job) : undefined;
  const succeeded = job?.state === "succeeded";
  useEffect(() => {
    if (succeeded) return ask();
  }, [succeeded, ask]);
  const ended = jobEnd(job);
  const shownState: CuesState = ended ?? state;

  function again() {
    setState({ kind: "asking" });
    setCancelError(null);
    ask();
  }

  function cancel() {
    if (state.kind !== "reading") return;
    setCancelError(null);
    void commands
      .cancelJob(state.job)
      .then((result) => result.status === "error" && setCancelError(result.error.message))
      .catch((e: unknown) => setCancelError(`Cancelling was not sent: ${String(e)}`));
  }

  const cues = shownState.kind === "ready" ? shownState.cues : null;
  const shown = useMemo(() => filterCues(cues ?? [], filter), [cues, filter]);
  const slow = useDelayed(shownState.kind === "asking");

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[42rem] max-h-[85vh] w-[52rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Cues</DialogTitle>
          <DialogDescription>
            {trackLabel(track)} of <span className="font-mono text-2xs select-text">{fileName}</span>
            {cues !== null && ` · ${cues.length} cues`}
          </DialogDescription>
          {cues !== null && (
            <input
              type="search"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter by text, time or number…"
              aria-label="Filter the cues"
              className="h-8 rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
            />
          )}
        </div>
        {shownState.kind === "failed" ? (
          <div className="flex flex-1 flex-col items-start gap-3">
            <p role="alert" className="flex items-start gap-2 text-sm text-destructive">
              <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" aria-hidden />
              <span className="select-text">{shownState.message}</span>
            </p>
            {shownState.again && (
              <Button variant="outline" size="sm" onClick={again}>
                <RotateCcw aria-hidden />
                Read again
              </Button>
            )}
          </div>
        ) : shownState.kind === "reading" ? (
          <div className="flex flex-1 flex-col items-start gap-3">
            <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground">
              <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
              {job?.message ?? "Waiting to read the whole file for the subtitle…"}
            </p>
            <Button variant="outline" size="sm" onClick={cancel}>
              <X aria-hidden />
              Cancel
            </Button>
            {cancelError !== null && (
              <p role="alert" className="text-xs text-destructive select-text">
                {cancelError}
              </p>
            )}
          </div>
        ) : cues === null ? (
          // Fills the space the table will take while asking.
          <div className="flex-1">
            {slow && (
              <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
                <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
                Reading the cues…
              </p>
            )}
          </div>
        ) : cues.length === 0 ? (
          <p className="flex flex-1 items-center justify-center text-sm text-muted-foreground">The track has no cues.</p>
        ) : (
          <div className="min-h-0 flex-1 overflow-auto rounded-md border">
            <table className="w-full table-fixed text-xs">
              <colgroup>
                <col className="w-14" />
                <col className="w-28" />
                <col />
              </colgroup>
              <thead>
                <tr>
                  <th className={HEAD}>#</th>
                  <th className={HEAD}>Time</th>
                  <th className={HEAD}>Text</th>
                </tr>
              </thead>
              <tbody>
                {shown.map((cue) => (
                  <tr key={cue.index} className="border-b align-top hover:bg-muted/50">
                    <td className="px-2 py-1.5 tabular-nums text-muted-foreground">{cue.index}</td>
                    <td className="px-2 py-1.5 font-mono text-2xs whitespace-nowrap">{cue.start}</td>
                    <td className="px-2 py-1.5 break-words whitespace-pre-wrap select-text">{cue.text}</td>
                  </tr>
                ))}
                {shown.length === 0 && (
                  <tr>
                    <td colSpan={3} className="px-3 py-6 text-center text-sm text-muted-foreground">
                      No cue matches the filter.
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
