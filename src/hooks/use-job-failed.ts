import { useEffect, useRef } from "react";
import type { Job_Serialize, LibraryFile_Serialize } from "@/bindings";
import { activeJobIds, newFailures } from "@/lib/activity-center";
import { showToast } from "@/lib/toasts";

/**
 * A toast for each job that fails while the window watches (D193 addendum): the center never
 * opens by itself, so a failure would otherwise only show as a counter. Its card in "Needs you"
 * stays; successes have no toast.
 */
export function useJobFailed(
  jobs: Job_Serialize[],
  files: LibraryFile_Serialize[],
  onRetry: (id: number) => void,
) {
  const active = useRef<Set<number>>(new Set());
  useEffect(() => {
    for (const entry of newFailures(active.current, jobs, files)) {
      const retry = entry.actions.find((action) => action.kind === "retry");
      showToast(
        `${entry.title} failed: ${entry.detail}`,
        "warning",
        retry?.kind === "retry" ? { label: "Retry", run: () => onRetry(retry.job) } : undefined,
      );
    }
    active.current = activeJobIds(jobs);
  }, [jobs, files, onRetry]);
}
