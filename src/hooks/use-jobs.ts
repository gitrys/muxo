import { useCallback, useEffect, useState } from "react";
import {
  commands,
  events,
  type AppError,
  type JobsSnapshot_Serialize,
  type ToolPackage,
} from "@/bindings";
import { inTurn } from "@/lib/backend";

type CommandResult = { status: "ok" } | { status: "error"; error: AppError };

/**
 * The jobs as the backend reports them (first the snapshot, then `JobsChanged`), and the intents
 * the UI may send. `error` is set when the job system could not start (e.g. the database could not
 * be opened); `actionError` when the last install, cancel or retry was refused.
 */
export function useJobs() {
  const [snapshot, setSnapshot] = useState<JobsSnapshot_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);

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

  // The new state arrives with JobsChanged; here only a refusal needs to be shown.
  const send = useCallback(async (call: () => Promise<CommandResult>) => {
    setActionError(null);
    try {
      const result = await call();
      if (result.status === "error") setActionError(result.error.message);
    } catch (e: unknown) {
      setActionError(`The request could not be sent: ${String(e)}`);
    }
  }, []);

  const installTool = useCallback(
    (pkg: ToolPackage) => send(() => commands.installTool(pkg)),
    [send],
  );
  const updateTool = useCallback(
    (pkg: ToolPackage) => send(() => commands.updateTool(pkg)),
    [send],
  );
  const cancelJob = useCallback((id: number) => send(() => commands.cancelJob(id)), [send]);
  const retryJob = useCallback((id: number) => send(() => commands.retryJob(id)), [send]);
  /** Several jobs again, one after the other (D117); every refusal is named. */
  const retryJobs = useCallback(async (ids: number[]) => {
    setActionError(null);
    const { failed } = await inTurn(ids, (id) => commands.retryJob(id), "The request could not be sent");
    const first = failed[0];
    if (first === undefined) return;
    setActionError(
      ids.length === 1
        ? first.message
        : `Retry failed for ${failed.length} of ${ids.length}: ${failed.map((f) => f.message).join("; ")}`,
    );
  }, []);

  return {
    jobs: snapshot?.jobs ?? [],
    error,
    actionError,
    installTool,
    updateTool,
    cancelJob,
    retryJob,
    retryJobs,
  };
}
