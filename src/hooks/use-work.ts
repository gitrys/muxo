import { useEffect, useMemo, useState } from "react";
import { commands, events, type WorkView_Serialize } from "@/bindings";
import { EMPTY_WORK_VIEW, workFrom, type Work } from "@/lib/work";

/**
 * Where the files stand with remux and Quick-Edit, as the backend decides it (D83): first the
 * current state, then `WorkChanged`. Nothing is worked out here.
 */
export function useWork(): Work & { error: string | null } {
  const [view, setView] = useState<WorkView_Serialize>(EMPTY_WORK_VIEW);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    // An event is newer than the first answer, so the answer must not replace it.
    let heard = false;
    let unlisten: (() => void) | undefined;

    events.workChanged
      .listen((event) => {
        if (!active) return;
        heard = true;
        setView(event.payload);
      })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Remux updates from the backend are not received: ${String(e)}`);
      });

    commands
      .workView()
      .then((result) => {
        if (!active || heard) return;
        if (result.status === "ok") setView(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => {
        // Rejects outside the Tauri window (e.g. plain `npm run dev` in a browser).
        if (active) setError(`The remux state could not be loaded: ${String(e)}`);
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return useMemo(() => ({ ...workFrom(view), error }), [view, error]);
}
