import { useState } from "react";
import type { WorkView_Serialize } from "@/bindings";
import { type LastWrite, trackLastWrite } from "@/lib/activity";

/**
 * The remux batch or Quick-Edits seen last in this session (D125), so the bottom bar keeps their
 * result once the backend no longer lists them. Worked out while rendering, not in an effect, so
 * the bar never shows "Nothing running" for a moment between the end and the result.
 */
export function useLastWrite(view: WorkView_Serialize): LastWrite | null {
  const [last, setLast] = useState<LastWrite | null>(null);
  const next = trackLastWrite(last, view);
  if (next !== last) setLast(next);
  return next;
}
