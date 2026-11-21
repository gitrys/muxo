import { useEffect, useState } from "react";
import { commands, events, type JobsSnapshot_Serialize } from "@/bindings";

/**
 * The jobs as the backend reports them (first the snapshot, then `JobsChanged`). `error` is set
 * when the job system could not start, e.g. because the database could not be opened.
 */
export function useJobs() {
  const [snapshot, setSnapshot] = useState<JobsSnapshot_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    events.jobsChanged
      .listen((event) => {
        if (active) setSnapshot(event.payload);
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Job updates from the backend are not received: ${String(e)}`);
      });

    commands
      .jobsSnapshot()
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setSnapshot(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
        if (active) setError(`The jobs could not be loaded: ${String(e)}`);
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return { snapshot, error };
}
