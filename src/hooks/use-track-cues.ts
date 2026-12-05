import { useCallback, useEffect, useState } from "react";
import { commands, type CueRow, type Job_Serialize } from "@/bindings";
import { useJobs } from "@/hooks/use-jobs";

/** Where reading a track's cues stands: asking, a job reading the track out, the cues, or why there are none. */
export type TrackCuesState =
  | { kind: "asking" }
  | { kind: "reading"; job: number; message: string | null }
  | { kind: "ready"; cues: CueRow[] }
  | { kind: "failed"; message: string; again: boolean };

type Asked =
  | { kind: "asking" }
  | { kind: "reading"; job: number }
  | { kind: "ready"; cues: CueRow[] }
  | { kind: "failed"; message: string; again: boolean };

/** Why the reading job `job` ended without cues, or null while it waits, runs or succeeded. */
function jobEnd(job: Job_Serialize | undefined): TrackCuesState | null {
  if (job?.state === "cancelled") return { kind: "failed", message: "Reading the cues was cancelled.", again: true };
  if (job?.state === "failed" || job?.state === "interrupted")
    return { kind: "failed", message: job.error ?? job.message ?? "Reading the cues stopped.", again: true };
  return null;
}

/**
 * The cues of subtitle track `trackId` of `path` (D97, D159): an added subtitle comes from Muxo's
 * copy at once; a track of the file is read out by a job (the whole file), which `cancel` stops.
 * The backend keeps what it read until the file changes or Muxo starts again. Another track
 * starts over from "asking".
 */
export function useTrackCues(path: string, trackId: number) {
  const [asked, setAsked] = useState<{ key: string; state: Asked }>({ key: "", state: { kind: "asking" } });
  const [cancelError, setCancelError] = useState<string | null>(null);
  const { jobs } = useJobs();
  const key = `${path}\n${trackId}`;

  // Sets the state only once the answer is there (not while an effect runs).
  const ask = useCallback(() => {
    let active = true;
    const answer = (state: Asked) => active && setAsked({ key, state });
    commands
      .readTrackCues(path, trackId)
      .then((result) => {
        if (result.status === "error") answer({ kind: "failed", message: result.error.message, again: false });
        else if (result.data.kind === "ready") answer({ kind: "ready", cues: result.data.cues });
        else answer({ kind: "reading", job: result.data.job });
      })
      .catch((e: unknown) => answer({ kind: "failed", message: `The cues could not be read: ${String(e)}`, again: true }));
    return () => {
      active = false;
    };
  }, [key, path, trackId]);

  useEffect(() => ask(), [ask]);

  const state: Asked = asked.key === key ? asked.state : { kind: "asking" };
  // The job, from the backend's job list. Done → ask again (now from the cache); ended otherwise → why.
  const job = state.kind === "reading" ? jobs.find((j) => j.id === state.job) : undefined;
  const succeeded = job?.state === "succeeded";
  useEffect(() => {
    if (succeeded) return ask();
  }, [succeeded, ask]);
  const shown: TrackCuesState =
    jobEnd(job) ?? (state.kind === "reading" ? { ...state, message: job?.message ?? null } : state);

  const again = () => {
    setAsked({ key, state: { kind: "asking" } });
    setCancelError(null);
    ask();
  };

  const cancel = () => {
    if (state.kind !== "reading") return;
    setCancelError(null);
    void commands
      .cancelJob(state.job)
      .then((result) => result.status === "error" && setCancelError(result.error.message))
      .catch((e: unknown) => setCancelError(`Cancelling was not sent: ${String(e)}`));
  };

  return { state: shown, again, cancel, cancelError };
}
