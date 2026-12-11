import type { Job_Serialize } from "@/bindings";
import { isActiveJob } from "@/lib/subtitle-batch";

/** Whether a job waits or runs. */
export function anyActive(jobs: readonly Job_Serialize[]): boolean {
  return jobs.some(isActiveJob);
}

/** The ids of the jobs that wait or run. */
export function activeIds(jobs: readonly Job_Serialize[]): Set<number> {
  return new Set(jobs.filter(isActiveJob).map((j) => j.id));
}

/**
 * Whether the jobs just ended (W10, D210): before, one waited or ran; now none does. Null before:
 * the first snapshot, which ends nothing.
 */
export function jobsEnded(before: boolean | null, jobs: readonly Job_Serialize[]): boolean {
  return before === true && !anyActive(jobs);
}

/**
 * The text of the desktop notification (D213): how the jobs that were waiting or running ended.
 * `seen` are the ids active at some point of this run.
 */
export function endText(seen: ReadonlySet<number>, jobs: readonly Job_Serialize[]): { title: string; body: string } {
  const ended = jobs.filter((j) => seen.has(j.id));
  const failed = ended.filter((j) => j.state === "failed" || j.state === "interrupted").length;
  const cancelled = ended.filter((j) => j.state === "cancelled").length;
  const done = ended.length - failed - cancelled;
  const parts = [
    `${done} ${done === 1 ? "job" : "jobs"} done`,
    ...(failed > 0 ? [`${failed} failed`] : []),
    ...(cancelled > 0 ? [`${cancelled} cancelled`] : []),
  ];
  return {
    title: failed > 0 ? "Muxo: jobs ended, some failed" : "Muxo: all jobs are done",
    body: `${parts.join(", ")}.`,
  };
}
