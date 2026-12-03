import { useEffect, useState } from "react";
import { commands, events, type PowerState_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";

/**
 * The PC's power while jobs run (D133): first the snapshot, then `PowerChanged`, and the intent
 * to switch "Keep the PC awake".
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

  async function setKeepAwake(on: boolean): Promise<void> {
    setBusy(true);
    setError(null);
    try {
      setState(await unwrap(() => commands.setKeepAwake(on), "“Keep the PC awake” could not be saved"));
    } catch (e: unknown) {
      setError(messageOf(e));
    } finally {
      setBusy(false);
    }
  }

  return { state, error, busy, setKeepAwake };
}
