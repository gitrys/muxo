import { useCallback, useEffect, useState } from "react";
import { commands, events, type JobsSnapshot_Serialize, type ToolPackage } from "@/bindings";
import { inTurn, refusalOf, type Outcome } from "@/lib/backend";
import { followState } from "@/lib/follow-state";
import { showToast } from "@/lib/toasts";

const NOT_SENT = "The request could not be sent";

/**
 * The jobs as the backend reports them (first the snapshot, then `JobsChanged`), and the intents
 * the UI may send. `error` is set when the job system could not start (e.g. the database could not
 * be opened). A refusal shows where it was asked for (D168): `toolError` in the tools panel for the
 * last install or update, `retryError` in the Subtitles tab for the last "Retry" of several jobs; a
 * refused cancel or retry of one job is a toast, as it can come from any panel.
 */
export function useJobs() {
  const [snapshot, setSnapshot] = useState<JobsSnapshot_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [toolError, setToolError] = useState<string | null>(null);
  const [retryError, setRetryError] = useState<string | null>(null);

  useEffect(
    () =>
      followState((handler) => events.jobsChanged.listen(handler), () => commands.jobsSnapshot(), setSnapshot, {
        report: setError,
        notHeard: "Job updates from the backend are not received",
        notLoaded: "The jobs could not be loaded",
      }),
    [],
  );

  // The new state arrives with JobsChanged; here only a refusal needs to be shown.
  const sendTool = useCallback(async (call: () => Promise<Outcome<unknown>>) => {
    setToolError(null);
    setToolError(await refusalOf(call, NOT_SENT));
  }, []);
  const sendForJob = useCallback(async (call: () => Promise<Outcome<unknown>>) => {
    const refusal = await refusalOf(call, NOT_SENT);
    if (refusal !== null) showToast(refusal, "warning");
  }, []);

  const installTool = useCallback(
    (pkg: ToolPackage) => sendTool(() => commands.installTool(pkg)),
    [sendTool],
  );
  const updateTool = useCallback(
    (pkg: ToolPackage) => sendTool(() => commands.updateTool(pkg)),
    [sendTool],
  );
  const cancelJob = useCallback((id: number) => sendForJob(() => commands.cancelJob(id)), [sendForJob]);
  const retryJob = useCallback((id: number) => sendForJob(() => commands.retryJob(id)), [sendForJob]);
  /** Several jobs again, one after the other (D117); every refusal is named. */
  const retryJobs = useCallback(async (ids: number[]) => {
    setRetryError(null);
    const { failed } = await inTurn(ids, (id) => commands.retryJob(id), NOT_SENT);
    const first = failed[0];
    if (first === undefined) return;
    setRetryError(
      ids.length === 1
        ? first.message
        : `Retry failed for ${failed.length} of ${ids.length}: ${failed.map((f) => f.message).join("; ")}`,
    );
  }, []);

  return {
    jobs: snapshot?.jobs ?? [],
    /** Whether the first snapshot has come; before it, `jobs` is empty, not "no jobs". */
    loaded: snapshot !== null,
    error,
    toolError,
    retryError,
    installTool,
    updateTool,
    cancelJob,
    retryJob,
    retryJobs,
  };
}
