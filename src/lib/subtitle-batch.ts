import { JOB_KINDS, type Job_Serialize, type LibraryFile_Serialize, type LooseRow_Serialize } from "@/bindings";
import { MOVIES_SECTION, groupFiles } from "@/lib/file-groups";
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
 * The rows of the Subtitles tab among `members` (tracks of a bulk editor row): the added
 * subtitles of it, by row key in its order (UI audit P8). `rows`: the keys the tab lists.
 */
export function addedKeys(members: readonly { path: string; track: { id: number } }[], rows: ReadonlySet<string>): string[] {
  return members.map((m) => rowKey(m.path, m.track.id)).filter((key) => rows.has(key));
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

/** The section of the subtitles without a video (D116), after the movies and series (UI audit P9). */
export const NO_VIDEO_SECTION = "no-video";

export type RowSeason = { id: string; season: number; rows: BatchRow[] };
export type RowSeries = { id: string; name: string; count: number; seasons: RowSeason[] };

/**
 * The rows grouped like Main's file list (UI audit P9): movies, then series in seasons and
 * episodes (`groupFiles`, same section ids), then the subtitles without a video. The subtitles of
 * one video stay together in track order.
 */
export type RowGroups = { movies: BatchRow[]; series: RowSeries[]; loose: BatchRow[] };

export function groupRows(rows: BatchRow[], files: LibraryFile_Serialize[]): RowGroups {
  const byPath = new Map<string, BatchRow[]>();
  const loose: BatchRow[] = [];
  for (const row of rows) {
    if (row.videoName === null) {
      loose.push(row);
      continue;
    }
    const list = byPath.get(row.path);
    if (list) list.push(row);
    else byPath.set(row.path, [row]);
  }
  const groups = groupFiles(files.filter((f) => byPath.has(f.path)));
  const rowsOf = (videos: LibraryFile_Serialize[]) => videos.flatMap((f) => byPath.get(f.path) ?? []);
  return {
    movies: rowsOf(groups.movies),
    series: groups.series.map((show) => {
      const seasons = show.seasons.map((s) => ({ id: s.id, season: s.season, rows: rowsOf(s.files) }));
      return { id: show.id, name: show.name, count: seasons.reduce((sum, s) => sum + s.rows.length, 0), seasons };
    }),
    loose,
  };
}

/**
 * The rows in screen order; with `collapsed`, only those shown (Shift ranges and the column boxes
 * act on these, as Ctrl+A in Main). Without it all rows, for "‹ n of m ›" in the editor.
 */
export function rowsInOrder(groups: RowGroups, collapsed: ReadonlySet<string> = new Set()): BatchRow[] {
  const order: BatchRow[] = [];
  if (!collapsed.has(MOVIES_SECTION)) order.push(...groups.movies);
  for (const show of groups.series) {
    if (collapsed.has(show.id)) continue;
    for (const season of show.seasons) if (!collapsed.has(season.id)) order.push(...season.rows);
  }
  if (!collapsed.has(NO_VIDEO_SECTION)) order.push(...groups.loose);
  return order;
}

/**
 * `collapsed` with the sections that hold the rows `keys` opened, so rows chosen from elsewhere
 * (Bulk edit, the editor) are in sight; the same set when they are open already.
 */
export function revealedRows(collapsed: ReadonlySet<string>, groups: RowGroups, keys: readonly string[]): ReadonlySet<string> {
  const wanted = new Set(keys);
  const has = (rows: BatchRow[]) => rows.some((r) => wanted.has(r.key));
  const holding = [
    ...(has(groups.movies) ? [MOVIES_SECTION] : []),
    ...groups.series.flatMap((show) => show.seasons.filter((s) => has(s.rows)).flatMap((s) => [show.id, s.id])),
    ...(has(groups.loose) ? [NO_VIDEO_SECTION] : []),
  ];
  if (!holding.some((id) => collapsed.has(id))) return collapsed;
  const next = new Set(collapsed);
  for (const id of holding) next.delete(id);
  return next;
}

/** What the user ticked for a row; `audio` null: the default audio track of the video. */
export type RowIntent = { hi: boolean; sync: boolean; audio: number | null };

export const NO_INTENT: RowIntent = { hi: false, sync: false, audio: null };

/**
 * The audio track a sync of the row's subtitle uses: the chosen one, else the backend's default
 * for that subtitle (D68, D85, D120).
 */
export function rowAudio(file: LibraryFile_Serialize | undefined, trackId: number, intent: RowIntent): number | null {
  if (intent.audio !== null) return intent.audio;
  return file?.facts.subtitles.find((s) => s.track === trackId)?.syncAudio ?? null;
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

/**
 * The selected keys that are rows now. A row leaves the list when it is removed or while its video
 * is analysed again; its key stays selected (it may come back), but it no longer counts, so the
 * footer and "Process" never speak of rows that are not there.
 */
export function listedSelection(rows: BatchRow[], selected: ReadonlySet<string>): ReadonlySet<string> {
  if (selected.size === 0) return selected;
  const listed = rows.filter((row) => selected.has(row.key)).map((row) => row.key);
  return listed.length === selected.size ? selected : new Set(listed);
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

/**
 * The rows a right-click on the row `key` acts on (D117): the selection, in row order, when the row
 * is part of one of two or more rows, else just that row. The selection stays as it is: it also
 * decides what "Process" works on.
 */
export function menuTargets(rows: BatchRow[], selected: ReadonlySet<string>, key: string): BatchRow[] {
  if (selected.size > 1 && selected.has(key)) return rows.filter((row) => selected.has(row.key));
  return rows.filter((row) => row.key === key);
}

const BUSY = "Wait for the running sync or processing, or cancel it.";
const LOCKED = "The video waits for or is in a remux, Quick-Edit or audio merge.";

/** Why "Restore original" (D103) cannot run on the row now; null when it can. */
export function restoreBlocked(row: BatchRow, job: Job_Serialize | undefined, locked: boolean): string | null {
  return job !== undefined && isActiveJob(job) ? BUSY : locked ? LOCKED : row.restoreBlocked;
}

/** The row's newest job when "Retry" can run it again, else null. */
export function retryableJob(job: Job_Serialize | undefined): Job_Serialize | null {
  return job !== undefined && ["failed", "cancelled", "interrupted"].includes(job.state) ? job : null;
}

/** The row can be removed: nothing of it waits or runs, and its video is not in a remux. */
export function removable(job: Job_Serialize | undefined, locked: boolean): boolean {
  return !(job !== undefined && isActiveJob(job)) && !locked;
}

/** Why an added subtitle cannot be removed while a sync or HI removal of it waits or runs. */
export const SUBTITLE_BUSY = "Being synced or processed: wait for it or cancel it first";

/**
 * Why the added subtitle `trackId` of `path` cannot be removed in Main now (DS B5, D68 addendum),
 * from the newest job of each subtitle ([`latestJobs`]); null when it can. The backend refuses the
 * same, a subtitle added again would get the old one's ID and copy.
 */
export function removeBlocked(
  latest: ReadonlyMap<string, Job_Serialize>,
  path: string,
  trackId: number,
): string | null {
  return removable(latest.get(rowKey(path, trackId)), false) ? null : SUBTITLE_BUSY;
}

/** A subtitle of the tab for an action on one or several at once (D117). */
export type SubtitleRef = { path: string; trackId: number; name: string; withoutVideo: boolean };

export function subtitleRef(row: BatchRow): SubtitleRef {
  return { path: row.path, trackId: row.trackId, name: row.fileName, withoutVideo: row.videoName === null };
}

/** What the menu of several rows (D117) can do, each with the rows or jobs it applies to. */
export type MultiMenu = { restore: BatchRow[]; retry: number[]; remove: BatchRow[] };

export function multiMenu(
  targets: BatchRow[],
  latest: ReadonlyMap<string, Job_Serialize>,
  isLocked: (path: string) => boolean,
): MultiMenu {
  const jobOf = (row: BatchRow) => latest.get(row.key);
  return {
    restore: targets.filter((row) => restoreBlocked(row, jobOf(row), isLocked(row.path)) === null),
    retry: targets.flatMap((row) => {
      const job = retryableJob(jobOf(row));
      return job === null ? [] : [job.id];
    }),
    remove: targets.filter((row) => removable(jobOf(row), isLocked(row.path))),
  };
}

/** The title and text of the question before removing `rows` from the tab (D116, D117). */
export function removeQuestion(rows: Pick<BatchRow, "fileName" | "videoName">[]): { title: string; description: string } {
  const loose = rows.filter((row) => row.videoName === null).length;
  const first = rows[0];
  if (rows.length === 1 && first !== undefined) {
    return {
      title: `Remove ${first.fileName}?`,
      description:
        first.videoName === null
          ? "It leaves the list. Muxo's copy goes, with any HI removal done on it; your own file and a result saved next to it stay as they are."
          : `It is no longer added to ${first.videoName}. Muxo's copy goes, with any HI removal or sync done on it; your own file stays as it is.`,
    };
  }
  return {
    title: `Remove ${rows.length} subtitles?`,
    description:
      loose === rows.length
        ? "They leave the list. Muxo's copies go, with any HI removal done on them; your own files and results saved next to them stay as they are."
        : loose === 0
          ? "They are no longer added to their videos. Muxo's copies go, with any HI removal or sync done on them; your own files stay as they are."
          : "Those added to a video are no longer added to it, those without a video leave the list. Muxo's copies go, with any HI removal or sync done on them; your own files and results saved next to them stay as they are.",
  };
}

/**
 * The question before "Restore original" for several subtitles (D103, D118): only from the menu
 * of several rows, while Settings › Appearance › Ask before removing is on. One row restores at
 * once; so do the editor and Main.
 */
export function restoreQuestion(rows: Pick<BatchRow, "fileName">[]): { title: string; description: string } {
  const first = rows[0];
  if (rows.length === 1 && first !== undefined) {
    return {
      title: `Restore ${first.fileName}?`,
      description:
        "Muxo's copy goes back to the subtitle as it was added: HI removal, syncs and shifts done on it are undone. Your own file stays as it is.",
    };
  }
  return {
    title: `Restore ${rows.length} subtitles?`,
    description:
      "Muxo's copies go back to the subtitles as they were added: HI removal, syncs and shifts done on them are undone. Your own files stay as they are.",
  };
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
