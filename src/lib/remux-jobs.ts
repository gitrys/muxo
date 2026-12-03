import type { Job_Serialize, LibraryFile_Serialize, QuickEditBlocker, RemuxStarted } from "@/bindings";

/** What an ended remux batch did, for the message at its end (ta_01). */
export type RemuxFinished = {
  text: string;
  /**
   * A file failed, was written with warnings or differs from the plan (D131): the message stays
   * until closed.
   */
  warning: boolean;
  /** At least one file was written, so "Open folder" leads to it. */
  wrote: boolean;
};

function nameOf(path: string, files: LibraryFile_Serialize[]): string {
  return files.find((f) => f.path === path)?.name ?? path.split(/[\\/]/).pop() ?? path;
}

/**
 * One message for the ended jobs of a remux batch: how many files were written and where, which
 * failed (with the reason), which differ from the plan (D131), which have warnings, how many were
 * cancelled.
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
  const remuxedOf = (job: Job_Serialize) => files.find((f) => f.path === subject(job))?.remuxed ?? null;
  const differing = succeeded.filter((job) => (remuxedOf(job)?.differences.length ?? 0) > 0);
  const warned = succeeded.filter((job) => (remuxedOf(job)?.warnings ?? null) !== null);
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
  if (differing.length > 0) {
    parts.push(`Differs from the plan: ${differing.map((job) => nameOf(subject(job), files)).join(", ")}.`);
  }
  if (warned.length > 0) {
    parts.push(`With warnings: ${warned.map((job) => nameOf(subject(job), files)).join(", ")}.`);
  }
  if (cancelled.length > 0) parts.push(`Cancelled: ${cancelled.length}.`);
  return {
    text: parts.join(" "),
    warning: failed.length > 0 || differing.length > 0 || warned.length > 0,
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

/** Why Quick-Edit cannot write the proposal, for the button's explanation. */
export const QUICK_EDIT_BLOCKER_TEXT: Record<QuickEditBlocker, string> = {
  external: "Subtitle files are added, which needs a remux.",
  removed: "Tracks are removed, which needs a remux.",
  moved: "Tracks are reordered, which needs a remux.",
  nothing: "Nothing to change: the file already has these values.",
};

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

/**
 * What the remux button at the bottom takes (D125, D126): the selected files, a shown series or
 * season, or all ready files ("all" while one file is open, which has its own Remux, ta_01).
 */
export type RemuxScope = "selected" | "season" | "series" | "all" | "ready";

/** The words on the remux button at the bottom. */
export function remuxButtonText(count: number, scope: RemuxScope): string {
  if (count === 0) return "Nothing to remux";
  switch (scope) {
    case "selected":
      return `Remux ${count} selected`;
    case "season":
      return `Remux ${count} in season`;
    case "series":
      return `Remux ${count} in series`;
    case "all":
      return `Remux all ${count} ready`;
    case "ready":
      return `Remux ${count} ready`;
  }
}
