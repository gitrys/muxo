import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize, type SileroStatus_Serialize } from "@/bindings";

/**
 * Syncing an added subtitle to an audio track (D68): which audio tracks the dialog offers, which
 * it starts with, and what the window says once the job ends.
 */

export type AudioChoice = { id: number; label: string; kept: boolean };

/** The file's own audio tracks, kept ones first in the proposed order, then the removed ones. */
export function audioChoices(file: LibraryFile_Serialize): AudioChoice[] {
  if (file.status.status !== "ready") return [];
  const { tracks, proposal } = file.status;
  const audio = tracks.filter((t) => t.kind === "audio" && t.external === null);
  const place = (id: number) => audio.findIndex((t) => t.id === id) + 1;
  const ordered = [
    ...proposal.tracks.filter((p) => p.keep),
    ...proposal.tracks.filter((p) => !p.keep),
  ].filter((p) => audio.some((t) => t.id === p.id));
  return ordered.map((p) => {
    const track = audio.find((t) => t.id === p.id);
    const language = (p.language.value ?? track?.language ?? "und").toUpperCase();
    const details = [language, p.codec, p.channels].filter((part) => part !== null && part !== "").join(" · ");
    return { id: p.id, label: `Audio track ${place(p.id)} · ${details}${p.keep ? "" : " (removed)"}`, kept: p.keep };
  });
}

/** The track the dialog starts with: the first kept audio track (the proposal puts the original first). */
export function defaultAudio(choices: AudioChoice[]): number | null {
  return (choices.find((c) => c.kept) ?? choices[0])?.id ?? null;
}

/** True if the job's sync ran but its result was refused, so the subtitle stayed as it was (D82). */
export function syncRefused(job: Job_Serialize): boolean {
  return job.outcome?.kind === "syncEnded" && !job.outcome.applied;
}

export function isActiveSync(job: Job_Serialize): boolean {
  return job.kind === JOB_KINDS.subtitleSync && (job.state === "queued" || job.state === "running");
}

/** The message once a sync ended; `applied` when the copy was replaced (then "Play" makes sense). */
export function describeSyncEnded(job: Job_Serialize): { text: string; applied: boolean; warning: boolean } | null {
  switch (job.state) {
    case "succeeded": {
      const text = job.message ?? "Synced.";
      const refused = syncRefused(job);
      return { text, applied: !refused, warning: refused };
    }
    case "failed":
      return { text: `${job.title} failed: ${job.error ?? job.message ?? "unknown error"}`, applied: false, warning: true };
    case "cancelled":
      return { text: `${job.title}: cancelled`, applied: false, warning: true };
    case "interrupted":
      return { text: `${job.title}: interrupted when Muxo closed`, applied: false, warning: true };
    default:
      return null;
  }
}

/** The newest job that sets up silero (D70), if any (the backend sends jobs newest first). */
export function latestSileroJob(jobs: Job_Serialize[]): Job_Serialize | undefined {
  return jobs.find((job) => job.kind === JOB_KINDS.sileroInstall);
}

/**
 * The line under the silero switch (D70): what is happening, or what the state is. `retry` when
 * it is on but not set up (never tried, or the last try failed), so a button can try again.
 */
export function describeSilero(
  status: SileroStatus_Serialize,
  job: Job_Serialize | undefined,
): { text: string | null; warning: boolean; retry: boolean } {
  if (job !== undefined && (job.state === "queued" || job.state === "running")) {
    const percent = job.progress === null ? "" : ` ${Math.round(job.progress * 100)} %`;
    const text = job.state === "queued" ? "Waiting…" : `${job.message ?? "Setting up…"}${percent}`;
    return { text, warning: false, retry: false };
  }
  if (!status.enabled) {
    if (status.installed) return { text: "Off. PyTorch and silero stay in Muxo's Python.", warning: false, retry: false };
    return { text: status.unavailable, warning: false, retry: false };
  }
  if (status.installed) return { text: "Ready: choose “silero” under ffsubsync: Speech detection.", warning: false, retry: false };
  if (status.unavailable !== null) return { text: status.unavailable, warning: true, retry: false };
  if (job?.state === "failed") return { text: `Setting up failed: ${job.error ?? "unknown error"}`, warning: true, retry: true };
  if (job?.state === "cancelled" || job?.state === "interrupted") return { text: "Setting up was stopped.", warning: true, retry: true };
  return { text: "Not set up yet.", warning: true, retry: true };
}
