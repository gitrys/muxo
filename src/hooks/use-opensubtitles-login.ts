import { useCallback, useEffect, useState } from "react";
import { commands, type LoginStatus_Serialize } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { useKeysReread } from "./use-service-key";

/**
 * The optional OpenSubtitles account from the window's side (D187): where it is kept and its
 * name, logging in (the backend checks name and password with OpenSubtitles first) and
 * forgetting it. The password never comes back from the backend.
 */
export function useOpenSubtitlesLogin() {
  const [status, setStatus] = useState<LoginStatus_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const [turn, setTurn] = useState(0);
  useKeysReread(useCallback(() => setTurn((n) => n + 1), []));

  useEffect(() => {
    let current = true;
    unwrap(() => commands.opensubtitlesLoginStatus(), "The OpenSubtitles account could not be read")
      .then((data) => {
        if (current) setStatus(data);
      })
      .catch((e: unknown) => {
        if (current) setError(messageOf(e));
      });
    return () => {
      current = false;
    };
  }, [turn]);

  /** Resolves to true when OpenSubtitles took the account. */
  const logIn = useCallback(async (username: string, password: string): Promise<boolean> => {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(() => commands.setOpensubtitlesLogin(username, password), "The login failed"));
      return true;
    } catch (e: unknown) {
      setError(messageOf(e));
      return false;
    } finally {
      setBusy(false);
    }
  }, []);

  const logOut = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(() => commands.removeOpensubtitlesLogin(), "The account could not be removed"));
    } catch (e: unknown) {
      setError(messageOf(e));
    } finally {
      setBusy(false);
    }
  }, []);

  return { status, error, busy, logIn, logOut };
}
