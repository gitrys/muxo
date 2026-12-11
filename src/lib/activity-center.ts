/**
 * The activity center in the bottom bar (D193): what runs, what needs the user, what finished
 * today, and a strip with the state of tools, services and servers. Everything here is derived
 * from state the backend already sends (jobs, work view, file list, tools, keys, servers); nothing
 * is stored. An entry goes by itself once its reason is gone (retried, confirmed, found again).
 */
import {
  JOB_KINDS,
  type AppUpdate_Serialize,
  type Job_Serialize,
  type KeyState,
  type LibraryFile_Serialize,
  type OpenSubtitlesQuota_Serialize,
  type ServerState,
  type ToolUpdate_Serialize,
  type ToolsStatus_Serialize,
  type WorkView_Serialize,
} from "@/bindings";
import { describeExtractEnded } from "@/lib/subtitle-extract";
import { describeSyncEnded, syncRefused } from "@/lib/subtitle-sync";

/** How an entry looks: its dot, pill and text colour. */
export type CenterTone = "running" | "queued" | "failed" | "warning" | "info" | "done";

/** A button on an entry; the words are the component's. */
export type CenterAction =
  | { kind: "cancel"; job: number }
  | { kind: "retry"; job: number }
  | { kind: "copy"; text: string }
  /** Takes the stored TMDB match of these files as right (D185). */
  | { kind: "confirmMatch"; paths: string[] }
  /** Shows the file in Main, with the track framed when one is given. */
  | { kind: "showFile"; path: string; trackId: number | null }
  | { kind: "showTools" }
  | { kind: "showSubtitles" }
  | { kind: "openOutput" }
  /** Shows a subtitle exported as SRT in its folder (D65). */
  | { kind: "revealSaved"; job: number }
  /** Plays a synced subtitle against the audio it was synced to (D100); only for syncs started in this window. */
  | { kind: "playSync"; job: number }
  | { kind: "releasePage" };

export type CenterEntry = {
  /** Tells one occurrence from the next: a dismissed entry comes back only with a new key. */
  key: string;
  /** The short word in the pill, e.g. "Job failed". */
  tag: string | null;
  tone: CenterTone;
  title: string;
  detail: string | null;
  /** Milliseconds since 1970; null when it has no time. */
  atMs: number | null;
  /** 0 to 1 while a job runs; null when unknown or not running. */
  progress: number | null;
  actions: CenterAction[];
};

const KIND_LABEL: Record<string, string> = {
  [JOB_KINDS.analysis]: "Analysis",
  [JOB_KINDS.audioAlign]: "Audio alignment",
  [JOB_KINDS.audioMerge]: "Audio track",
  [JOB_KINDS.quickEdit]: "Edit in place",
  [JOB_KINDS.remux]: "Remux",
  [JOB_KINDS.sileroInstall]: "silero setup",
  [JOB_KINDS.subtitleExtract]: "Subtitle export",
  [JOB_KINDS.subtitleProcess]: "Subtitle processing",
  [JOB_KINDS.subtitleSync]: "Subtitle sync",
  [JOB_KINDS.tmdbLookup]: "TMDB lookup",
  [JOB_KINDS.toolInstall]: "Tool install",
};

function kindLabel(job: Job_Serialize): string {
  return KIND_LABEL[job.kind] ?? "Job";
}

function baseName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function nameOf(path: string, files: Pick<LibraryFile_Serialize, "path" | "name">[]): string {
  return files.find((f) => f.path === path)?.name ?? baseName(path);
}

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

function isActive(job: Job_Serialize): boolean {
  return job.state === "queued" || job.state === "running";
}

/**
 * Running and waiting jobs, running ones first, each with its Cancel. A running Quick-Edit has no
 * Cancel: stopping mkvpropedit while it writes could damage the file (D28).
 */
export function runningEntries(jobs: Job_Serialize[]): CenterEntry[] {
  const active = jobs.filter(isActive);
  const ordered = [...active.filter((j) => j.state === "running"), ...active.filter((j) => j.state === "queued")];
  return ordered.map((job) => {
    const running = job.state === "running";
    const cancellable = !(running && job.kind === JOB_KINDS.quickEdit);
    return {
      key: `run-${job.id}`,
      tag: null,
      tone: running ? "running" : "queued",
      title: job.title,
      detail: `${kindLabel(job)} · ${running ? (job.message ?? "running") : "waiting"}`,
      atMs: job.updatedAt,
      progress: running ? job.progress : null,
      actions: cancellable ? [{ kind: "cancel", job: job.id }] : [],
    };
  });
}

/** Analysis and TMDB lookups report through the work view's "stopped" entries instead (D29, D38). */
const STOPPED_BY_VIEW: readonly string[] = [JOB_KINDS.analysis, JOB_KINDS.tmdbLookup];

/**
 * Failed and interrupted jobs that are still the newest of their kind and subject: a retry, a new
 * job on the same file or a success makes them go.
 */
function failedJobEntries(jobs: Job_Serialize[], files: LibraryFile_Serialize[]): CenterEntry[] {
  const seen = new Set<string>();
  const entries: CenterEntry[] = [];
  // The backend sends jobs newest first, so the first of each subject is its newest.
  for (const job of jobs) {
    const subject = `${job.kind}|${job.subject ?? `#${job.id}`}|${job.track ?? ""}`;
    if (seen.has(subject)) continue;
    seen.add(subject);
    if (job.state !== "failed" && job.state !== "interrupted") continue;
    if (STOPPED_BY_VIEW.includes(job.kind)) continue;
    entries.push(failedEntry(job, files));
  }
  return entries;
}

/** The "Needs you" card of a failed or interrupted job, with Retry. */
function failedEntry(job: Job_Serialize, files: LibraryFile_Serialize[]): CenterEntry {
  const interrupted = job.state === "interrupted";
  const error = interrupted ? "Muxo closed while it ran." : (job.error ?? job.message ?? "No reason given.");
  const name = job.subject !== null && /[\\/]/.test(job.subject) ? nameOf(job.subject, files) : null;
  return {
    key: `job-${job.id}-${job.state}-${job.attempts}`,
    tag: interrupted ? "Interrupted" : "Job failed",
    tone: "failed",
    title: job.title,
    detail: name !== null && !job.title.includes(name) ? `${name}: ${error}` : error,
    atMs: job.updatedAt,
    progress: null,
    actions: [{ kind: "retry", job: job.id }, ...(interrupted ? [] : [{ kind: "copy" as const, text: error }])],
  };
}

/**
 * Each job's state as last seen: state, attempt and time of the last change. Two snapshots with the
 * same mark for a job show the same step of it.
 */
export type JobMarks = ReadonlyMap<number, string>;

export function jobMarks(jobs: Job_Serialize[]): JobMarks {
  return new Map(jobs.map((job) => [job.id, `${job.state}:${job.attempts}:${job.updatedAt ?? ""}`]));
}

/**
 * Jobs that failed since the last snapshot (`before`): each also gets a toast (D193 addendum),
 * so a failure is noticed while the center stays closed. A job counts when it is new or its mark
 * changed, so a failure the last snapshot already showed is not repeated. Not only jobs seen
 * running: `JobsChanged` comes bundled (D203), so a job that fails within one interval may be
 * seen first as failed. The caller passes no marks for the first snapshot of a window, so a start
 * does not repeat old failures; analysis and TMDB lookups have their own notices.
 */
export function newFailures(
  before: JobMarks,
  jobs: Job_Serialize[],
  files: LibraryFile_Serialize[],
): CenterEntry[] {
  const now = jobMarks(jobs);
  return jobs
    .filter(
      (job) => job.state === "failed" && before.get(job.id) !== now.get(job.id) && !STOPPED_BY_VIEW.includes(job.kind),
    )
    .map((job) => failedEntry(job, files));
}

/** An analysis or TMDB lookup that stopped with work left, with Retry (D29, D38). */
function stoppedEntries(view: WorkView_Serialize, jobs: Job_Serialize[]): CenterEntry[] {
  const entries: CenterEntry[] = [];
  const at = (id: number) => jobs.find((j) => j.id === id)?.updatedAt ?? null;
  const analysis = view.analysisStopped;
  if (analysis !== null) {
    entries.push({
      key: `analysis-${analysis.job}-${analysis.state}`,
      tag: analysis.state === "failed" ? "Job failed" : "Stopped",
      tone: analysis.state === "failed" ? "failed" : "warning",
      title: "Analysis stopped",
      detail: `${plural(view.pending, "file is", "files are")} not analysed.${analysis.error ? ` ${analysis.error}` : ""}`,
      atMs: at(analysis.job),
      progress: null,
      actions: [{ kind: "retry", job: analysis.job }],
    });
  }
  const tmdb = view.tmdbStopped;
  if (tmdb !== null) {
    entries.push({
      key: `tmdb-${tmdb.job}-${tmdb.state}`,
      tag: tmdb.state === "failed" ? "Job failed" : "Stopped",
      tone: tmdb.state === "failed" ? "failed" : "warning",
      title: "TMDB lookup stopped",
      detail: `The remaining files keep the language from the file.${tmdb.error ? ` ${tmdb.error}` : ""}`,
      atMs: at(tmdb.job),
      progress: null,
      actions: [{ kind: "retry", job: tmdb.job }],
    });
  }
  return entries;
}

/** Uncertain TMDB matches (D29), one entry per film or series, confirmable at once (D185). */
function uncertainEntries(files: LibraryFile_Serialize[]): CenterEntry[] {
  const groups = new Map<string, { title: string; matchId: number; paths: string[] }>();
  for (const file of files) {
    if (!file.facts.tmdbUncertain) continue;
    const found = (file.series === null ? file.tmdb : file.seriesTmdb)?.found ?? null;
    const key = file.series === null ? file.path : `series:${file.series.key}`;
    const title =
      found === null
        ? (file.series?.name ?? file.name)
        : `${found.title}${found.year === null ? "" : ` (${found.year})`}`;
    const group = groups.get(key) ?? { title, matchId: found?.id ?? 0, paths: [] };
    group.paths.push(file.path);
    groups.set(key, group);
  }
  return [...groups.entries()].map(([key, group]) => ({
    key: `match-${key}-${group.matchId}`,
    tag: "Check match",
    tone: "warning",
    title: `TMDB match uncertain: ${group.title}`,
    detail: group.paths.length === 1 ? nameOf(group.paths[0], files) : `${group.paths.length} files`,
    atMs: null,
    progress: null,
    actions: [
      { kind: "confirmMatch", paths: group.paths },
      { kind: "showFile", path: group.paths[0], trackId: null },
    ],
  }));
}

/** Added subtitles whose copy is gone (D34): the remux is refused until they are back or removed. */
function missingSubtitleEntries(files: LibraryFile_Serialize[]): CenterEntry[] {
  return files.flatMap((file) => {
    if (file.status.status !== "ready") return [];
    const gone = file.status.tracks.filter((t) => t.external?.missing === true);
    if (gone.length === 0) return [];
    return [
      {
        key: `subs-${file.path}-${gone.map((t) => t.id).join(",")}`,
        tag: "Files gone",
        tone: "warning" as const,
        title: `${plural(gone.length, "added subtitle is", "added subtitles are")} missing`,
        detail: file.name,
        atMs: null,
        progress: null,
        actions: [{ kind: "showFile" as const, path: file.path, trackId: gone[0].id }],
      },
    ];
  });
}

/** Listed files that are no longer at their path (found at start), as one entry. */
function missingFileEntries(files: LibraryFile_Serialize[]): CenterEntry[] {
  const gone = files.filter((f) => f.status.status === "missing");
  if (gone.length === 0) return [];
  const names = gone.slice(0, 3).map((f) => f.name);
  return [
    {
      key: `files-${gone.map((f) => f.path).join("|")}`,
      tag: "Files gone",
      tone: "warning",
      title: `${plural(gone.length, "file is", "files are")} no longer found`,
      detail: `${names.join(", ")}${gone.length > names.length ? ", …" : ""}`,
      atMs: null,
      progress: null,
      actions: [{ kind: "showFile", path: gone[0].path, trackId: null }],
    },
  ];
}

/** From this share of the day's OpenSubtitles downloads used, the center says so. */
export const QUOTA_WARN_SHARE = 0.8;

/** The downloads used of the day, when OpenSubtitles said both numbers. */
function quotaUse(quota: OpenSubtitlesQuota_Serialize | null): { used: number; allowed: number } | null {
  if (quota === null || quota.allowed === null || quota.remaining === null || quota.allowed <= 0) return null;
  return { used: Math.max(0, quota.allowed - quota.remaining), allowed: quota.allowed };
}

function quotaEntries(quota: OpenSubtitlesQuota_Serialize | null): CenterEntry[] {
  const use = quotaUse(quota);
  if (use === null || use.used / use.allowed < QUOTA_WARN_SHARE) return [];
  return [
    {
      key: `quota-${quota?.resetAt ?? ""}-${use.used >= use.allowed ? "out" : "low"}`,
      tag: "Quota",
      tone: "warning",
      title: `OpenSubtitles: ${use.used} of ${use.allowed} downloads used today`,
      detail: quota?.resetAt ? `Resets ${quota.resetAt}` : null,
      atMs: null,
      progress: null,
      actions: [],
    },
  ];
}

function updateEntries(app: AppUpdate_Serialize | null, tools: ToolUpdate_Serialize[] | null, names: Map<string, string>): CenterEntry[] {
  const entries: CenterEntry[] = [];
  if (app !== null && app.newer && app.state.latest !== null) {
    entries.push({
      key: `app-${app.state.latest}`,
      tag: "Update",
      tone: "info",
      title: `Muxo ${app.state.latest} is available`,
      detail: `This is ${app.current}.`,
      atMs: null,
      progress: null,
      actions: [{ kind: "releasePage" }],
    });
  }
  const newer = (tools ?? []).filter((t) => t.newer);
  if (newer.length > 0) {
    const list = newer.map((t) => `${names.get(t.package) ?? t.package}${t.latest === null ? "" : ` ${t.latest}`}`);
    entries.push({
      key: `tools-${list.join(",")}`,
      tag: "Update",
      tone: "info",
      title: newer.length === 1 ? "A tool update is available" : `${newer.length} tool updates are available`,
      detail: list.join(", "),
      atMs: null,
      progress: null,
      actions: [{ kind: "showTools" }],
    });
  }
  return entries;
}

/** What the center reads, besides the jobs and the files. */
export type CenterState = {
  jobs: Job_Serialize[];
  view: WorkView_Serialize;
  files: LibraryFile_Serialize[];
  tools: ToolsStatus_Serialize | null;
  toolUpdates: ToolUpdate_Serialize[] | null;
  appUpdate: AppUpdate_Serialize | null;
  /** As OpenSubtitles said last; null before any answer. */
  quota: OpenSubtitlesQuota_Serialize | null;
};

function toolNames(tools: ToolsStatus_Serialize | null): Map<string, string> {
  return new Map((tools?.packages ?? []).map((p) => [p.package, p.displayName]));
}

/**
 * What needs the user, most pressing first: failed jobs, stopped lookups, then things to check
 * (uncertain matches, files gone, the quota), then updates. Entries whose key is in `dismissed`
 * are left out (D193: dismissed until Muxo restarts).
 */
export function needsYouEntries(state: CenterState, dismissed: ReadonlySet<string> = new Set()): CenterEntry[] {
  const all = [
    ...failedJobEntries(state.jobs, state.files),
    ...stoppedEntries(state.view, state.jobs),
    ...uncertainEntries(state.files),
    ...missingSubtitleEntries(state.files),
    ...missingFileEntries(state.files),
    ...quotaEntries(state.quota),
    ...updateEntries(state.appUpdate, state.toolUpdates, toolNames(state.tools)),
  ];
  return all.filter((entry) => !dismissed.has(entry.key));
}

/** Midnight of the local day of `nowMs`. */
export function startOfDay(nowMs: number): number {
  const day = new Date(nowMs);
  day.setHours(0, 0, 0, 0);
  return day.getTime();
}

/** One finished job in words: what it did, its tone and what can follow from it. */
function finishedEntry(job: Job_Serialize, files: LibraryFile_Serialize[]): CenterEntry {
  const base = { key: `done-${job.id}`, tag: null, atMs: job.updatedAt, progress: null };
  const name = job.subject === null ? null : nameOf(job.subject, files);
  switch (job.kind) {
    case JOB_KINDS.remux: {
      const remuxed = files.find((f) => f.path === job.subject)?.remuxed ?? null;
      const differs = (remuxed?.differences.length ?? 0) > 0;
      const warned = (remuxed?.warnings ?? null) !== null;
      return {
        ...base,
        tone: differs || warned ? "warning" : "done",
        title: `Remuxed ${name ?? "a file"}`,
        detail: differs ? "Differs from the plan" : warned ? "With mkvmerge warnings" : (remuxed?.output ?? null),
        actions: [{ kind: "openOutput" }],
      };
    }
    case JOB_KINDS.quickEdit:
      return { ...base, tone: "done", title: `Edited ${name ?? "a file"} in place`, detail: null, actions: [] };
    case JOB_KINDS.subtitleExtract: {
      const ended = describeExtractEnded(job);
      return {
        ...base,
        tone: "done",
        title: ended?.text ?? job.title,
        detail: kindLabel(job),
        actions: ended?.reveal ? [{ kind: "revealSaved", job: job.id }] : [],
      };
    }
    case JOB_KINDS.subtitleSync: {
      const ended = describeSyncEnded(job);
      return {
        ...base,
        tone: ended?.warning ? "warning" : "done",
        title: ended?.applied === false ? "Sync not applied" : "Sync applied",
        detail: ended?.text ?? null,
        actions: ended?.applied ? [{ kind: "playSync", job: job.id }] : [],
      };
    }
    case JOB_KINDS.subtitleProcess:
      return {
        ...base,
        tone: syncRefused(job) ? "warning" : "done",
        title: job.title,
        detail: job.message,
        actions: [{ kind: "showSubtitles" }],
      };
    default:
      return { ...base, tone: "done", title: job.title, detail: job.message, actions: [] };
  }
}

/**
 * The jobs that succeeded today, newest first. The backend keeps the newest 200 jobs, so on a
 * very busy day the oldest of them are gone ([`KEEP_JOBS`] in `core/src/jobs.rs`).
 */
export function finishedTodayEntries(jobs: Job_Serialize[], files: LibraryFile_Serialize[], nowMs: number): CenterEntry[] {
  const since = startOfDay(nowMs);
  return jobs
    .filter((job) => job.state === "succeeded" && (job.updatedAt ?? 0) >= since)
    .map((job) => finishedEntry(job, files));
}

/** One item of the system strip at the top of the open center. */
export type StripTone = "ok" | "warning" | "off" | "info" | "pending";
export type StripItem = { key: string; label: string; value: string; tone: StripTone };

/** Where each online service's key is; null while it was not read. */
export type ServiceKeys = {
  tmdb: KeyState | null;
  subdl: KeyState | null;
  opensubtitles: KeyState | null;
  subsource: KeyState | null;
  jimaku: KeyState | null;
};

function keyItem(key: string, label: string, state: KeyState | null): StripItem {
  if (state === null) return { key, label, value: "…", tone: "pending" };
  return state === "none"
    ? { key, label, value: "no key", tone: "off" }
    : { key, label, value: state === "session" ? "key for this session" : "ready", tone: "ok" };
}

/** The strip: tools, the online services with the OpenSubtitles quota, the servers, Muxo itself. */
export function systemStrip(
  state: Pick<CenterState, "tools" | "toolUpdates" | "appUpdate" | "quota">,
  keys: ServiceKeys,
  servers: { id: number; name: string; state: ServerState }[],
): StripItem[] {
  const items: StripItem[] = [];
  const { tools } = state;
  if (tools === null) {
    items.push({ key: "tools", label: "Tools", value: "checking…", tone: "pending" });
  } else {
    const missing = tools.packages.filter((p) => !p.ready && !p.optional).map((p) => p.displayName);
    const updates = (state.toolUpdates ?? []).filter((u) => u.newer).length;
    items.push(
      missing.length > 0
        ? { key: "tools", label: "Tools", value: `missing ${missing.join(", ")}`, tone: "warning" }
        : updates > 0
          ? { key: "tools", label: "Tools", value: plural(updates, "update", "updates"), tone: "info" }
          : { key: "tools", label: "Tools", value: "ready", tone: "ok" },
    );
  }
  items.push(keyItem("tmdb", "TMDB", keys.tmdb));
  items.push(keyItem("subdl", "SubDL", keys.subdl));
  const os = keyItem("opensubtitles", "OpenSubtitles", keys.opensubtitles);
  const use = quotaUse(state.quota);
  items.push(
    use === null || keys.opensubtitles === "none"
      ? os
      : {
          ...os,
          value: `${use.allowed - use.used} of ${use.allowed} downloads left`,
          tone: use.used / use.allowed >= QUOTA_WARN_SHARE ? "warning" : "ok",
        },
  );
  items.push(keyItem("subsource", "SubSource", keys.subsource));
  items.push(keyItem("jimaku", "Jimaku", keys.jimaku));
  for (const server of servers) {
    items.push({
      key: `server-${server.id}`,
      label: server.name,
      value: server.state,
      tone: server.state === "online" ? "ok" : server.state === "offline" ? "off" : "pending",
    });
  }
  const app = state.appUpdate;
  if (app !== null && app.newer && app.state.latest !== null) {
    items.push({ key: "muxo", label: "Muxo", value: `${app.state.latest} available`, tone: "info" });
  }
  return items;
}

/** The counters in the closed bar. */
export type CenterCounts = { active: number; needsYou: number; failed: number; doneToday: number };

export function centerCounts(running: CenterEntry[], needs: CenterEntry[], finished: CenterEntry[]): CenterCounts {
  return {
    active: running.length,
    needsYou: needs.length,
    failed: needs.filter((e) => e.tone === "failed").length,
    doneToday: finished.length,
  };
}
