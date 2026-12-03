import { useEffect, useState } from "react";
import { type AfterJobs, commands, events, type PowerState_Serialize } from "@/bindings";
import { messageOf, type Outcome, unwrap } from "@/lib/backend";

/**
 * The PC's power around jobs (D133, D134): first the snapshot, then `PowerChanged`, and the
 * intents: switch "Keep the PC awake", choose the action after the jobs, cancel its countdown or
 * do it now.
 */
export function usePower() {
  const [state, setState] = useState<PowerState_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    // The snapshot must not replace a newer change that arrived before it.
    let changed = false;
    let unlisten: (() => void) | undefined;
    events.powerChanged
      .listen((event) => {
        if (!active) return;
        changed = true;
        setState(event.payload);
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Power updates are not received: ${String(e)}`);
      });
    unwrap(commands.powerState, "The power settings could not be read")
      .then((data) => {
        if (active && !changed) setState(data);
      })
      .catch((e: unknown) => {
        if (active) setError(messageOf(e));
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  async function send(call: () => Promise<Outcome<PowerState_Serialize>>, failed: string): Promise<void> {
    setBusy(true);
    setError(null);
    try {
      setState(await unwrap(call, failed));
    } catch (e: unknown) {
      setError(messageOf(e));
    } finally {
      setBusy(false);
    }
  }

  return {
    state,
    error,
    busy,
    setKeepAwake: (on: boolean) => send(() => commands.setKeepAwake(on), "“Keep the PC awake” could not be saved"),
    setAfterJobs: (action: AfterJobs) =>
      send(() => commands.setAfterJobs(action), "The action after the jobs could not be saved"),
    cancelAfterJobs: () => send(commands.cancelAfterJobs, "The countdown could not be cancelled"),
    afterJobsNow: () => send(commands.afterJobsNow, "The action after the jobs failed"),
  };
}
