import { isActiveSync } from "@/lib/subtitle-sync";
import { isActiveExtract } from "@/lib/subtitle-extract";
/**
 * What runs in the background and what stopped (D38): the bar at the bottom of Main shows what
 * runs, a toast tells what stopped. Derived from the jobs the backend sends, nothing kept here.
 */
import { JOB_KINDS, type Job_Serialize, type RemuxBatch_Serialize } from "@/bindings";
import type { Notice } from "@/lib/toasts";

/** The newest analysis job, if any (the backend sends jobs newest first). */
export function latestAnalysis(jobs: Job_Serialize[]): Job_Serialize | undefined {
  return jobs.find((job) => job.kind === JOB_KINDS.analysis);
}

/** The newest TMDB lookup, if any. */
export function latestTmdbLookup(jobs: Job_Serialize[]): Job_Serialize | undefined {
  return jobs.find((job) => job.kind === JOB_KINDS.tmdbLookup);
}

export function isActive(job: Job_Serialize | undefined): boolean {
  return job !== undefined && (job.state === "queued" || job.state === "running");
}

function isStopped(job: Job_Serialize): boolean {
  return job.state === "cancelled" || job.state === "failed" || job.state === "interrupted";
}

/** One running piece of work, as the bottom bar shows it. */
export type Activity = {
  key: "remux" | "analysis" | "tmdb" | "subtitles" | "sync" | "silero";
  /** "Remuxing 2 of 5 files", "Analysis", "TMDB lookup". */
  label: string;
  /** What it does now, e.g. "Analysed 120 of 451 files"; null when nothing more is known. */
  detail: string | null;
  /** 0 to 1; null when unknown. */
  progress: number | null;
  /** The jobs "Cancel" stops. */
  cancel: number[];
};

function waitingOr(job: Job_Serialize, fallback: string): string {
  return job.state === "queued" ? "Waiting…" : (job.message ?? fallback);
}

/** What runs now, in this order: remux, analysis, TMDB lookup, saving subtitles. */
export function activities(jobs: Job_Serialize[], batch: RemuxBatch_Serialize | null): Activity[] {
  const running: Activity[] = [];
  // The remux batch as the backend counts it (D83).
  if (batch !== null) {
    const current = Math.min(batch.ended + 1, batch.total);
    running.push({
      key: "remux",
      label: `Remuxing ${current} of ${batch.total} ${batch.total === 1 ? "file" : "files"}`,
      detail: batch.runningMessage ?? "Waiting…",
      progress: batch.progress,
      cancel: batch.active,
    });
  }
  const analysis = latestAnalysis(jobs);
  if (analysis !== undefined && isActive(analysis)) {
    running.push({
      key: "analysis",
      label: "Analysis",
      detail: waitingOr(analysis, "Starting…"),
      progress: analysis.progress,
      cancel: [analysis.id],
    });
  }
  const tmdb = latestTmdbLookup(jobs);
  if (tmdb !== undefined && isActive(tmdb)) {
    running.push({
      key: "tmdb",
      label: "TMDB lookup",
      detail: waitingOr(tmdb, "Starting…"),
      progress: tmdb.progress,
      cancel: [tmdb.id],
    });
  }
  // Subtitles saved as SRT (D65): one part for all of them.
  const extracts = jobs.filter(isActiveExtract);
  if (extracts.length > 0) {
    const current = extracts.find((job) => job.state === "running") ?? extracts[0];
    running.push({
      key: "subtitles",
      label: extracts.length === 1 ? "Saving a subtitle" : `Saving ${extracts.length} subtitles`,
      detail: current === undefined ? null : current.state === "queued" ? "Waiting…" : current.title,
      progress: null,
      cancel: extracts.map((job) => job.id),
    });
  }
  // Subtitles synced to the audio (D68): the one running, with the engine's progress.
  const syncs = jobs.filter(isActiveSync);
  if (syncs.length > 0) {
    const current = syncs.find((job) => job.state === "running") ?? syncs[0];
    running.push({
      key: "sync",
      label: syncs.length === 1 ? "Syncing a subtitle" : `Syncing ${syncs.length} subtitles`,
      detail: current === undefined ? null : waitingOr(current, current.title),
      progress: current?.progress ?? null,
      cancel: syncs.map((job) => job.id),
    });
  }
  // silero being set up for ffsubsync (D70): minutes of download, also after leaving the settings.
  const silero = jobs.find((job) => job.kind === JOB_KINDS.sileroInstall);
  if (silero !== undefined && isActive(silero)) {
    running.push({
      key: "silero",
      label: "Setting up silero",
      detail: waitingOr(silero, "Starting…"),
      progress: silero.progress,
      cancel: [silero.id],
    });
  }
  return running;
}

/** After an analysis that stopped with files left unanalysed: a notice with Retry. */
export function analysisStoppedNotice(
  jobs: Job_Serialize[],
  pending: number,
  onRetry: (id: number) => void,
): Notice | null {
  const job = latestAnalysis(jobs);
  if (job === undefined || !isStopped(job) || pending === 0) return null;
  const files = `${pending} ${pending === 1 ? "file is" : "files are"} not analysed`;
  return {
    key: `analysis-${job.id}-${job.state}`,
    text: job.state === "failed" && job.error ? `Analysis stopped: ${files}. ${job.error}` : `Analysis stopped: ${files}.`,
    tone: "warning",
    action: { label: "Retry", run: () => onRetry(job.id) },
  };
}

/** After a TMDB lookup that failed or was interrupted: a notice with Retry (D29). */
export function tmdbStoppedNotice(jobs: Job_Serialize[], onRetry: (id: number) => void): Notice | null {
  const job = latestTmdbLookup(jobs);
  if (job === undefined || (job.state !== "failed" && job.state !== "interrupted")) return null;
  const what = "TMDB lookup stopped; the remaining files keep the language from the file.";
  return {
    key: `tmdb-${job.id}-${job.state}`,
    text: job.error ? `${what} ${job.error}` : what,
    tone: "warning",
    action: { label: "Retry", run: () => onRetry(job.id) },
  };
}
