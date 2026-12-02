import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize, type LooseRow_Serialize } from "@/bindings";
import { syncRefused } from "@/lib/subtitle-sync";

/**
 * The Subtitles tab (D74, issue #11 part 4a): one row per added subtitle of the file list (D34),
 * so the row is the track itself and nothing has to be kept in step with Main. What the user
 * ticks (remove HI, sync, the audio track, the selection) lives in the window; the subtitles and
 * what happened to them live in the backend (the file list and the jobs). Subtitles without a
 * video (D116) are rows too: their `path` is the user's file, they only remove HI.
 */

export type BatchRow = {
  /** Stable across renders: the video and the track. */
  key: string;
  /** The video the subtitle is added to; for a subtitle without a video its own file (D116). */
  path: string;
  /** null: a subtitle without a video (D116), which only removes HI. */
  videoName: string | null;
  trackId: number;
  /** The name of the user's subtitle file. */
  fileName: string;
  language: string | null;
  cues: number | null;
  /** An SRT file, as the backend says (D85): the cue list shows it. */
  srt: boolean;
  /** Muxo's copy is gone. */
  missing: boolean;
  /** Why HI removal and sync cannot work on it, as the backend says (D85); null when they can. */
  processBlocked: string | null;
  /** Why "Restore original" cannot put it back as added (D103); null when it can. */
  restoreBlocked: string | null;
  /** Where the result of a subtitle without a video was last saved (D116). */
  savedTo: string | null;
};

/** Why a subtitle without a video cannot be synced (D116); the backend says the same. */
export const NO_VIDEO_SYNC = "A sync needs a video: add the subtitle to a video for that.";

export function rowKey(path: string, trackId: number): string {
  return `${trackId}:${path}`;
}

/**
 * Every added subtitle of the analysed files, in the order of the file list, then the subtitles
 * without a video in the order they were added (D116).
 */
export function batchRows(files: LibraryFile_Serialize[], loose: LooseRow_Serialize[] = []): BatchRow[] {
  const rows: BatchRow[] = [];
  for (const file of files) {
    if (file.status.status !== "ready") continue;
    const checks = new Map(file.facts.subtitles.map((check) => [check.track, check]));
    for (const track of file.status.tracks) {
      const external = track.external;
      if (external === null || track.kind !== "subtitles") continue;
      const check = checks.get(track.id);
      rows.push({
        key: rowKey(file.path, track.id),
        path: file.path,
        videoName: file.name,
        trackId: track.id,
        fileName: external.fileName,
        language: track.language,
        cues: track.cues,
        srt: check?.srt ?? false,
        missing: external.missing,
        processBlocked: check?.processBlocked ?? null,
        restoreBlocked: check?.restoreBlocked ?? null,
        savedTo: null,
      });
    }
  }
  for (const row of loose) {
    const external = row.track.external;
    rows.push({
      key: rowKey(row.path, row.track.id),
      path: row.path,
      videoName: null,
      trackId: row.track.id,
      fileName: external?.fileName ?? row.path,
      language: row.track.language,
      cues: row.track.cues,
      srt: row.check.srt,
      missing: external?.missing ?? true,
      processBlocked: row.check.processBlocked,
      restoreBlocked: row.check.restoreBlocked,
      savedTo: row.savedTo,
    });
  }
  return rows;
}

/** What the user ticked for a row; `audio` null: the default audio track of the video. */
export type RowIntent = { hi: boolean; sync: boolean; audio: number | null };

export const NO_INTENT: RowIntent = { hi: false, sync: false, audio: null };

/** The audio track a sync of the row uses: the chosen one, else the backend's default (D68, D85). */
export function rowAudio(file: LibraryFile_Serialize | undefined, intent: RowIntent): number | null {
  if (intent.audio !== null) return intent.audio;
  return file?.facts.syncAudio ?? null;
}

/** Why the row cannot do what is ticked; null when it can. The reasons are the backend's (D85). */
export function blockedReason(row: BatchRow, intent: RowIntent, audio: number | null): string | null {
  if (row.processBlocked !== null) return row.processBlocked;
  if (intent.sync && row.videoName === null) return NO_VIDEO_SYNC;
  if (intent.sync && audio === null) return "The video has no audio track to sync to.";
  return null;
}

export type StatusTone = "muted" | "running" | "ok" | "warn" | "error";

export type RowStatus = {
  tone: StatusTone;
  text: string;
  /** 0 to 1 while running, when known. */
  progress: number | null;
  /** The job the status comes from; null when the row has none. */
  job: Job_Serialize | null;
};

const NO_STATUS: RowStatus = { tone: "muted", text: "—", progress: null, job: null };

function isSubtitleWork(job: Job_Serialize): boolean {
  return job.kind === JOB_KINDS.subtitleProcess || job.kind === JOB_KINDS.subtitleSync;
}

export function isActiveJob(job: Job_Serialize): boolean {
  return job.state === "queued" || job.state === "running";
}

/** The newest processing or sync job of each row (the jobs come newest first). */
export function latestJobs(jobs: Job_Serialize[]): Map<string, Job_Serialize> {
  const latest = new Map<string, Job_Serialize>();
  for (const job of jobs) {
    if (!isSubtitleWork(job) || job.subject === null || job.track === null) continue;
    const key = rowKey(job.subject, job.track);
    if (!latest.has(key)) latest.set(key, job);
  }
  return latest;
}

/** What the row's status column says, from its newest job. */
export function rowStatus(job: Job_Serialize | undefined): RowStatus {
  if (job === undefined) return NO_STATUS;
  switch (job.state) {
    case "queued":
      return { tone: "running", text: "Waiting…", progress: null, job };
    case "running":
      return { tone: "running", text: job.message ?? "Running…", progress: job.progress, job };
    case "succeeded": {
      const text = job.message ?? "Done.";
      return { tone: syncRefused(job) ? "warn" : "ok", text, progress: null, job };
    }
    case "failed":
      return { tone: "error", text: job.error ?? job.message ?? "Failed.", progress: null, job };
    case "cancelled":
      return { tone: "muted", text: job.message ?? "Cancelled.", progress: null, job };
    case "interrupted":
      return { tone: "warn", text: "Interrupted when Muxo closed.", progress: null, job };
  }
}

/** The rows "Process" works on: the selected ones, else all; only those with something ticked. */
export function processTargets(
  rows: BatchRow[],
  selected: ReadonlySet<string>,
  intentOf: (key: string) => RowIntent,
): BatchRow[] {
  const pool = selected.size > 0 ? rows.filter((row) => selected.has(row.key)) : rows;
  return pool.filter((row) => {
    const intent = intentOf(row.key);
    return intent.hi || intent.sync;
  });
}

/** The keys from `from` to `to` in row order (Shift+click on a checkbox column, as in the old app). */
export function keysBetween(rows: BatchRow[], from: string, to: string): string[] {
  const a = rows.findIndex((row) => row.key === from);
  const b = rows.findIndex((row) => row.key === to);
  if (a < 0 || b < 0) return [to];
  return rows.slice(Math.min(a, b), Math.max(a, b) + 1).map((row) => row.key);
}

/** The tabs of the editor of one subtitle (D108). */
export type EditorTab = "timing" | "hi";

/**
 * The row before (`step` −1) or after (+1) `key` for "‹ n of m ›" in the editor (D108); null at
 * either end or when `key` is no row any more.
 */
export function neighbour(rows: BatchRow[], key: string, step: 1 | -1): string | null {
  const at = rows.findIndex((row) => row.key === key);
  if (at < 0) return null;
  return rows[at + step]?.key ?? null;
}

/** A column header's box: all, none or some of the rows ticked. */
export function columnState(rows: BatchRow[], ticked: (key: string) => boolean): boolean | "indeterminate" {
  if (rows.length === 0) return false;
  const count = rows.filter((row) => ticked(row.key)).length;
  return count === 0 ? false : count === rows.length ? true : "indeterminate";
}

/** The dialog's choice for a subtitle kept without a video (D116); no path can be this. */
export const NO_VIDEO = "\u0000no-video";

/**
 * The subtitles per video for adding (D34), from the dialog's choice per subtitle (null: not
 * added; `NO_VIDEO`: kept without a video, see `withoutVideo`).
 */
export function groupByVideo(subtitles: string[], videos: (string | null)[]): { path: string; files: string[] }[] {
  const groups = new Map<string, string[]>();
  subtitles.forEach((subtitle, i) => {
    const video = videos[i] ?? null;
    if (video === null || video === NO_VIDEO) return;
    groups.set(video, [...(groups.get(video) ?? []), subtitle]);
  });
  return [...groups].map(([path, files]) => ({ path, files }));
}

/** The subtitles the dialog keeps without a video (D116). */
export function withoutVideo(subtitles: string[], videos: (string | null)[]): string[] {
  return subtitles.filter((_, i) => videos[i] === NO_VIDEO);
}

/** Only SRT subtitles can be kept without a video: the HI removal reads only SRT (D116). */
export function canGoWithoutVideo(path: string): boolean {
  return path.toLowerCase().endsWith(".srt");
}

/**
 * The message once a run of the tab has ended (all its jobs): how many were done, not applied
 * (a refused sync), failed or stopped; a warning when not all went through.
 */
export function processSummary(ended: Job_Serialize[]): { text: string; warning: boolean } {
  let done = 0;
  let notApplied = 0;
  let failed = 0;
  let stopped = 0;
  for (const job of ended) {
    if (job.state === "succeeded") {
      if (syncRefused(job)) notApplied++;
      else done++;
    } else if (job.state === "failed") failed++;
    else stopped++;
  }
  const parts = [
    done > 0 ? `${done} done` : null,
    notApplied > 0 ? `${notApplied} sync not applied` : null,
    failed > 0 ? `${failed} failed` : null,
    stopped > 0 ? `${stopped} stopped` : null,
  ].filter((part) => part !== null);
  const total = ended.length;
  return {
    text: `Subtitles processed (${total === 1 ? "1 subtitle" : `${total} subtitles`}): ${parts.join(" · ")}. Details in the Subtitles tab.`,
    warning: done < total,
  };
}

/** The counts in the footer. */
export function batchCounts(rows: BatchRow[], statusOf: (key: string) => RowStatus) {
  let processed = 0;
  let errors = 0;
  let active = 0;
  for (const row of rows) {
    const status = statusOf(row.key);
    if (status.job === null) continue;
    if (isActiveJob(status.job)) active++;
    else if (status.job.state === "succeeded") processed++;
    else if (status.job.state === "failed") errors++;
  }
  return { subtitles: rows.length, processed, errors, active };
}
