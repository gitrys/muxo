import { useEffect, useState } from "react";

/**
 * True once `active` has stayed true for `ms`: a loading hint that only shows when the loading
 * takes noticeably long, so a quick load does not flash it.
 */
export function useDelayed(active: boolean, ms = 300): boolean {
  const [elapsed, setElapsed] = useState(false);
  useEffect(() => {
    if (!active) return;
    const timer = setTimeout(() => setElapsed(true), ms);
    return () => {
      clearTimeout(timer);
      setElapsed(false);
    };
  }, [active, ms]);
  return active && elapsed;
}
