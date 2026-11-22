import type { Job_Serialize, LibraryFile_Serialize, RemuxStarted, Remuxed_Serialize } from "@/bindings";

/** Job kind of the remux (core: remux::JOB_KIND); the subject is the file's path. */
export const REMUX_KIND = "remux-file";

/** The newest remux job of each file, by path (the backend sends jobs newest first). */
export function latestRemuxJobs(jobs: Job_Serialize[]): Map<string, Job_Serialize> {
  const latest = new Map<string, Job_Serialize>();
  for (const job of jobs) {
    if (job.kind === REMUX_KIND && job.subject !== null && !latest.has(job.subject)) {
      latest.set(job.subject, job);
    }
  }
  return latest;
}

/** Where a file stands with its remux (D27). */
export type FileRemux =
  | { kind: "waiting"; job: Job_Serialize }
  | { kind: "running"; job: Job_Serialize }
  | { kind: "failed"; job: Job_Serialize }
  | { kind: "done"; remuxed: Remuxed_Serialize }
  | null;

/**
 * A queued or running job wins; then the record of a finished remux; then a failed or
 * interrupted last try. A cancelled try, or a failure followed by a change by hand (the file is
 * neither done nor in remux then), shows nothing.
 */
export function remuxOf(file: LibraryFile_Serialize, job: Job_Serialize | undefined): FileRemux {
  if (job?.state === "queued") return { kind: "waiting", job };
  if (job?.state === "running") return { kind: "running", job };
  if (file.remuxed !== null) return { kind: "done", remuxed: file.remuxed };
  if (job !== undefined && (job.state === "failed" || job.state === "interrupted")) {
    return { kind: "failed", job };
  }
  return null;
}

/** True while the file waits for or is in a remux: its tracks are locked then. */
export function isRemuxing(remux: FileRemux): boolean {
  return remux !== null && (remux.kind === "waiting" || remux.kind === "running");
}

/** The remux jobs that run now as one batch: since the oldest queued or running one was added. */
export type RemuxBatch = {
  /** Jobs of the batch that ended (succeeded, failed, cancelled). */
  ended: number;
  total: number;
  /** 0 to 1: ended jobs plus the share of the running one. */
  progress: number;
  running: Job_Serialize | undefined;
  /** Ids of the queued and running jobs, for "Cancel all". */
  active: number[];
};

export function remuxBatch(jobs: Job_Serialize[]): RemuxBatch | null {
  const remuxes = jobs.filter((job) => job.kind === REMUX_KIND);
  const active = remuxes.filter((job) => job.state === "queued" || job.state === "running");
  if (active.length === 0) return null;
  const since = Math.min(...active.map((job) => job.createdAt ?? 0));
  const batch = remuxes.filter((job) => (job.createdAt ?? 0) >= since);
  const running = active.find((job) => job.state === "running");
  const ended = batch.length - active.length;
  return {
    ended,
    total: batch.length,
    progress: (ended + (running?.progress ?? 0)) / batch.length,
    running,
    active: active.map((job) => job.id),
  };
}

/** One sentence about what starting the remux did. */
export function describeRemuxStarted(result: RemuxStarted): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Remuxing ${result.queued} ${result.queued === 1 ? "file" : "files"}.`);
  }
  if (result.skipped.length > 0) {
    const list = result.skipped.map((s) => `${s.name} (${s.reason})`).join("; ");
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file is ready to remux." : parts.join(" ");
}

/** True if the file is remuxed and not in a remux again: it counts as done (Inventar 1.4). */
export function isDone(file: LibraryFile_Serialize, job: Job_Serialize | undefined): boolean {
  return remuxOf(file, job)?.kind === "done";
}

/** True if a kept audio or subtitle track of the file has no language (Inventar 6.6). */
export function needsReview(file: LibraryFile_Serialize): boolean {
  return file.status.status === "ready" && file.status.proposal.unknownLanguages.length > 0;
}
