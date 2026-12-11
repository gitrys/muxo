import type { Job_Serialize } from "@/bindings";
import { isActiveJob } from "@/lib/subtitle-batch";

/** Whether a job waits or runs. */
export function anyActive(jobs: readonly Job_Serialize[]): boolean {
  return jobs.some(isActiveJob);
}

/**
 * Whether the jobs just ended (W10, D210): before, one waited or ran; now none does. Null before:
 * the first snapshot, which ends nothing.
 */
export function jobsEnded(before: boolean | null, jobs: readonly Job_Serialize[]): boolean {
  return before === true && !anyActive(jobs);
}
