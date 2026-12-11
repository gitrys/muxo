import { useEffect, useRef } from "react";
import type { Job_Serialize, LibraryFile_Serialize } from "@/bindings";
import { jobMarks, newFailures, type JobMarks } from "@/lib/activity-center";
import { showToast } from "@/lib/toasts";

/**
 * A toast for each job that fails while the window watches (D193 addendum): the center never
 * opens by itself, so a failure would otherwise only show as a counter. Its card in "Needs you"
 * stays; successes have no toast.
 */
export function useJobFailed(
  /** Null until the first snapshot has come. */
  jobs: Job_Serialize[] | null,
  files: LibraryFile_Serialize[],
  onRetry: (id: number) => void,
) {
  // Null until the first snapshot: failures from before the window opened get no toast.
  const seen = useRef<JobMarks | null>(null);
  useEffect(() => {
    if (jobs === null) return;
    const before = seen.current;
    seen.current = jobMarks(jobs);
    if (before === null) return;
    for (const entry of newFailures(before, jobs, files)) {
      const retry = entry.actions.find((action) => action.kind === "retry");
      showToast(
        `${entry.title} failed: ${entry.detail}`,
        "warning",
        retry?.kind === "retry" ? { label: "Retry", run: () => onRetry(retry.job) } : undefined,
      );
    }
  }, [jobs, files, onRetry]);
}
