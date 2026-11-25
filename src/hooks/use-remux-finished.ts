import { useEffect, useRef } from "react";
import type { Job_Serialize, LibraryFile_Serialize, RemuxBatch_Serialize } from "@/bindings";
import { describeRemuxFinished } from "@/lib/remux-jobs";
import { showToast } from "@/lib/toasts";

/**
 * Tells when a remux batch ended (ta_01): its files leave the list (done ones are hidden), so a
 * message says what was written where, with "Open folder". Only for batches seen running in this
 * session, so a start does not repeat old ones.
 */
export function useRemuxFinished(
  jobs: Job_Serialize[],
  /** The running remux batch as the backend counts it (D83). */
  batch: RemuxBatch_Serialize | null,
  files: LibraryFile_Serialize[],
  outputDir: string | null,
  onOpen: () => void,
) {
  const running = useRef<number[] | null>(null);
  useEffect(() => {
    if (batch !== null) {
      running.current = batch.ids;
      return;
    }
    const ids = running.current;
    if (ids === null) return;
    running.current = null;
    const ended = jobs.filter((job) => ids.includes(job.id));
    if (ended.length === 0) return;
    const finished = describeRemuxFinished(ended, files, outputDir);
    showToast(
      finished.text,
      finished.warning ? "warning" : "info",
      finished.wrote && outputDir !== null ? { label: "Open folder", run: onOpen } : undefined,
    );
  }, [jobs, batch, files, outputDir, onOpen]);
}
