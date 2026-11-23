import { useEffect, useState } from "react";
import { createNoticeSlot, type Notice } from "@/lib/toasts";

/**
 * Shows `notice` as a toast while it is given, closes it once it is `null` (D38). A notice the
 * user closed comes back only with a new key, e.g. the next failed job.
 */
export function useNotice(notice: Notice | null) {
  const [slot] = useState(createNoticeSlot);
  // Every render: the slot itself only acts when the notice or its key changes.
  useEffect(() => slot.update(notice));
  useEffect(() => () => slot.close(), [slot]);
}
