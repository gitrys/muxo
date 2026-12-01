import { useEffect, useState } from "react";
import { messageOf, unwrap, type Outcome } from "@/lib/backend";

/**
 * A value the backend keeps, as the window shows and changes it (ta_06 B3): read once, then
 * saved through commands that answer with what was kept. `what` names it in messages ("The
 * exclusions" → "The exclusions could not be read: …"). `read` must keep its identity across
 * renders (a command of the bindings does).
 */
export function useBackendValue<T>(read: () => Promise<Outcome<T>>, what: string) {
  const [value, setValue] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    unwrap(read, `${what} could not be read`)
      .then((data) => {
        if (active) setValue(data);
      })
      .catch((e: unknown) => {
        if (active) setError(messageOf(e));
      });
    return () => {
      active = false;
    };
  }, [read, what]);

  /**
   * Writes and takes the answer into the value with `apply`. Resolves to true when the backend
   * took it; else the message is in `error`.
   */
  async function update<R>(
    write: () => Promise<Outcome<R>>,
    apply: (data: R, current: T | null) => T | null,
    failed = `${what} could not be saved`,
  ): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      const data = await unwrap(write, failed);
      setValue((current) => apply(data, current));
      return true;
    } catch (e: unknown) {
      setError(messageOf(e));
      return false;
    } finally {
      setBusy(false);
    }
  }

  /** Writes a value the backend answers with as kept (trimmed, checked). */
  function save(write: () => Promise<Outcome<T>>): Promise<boolean> {
    return update(write, (data) => data);
  }

  /** Runs an action that changes no value, e.g. opening a folder. */
  async function act(action: () => Promise<Outcome<unknown>>, failed: string): Promise<void> {
    setError(null);
    try {
      await unwrap(action, failed);
    } catch (e: unknown) {
      setError(messageOf(e));
    }
  }

  /** Takes a value the backend sent with another answer, e.g. the list after a setup. */
  const replace = (data: T) => setValue(data);

  /**
   * Reads the value again, e.g. when a part that stays loaded is shown again and the value may have
   * changed elsewhere (Settings). The value shown stays until the answer, so nothing flickers.
   */
  function reload(): void {
    unwrap(read, `${what} could not be read`)
      .then((data) => {
        setValue(data);
        setError(null);
      })
      .catch((e: unknown) => setError(messageOf(e)));
  }

  return { value, error, busy, save, update, act, replace, reload };
}
