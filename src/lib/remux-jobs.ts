import {
  JOB_KINDS,
  type Job_Serialize,
  type LibraryFile_Serialize,
  type QuickEditBlocker,
  type RemuxStarted,
  type Remuxed_Serialize,
} from "@/bindings";
import { tmdbUncertain } from "./tmdb-match";

/** True for a Quick-Edit job, false for a remux. */
export function isQuickEdit(job: Job_Serialize): boolean {
  return job.kind === JOB_KINDS.quickEdit;
}

/**
 * The newest remux or Quick-Edit job of each file, by path (the backend sends jobs newest
 * first). The two exclude each other, so the newest one says where the file stands.
 */
export function latestRemuxJobs(jobs: Job_Serialize[]): Map<string, Job_Serialize> {
  const latest = new Map<string, Job_Serialize>();
  for (const job of jobs) {
    const writes = job.kind === JOB_KINDS.remux || job.kind === JOB_KINDS.quickEdit;
    if (writes && job.subject !== null && !latest.has(job.subject)) {
      latest.set(job.subject, job);
    }
  }
  return latest;
}

/** Where a file stands with its remux or Quick-Edit (D27, D28). */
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
  /** Ids of every job of the batch, to tell what it did once it ended (ta_01). */
  ids: number[];
};

export function remuxBatch(jobs: Job_Serialize[]): RemuxBatch | null {
  const remuxes = jobs.filter((job) => job.kind === JOB_KINDS.remux);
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
    ids: batch.map((job) => job.id),
  };
}

/** What an ended remux batch did, for the message at its end (ta_01). */
export type RemuxFinished = {
  text: string;
  /** A file failed or was written with warnings: the message stays until closed. */
  warning: boolean;
  /** At least one file was written, so "Open folder" leads to it. */
  wrote: boolean;
};

function nameOf(path: string, files: LibraryFile_Serialize[]): string {
  return files.find((f) => f.path === path)?.name ?? path.split(/[\\/]/).pop() ?? path;
}

/**
 * One message for the ended jobs of a remux batch: how many files were written and where, which
 * failed (with the reason), which have warnings, how many were cancelled.
 */
export function describeRemuxFinished(
  batch: Job_Serialize[],
  files: LibraryFile_Serialize[],
  outputDir: string | null,
): RemuxFinished {
  const subject = (job: Job_Serialize) => job.subject ?? "";
  const succeeded = batch.filter((job) => job.state === "succeeded");
  const failed = batch.filter((job) => job.state === "failed" || job.state === "interrupted");
  const cancelled = batch.filter((job) => job.state === "cancelled");
  const warned = succeeded.filter((job) => {
    const remuxed = files.find((f) => f.path === subject(job))?.remuxed;
    return remuxed !== null && remuxed !== undefined && remuxed.warnings !== null;
  });
  if (succeeded.length === 0 && failed.length === 0) {
    return { text: "Remux cancelled.", warning: false, wrote: false };
  }
  const where = outputDir === null ? "" : ` to ${outputDir}`;
  const count = (n: number) => `${n} ${n === 1 ? "file" : "files"}`;
  const parts = [
    succeeded.length === batch.length
      ? `Remuxed ${count(succeeded.length)}${where}.`
      : `Remuxed ${succeeded.length} of ${count(batch.length)}${where}.`,
  ];
  if (failed.length > 0) {
    const list = failed.map((job) => `${nameOf(subject(job), files)} (${job.error ?? "no reason given"})`);
    parts.push(`Failed: ${list.join("; ")}.`);
  }
  if (warned.length > 0) {
    parts.push(`With warnings: ${warned.map((job) => nameOf(subject(job), files)).join(", ")}.`);
  }
  if (cancelled.length > 0) parts.push(`Cancelled: ${cancelled.length}.`);
  return {
    text: parts.join(" "),
    warning: failed.length > 0 || warned.length > 0,
    wrote: succeeded.length > 0,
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

/**
 * True if the file is worth a look before the remux (ta_01): a kept audio or subtitle track has
 * no language (Inventar 6.6), or TMDB's match is uncertain (its original language decides the
 * proposal).
 */
export function needsReview(file: LibraryFile_Serialize): boolean {
  if (file.status.status !== "ready") return false;
  return file.status.proposal.unknownLanguages.length > 0 || tmdbUncertain(file);
}

/** One sentence about what starting Quick-Edit did. */
export function describeQuickEditStarted(result: RemuxStarted): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Editing ${result.queued} ${result.queued === 1 ? "file" : "files"} in place.`);
  }
  if (result.skipped.length > 0) {
    const list = result.skipped.map((s) => `${s.name} (${s.reason})`).join("; ");
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file can be edited in place." : parts.join(" ");
}

/** The files of a list Quick-Edit can write now: analysed, possible by the proposal, not busy. */
export function quickEditable(files: LibraryFile_Serialize[], jobs: Map<string, Job_Serialize>): LibraryFile_Serialize[] {
  return files.filter(
    (f) =>
      f.status.status === "ready" &&
      f.status.proposal.quickEdit.blocker === null &&
      !isRemuxing(remuxOf(f, jobs.get(f.path))),
  );
}

/** Why Quick-Edit cannot write the proposal, for the button's explanation. */
export const QUICK_EDIT_BLOCKER_TEXT: Record<QuickEditBlocker, string> = {
  external: "Subtitle files are added, which needs a remux.",
  removed: "Tracks are removed, which needs a remux.",
  moved: "Tracks are reordered, which needs a remux.",
  nothing: "Nothing to change: the file already has these values.",
};

/** How many remux or Quick-Edit jobs are queued or running: writing files (asked before a suspend, D51). */
export function writingJobs(jobs: Job_Serialize[]): number {
  return jobs.filter(
    (job) =>
      (job.kind === JOB_KINDS.remux || job.kind === JOB_KINDS.quickEdit) &&
      (job.state === "queued" || job.state === "running"),
  ).length;
}

/**
 * Where the dialog for the output folder starts (ta_01 point 7, #8): in the output folder chosen
 * so far, else in the folder of the file at hand; `undefined` leaves it to the system.
 */
export function outputDirDialogStart(outputDir: string | null, nearFile: string | null): string | undefined {
  if (outputDir !== null && outputDir !== "") return outputDir;
  if (nearFile === null) return undefined;
  const cut = Math.max(nearFile.lastIndexOf("/"), nearFile.lastIndexOf("\\"));
  if (cut <= 0) return undefined;
  // "C:\film.mkv" lies in "C:\", not in "C:".
  return nearFile.slice(0, cut).endsWith(":") ? nearFile.slice(0, cut + 1) : nearFile.slice(0, cut);
}
