import type { Outcome } from "@/lib/backend";

/** How a tauri-specta event is listened to; only the payload is used. */
export type Listen<T> = (handler: (event: { payload: T }) => void) => Promise<() => void>;

/** Where problems go, and what each kind of failure is called in front of its reason. */
export type FollowProblems = {
  report: (message: string) => void;
  /** E.g. "Updates from the backend are not received". */
  notHeard: string;
  /** E.g. "Backend not reachable". */
  notLoaded: string;
};

/**
 * Follows a state the backend owns (D168): its event, and the snapshot asked for at the start.
 * An event is newer than that snapshot, so a snapshot that answers after an event is dropped
 * (ta01 B6); without the event the snapshot applies. Returns what stops following, for the
 * cleanup of an effect: nothing applies after it.
 */
export function followState<T>(
  listen: Listen<T>,
  load: () => Promise<Outcome<T>>,
  apply: (state: T) => void,
  problems: FollowProblems,
): () => void {
  let active = true;
  let heard = false;
  let unlisten: (() => void) | undefined;

  listen((event) => {
    if (!active) return;
    heard = true;
    apply(event.payload);
  })
    .then((stop) => {
      if (active) unlisten = stop;
      else stop();
    })
    .catch((e: unknown) => {
      if (active) problems.report(`${problems.notHeard}: ${String(e)}`);
    });

  load()
    .then((result) => {
      if (!active || heard) return;
      if (result.status === "ok") apply(result.data);
      else problems.report(result.error.message);
    })
    .catch((e: unknown) => {
      // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
      if (active) problems.report(`${problems.notLoaded}: ${String(e)}`);
    });

  return () => {
    active = false;
    unlisten?.();
  };
}
