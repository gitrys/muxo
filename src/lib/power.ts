import type { AfterJobs } from "@/bindings";

/** The choices of Settings › Power › "When all jobs are done" (D134), in their order. */
export const AFTER_JOBS_CHOICES: { value: AfterJobs; label: string }[] = [
  { value: "nothing", label: "Nothing" },
  { value: "shutDown", label: "Shut down" },
  { value: "hibernate", label: "Hibernate" },
  { value: "sleep", label: "Sleep" },
];

/** The action as a button, e.g. "Shut down now". */
export function afterJobsLabel(action: AfterJobs): string {
  return AFTER_JOBS_CHOICES.find((choice) => choice.value === action)?.label ?? action;
}

/** The countdown's title, e.g. "Shutting down in 42 s". */
export function countdownTitle(action: AfterJobs, seconds: number): string {
  const doing =
    action === "shutDown" ? "Shutting down" : action === "hibernate" ? "Hibernating" : "Going to sleep";
  return `${doing} in ${seconds} s`;
}

/** Whole seconds until `atMs`, rounded up, never below 0. */
export function secondsLeft(atMs: number, nowMs: number): number {
  return Math.max(0, Math.ceil((atMs - nowMs) / 1000));
}
