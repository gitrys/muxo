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

/** The message once a job ended: the saved file, or why not; null while it runs. */
export function describeExtractEnded(job: Job_Serialize): { text: string; saved: boolean } | null {
  switch (job.state) {
    case "succeeded": {
      // Saved, and with "without HI" also added as a track (D66); the backend says which (D82).
      const outcome = job.outcome?.kind === "subtitleSaved" ? job.outcome : null;
      const file = outcome === null ? "the subtitle" : fileName(outcome.path);
      return { text: outcome?.added ? `Added ${file} as a track` : `Saved ${file}`, saved: true };
    }
    case "failed":
      return { text: `${job.title} failed: ${job.error ?? job.message ?? "unknown error"}`, saved: false };
    case "cancelled":
      return { text: `${job.title}: cancelled`, saved: false };
    case "interrupted":
      return { text: `${job.title}: interrupted when Muxo closed`, saved: false };
    default:
      return null;
  }
}
