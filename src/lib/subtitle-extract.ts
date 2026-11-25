import { JOB_KINDS, TEXT_SUBTITLE_CODECS, type Job_Serialize, type Track_Serialize } from "@/bindings";

/**
 * Saving a subtitle track as SRT (D65): which tracks can, the jobs that run, and what the window
 * says once one ends.
 */

/** Why the track cannot be saved as SRT, or null when it can (text subtitles only, D65). */
export function saveBlocked(track: Pick<Track_Serialize, "codec">): string | null {
  const text = TEXT_SUBTITLE_CODECS.some((codec) => codec.toLowerCase() === track.codec.toLowerCase());
  return text ? null : `${track.codec} is an image subtitle; it cannot become text`;
}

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
