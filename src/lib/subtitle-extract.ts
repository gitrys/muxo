import { JOB_KINDS, type Job_Serialize } from "@/bindings";

/**
 * Saving a subtitle track as SRT (D65): the jobs that run, and what the window says once one ends.
 * Which tracks can be saved the backend says (`facts.subtitles`, D85).
 */

export function isExtract(job: Job_Serialize): boolean {
  return job.kind === JOB_KINDS.subtitleExtract;
}

export function isActiveExtract(job: Job_Serialize): boolean {
  return isExtract(job) && (job.state === "queued" || job.state === "running");
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/**
 * The message once a job ended: the exported file, which can be shown in its folder (`reveal`),
 * or the subtitle added as a track, which is only Muxo's copy and has no folder of the user's
 * (D96); or why not; null while it runs.
 */
export function describeExtractEnded(
  job: Job_Serialize,
): { text: string; saved: boolean; reveal: boolean } | null {
  switch (job.state) {
    case "succeeded": {
      // The backend says whether it was added (D82).
      const outcome = job.outcome?.kind === "subtitleSaved" ? job.outcome : null;
      const file = outcome === null ? "the subtitle" : fileName(outcome.path);
      return outcome?.added
        ? { text: `Added ${file} as a track`, saved: true, reveal: false }
        : { text: `Exported ${file}`, saved: true, reveal: true };
    }
    case "failed":
      return { text: `${job.title} failed: ${job.error ?? job.message ?? "unknown error"}`, saved: false, reveal: false };
    case "cancelled":
      return { text: `${job.title}: cancelled`, saved: false, reveal: false };
    case "interrupted":
      return { text: `${job.title}: interrupted when Muxo closed`, saved: false, reveal: false };
    default:
      return null;
  }
}
