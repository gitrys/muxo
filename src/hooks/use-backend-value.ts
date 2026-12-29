import { useEffect, useRef, useState } from "react";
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
  // For `put`: the value the backend has, the newest change and the ones on their way.
  const kept = useRef<T | null>(null);
  const newest = useRef(0);
  const waiting = useRef(0);
  const queue = useRef<Promise<unknown>>(Promise.resolve());

  useEffect(() => {
    let active = true;
    unwrap(read, `${what} could not be read`)
      .then((data) => {
        if (!active) return;
        kept.current = data;
        setValue(data);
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
      // Applied here, not when React gets to it: the caller may read what `apply` found (D241).
      const next = apply(data, kept.current);
      kept.current = next;
      // A change by `put` still on its way stays shown.
      setValue(waiting.current === 0 ? next : (current) => apply(data, current));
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

  /**
   * Shows `next` at once and writes it after the changes before it, for controls that save on each
   * change: they stay usable (and keep the focus) while a save runs, and a change made meanwhile
   * builds on this one. A refusal shows what the backend has again, with the message in `error`.
   * Resolves to true when the backend took it.
   */
  function put(next: T, write: () => Promise<Outcome<T>>): Promise<boolean> {
    const turn = ++newest.current;
    waiting.current += 1;
    setValue(next);
    setBusy(true);
    const done = queue.current.then(async () => {
      setError(null);
      try {
        const data = await unwrap(write, `${what} could not be saved`);
        kept.current = data;
        if (turn === newest.current) setValue(data);
        return true;
      } catch (e: unknown) {
        setError(messageOf(e));
        if (turn === newest.current) setValue(kept.current);
        return false;
      } finally {
        waiting.current -= 1;
        if (waiting.current === 0) setBusy(false);
      }
    });
    queue.current = done;
    return done;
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
  const replace = (data: T) => {
    kept.current = data;
    setValue(data);
  };

  /**
   * Reads the value again, e.g. when a part that stays loaded is shown again and the value may have
   * changed elsewhere (Settings). The value shown stays until the answer, so nothing flickers.
   */
  function reload(): void {
    unwrap(read, `${what} could not be read`)
      .then((data) => {
        // A change on its way is newer than what was read.
        if (waiting.current > 0) return;
        kept.current = data;
        setValue(data);
        setError(null);
      })
      .catch((e: unknown) => setError(messageOf(e)));
  }

  return { value, error, busy, save, put, update, act, replace, reload };
}
