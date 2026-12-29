import { useCallback, useEffect, useState } from "react";
import type { KeyStatus_Serialize } from "@/bindings";
import type { Outcome } from "@/lib/backend";

type Answer<T> = Promise<Outcome<T>>;

/** The commands of one service's key; module-level, so they keep their identity. */
export interface KeyCommands {
  /** The service in messages ("SubDL"). */
  name: string;
  status: () => Answer<KeyStatus_Serialize>;
  set: (key: string) => Answer<KeyStatus_Serialize>;
  remove: () => Answer<KeyStatus_Serialize>;
}

/** What reads a key's status again, one per part of the window that shows it. */
const readers = new Set<() => void>();

/**
 * Reads the status of every key and login shown again: the backend took some without this window
 * asking for each (those of a restored backup, D245).
 */
export function rereadKeys(): void {
  for (const read of readers) read();
}

/** Runs `read` when the keys may have changed elsewhere (`rereadKeys`). */
export function useKeysReread(read: () => void): void {
  useEffect(() => {
    readers.add(read);
    return () => void readers.delete(read);
  }, [read]);
}

/**
 * The key of an online service from the window's side (D71, D187): where it is (keyring,
 * session, none), saving a new one (the backend checks it with the service first) and removing
 * it. The key itself never comes back from the backend. `active`: read again each time it turns
 * true (the tab, after a change in Settings).
 */
export function useServiceKey(service: KeyCommands, active = true) {
  const [status, setStatus] = useState<KeyStatus_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const [turn, setTurn] = useState(0);
  useKeysReread(useCallback(() => setTurn((n) => n + 1), []));

  useEffect(() => {
    if (!active) return;
    let current = true;
    service
      .status()
      .then((result) => {
        if (!current) return;
        if (result.status === "ok") setStatus(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (current) setError(`The ${service.name} key status could not be read: ${String(e)}`);
      });
    return () => {
      current = false;
    };
  }, [active, service, turn]);

  /** Resolves to true when the key was taken. */
  const saveKey = useCallback(
    async (key: string): Promise<boolean> => {
      setBusy(true);
      setError(null);
      try {
        const result = await service.set(key);
        if (result.status === "ok") {
          setStatus(result.data);
          return true;
        }
        setError(result.error.message);
        return false;
      } catch (e: unknown) {
        setError(`The ${service.name} key could not be saved: ${String(e)}`);
        return false;
      } finally {
        setBusy(false);
      }
    },
    [service],
  );

  const removeKey = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const result = await service.remove();
      if (result.status === "ok") setStatus(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The ${service.name} key could not be removed: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, [service]);

  return { status, error, busy, saveKey, removeKey };
}
