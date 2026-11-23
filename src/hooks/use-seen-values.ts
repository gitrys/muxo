import { useEffect, useRef, useState } from "react";
import { commands, events, type SeenValue } from "@/bindings";
import { messageOf, unwrap } from "@/lib/backend";
import { createRequestGate } from "@/lib/folder-sidebar";

/**
 * The channel counts and codecs seen in analysed files (D46), asked again whenever the file list
 * changes (an analysis ended, the list was forgotten); the newest answer wins.
 */
export function useSeenValues() {
  const [values, setValues] = useState<SeenValue[]>([]);
  const [error, setError] = useState<string | null>(null);
  const gate = useRef(createRequestGate());

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    const load = () => {
      const request = gate.current.next();
      unwrap(commands.seenTrackValues, "The values seen in analysed files could not be read")
        .then((seen) => {
          if (!active || !gate.current.isCurrent(request)) return;
          setValues(seen);
          setError(null);
        })
        .catch((e: unknown) => {
          if (active) setError(messageOf(e));
        });
    };
    events.libraryChanged
      .listen(() => load())
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch((e: unknown) => {
        if (active) setError(`Updates from the backend are not received: ${String(e)}`);
      });
    load();
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  /** Forgets every value seen; the list fills again with later analyses. */
  const forget = () => {
    unwrap(commands.forgetSeenTrackValues, "The values seen could not be forgotten")
      .then(() => setValues([]))
      .catch((e: unknown) => setError(messageOf(e)));
  };

  return { values, error, forget };
}
