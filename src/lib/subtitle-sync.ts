import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize } from "@/bindings";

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

export function isActiveSync(job: Job_Serialize): boolean {
  return job.kind === JOB_KINDS.subtitleSync && (job.state === "queued" || job.state === "running");
}

/** The message once a sync ended; `applied` when the copy was replaced (then "Play" makes sense). */
export function describeSyncEnded(job: Job_Serialize): { text: string; applied: boolean; warning: boolean } | null {
  switch (job.state) {
    case "succeeded": {
      const text = job.message ?? "Synced.";
      const refused = text.startsWith("Not applied");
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
