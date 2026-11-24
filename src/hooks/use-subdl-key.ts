import { useCallback, useEffect, useState } from "react";
import { commands, type KeyStatus_Serialize } from "@/bindings";

/**
 * The SubDL key from the window's side (D71): where it is (keyring, session, none), saving a new
 * one (the backend checks it with SubDL first) and removing it. The key itself never comes back
 * from the backend. `active`: read again each time it turns true (the tab, after a change in
 * Settings).
 */
export function useSubdlKey(active = true) {
  const [status, setStatus] = useState<KeyStatus_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!active) return;
    let current = true;
    commands
      .subdlStatus()
      .then((result) => {
        if (!current) return;
        if (result.status === "ok") setStatus(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        if (current) setError(`The SubDL key status could not be read: ${String(e)}`);
      });
    return () => {
      current = false;
    };
  }, [active]);

  /** Resolves to true when the key was taken. */
  const saveKey = useCallback(async (key: string): Promise<boolean> => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.setSubdlKey(key);
      if (result.status === "ok") {
        setStatus(result.data);
        return true;
      }
      setError(result.error.message);
      return false;
    } catch (e: unknown) {
      setError(`The SubDL key could not be saved: ${String(e)}`);
      return false;
    } finally {
      setBusy(false);
    }
  }, []);

  const removeKey = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const result = await commands.removeSubdlKey();
      if (result.status === "ok") setStatus(result.data);
      else setError(result.error.message);
    } catch (e: unknown) {
      setError(`The SubDL key could not be removed: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  }, []);

  return { status, error, busy, saveKey, removeKey };
}
