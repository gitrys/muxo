/**
 * What runs in the background (D38): the bar at the bottom of the working tabs shows what runs
 * (D125 addendum); what stopped is in the activity center (D193, `activity-center.ts`) and, as it
 * failed, also a toast (D193 addendum). The backend says what that is (D83, D84); here only the
 * words are made.
 */
import type {
  Activity_Serialize,
  FileWork_Serialize,
  Job_Serialize,
  LibraryFile_Serialize,
  StoppedWork_Serialize,
  WorkView_Serialize,
} from "@/bindings";
import type { Notice } from "@/lib/toasts";

/** One running piece of work, as the bottom bar shows it. */
export type Activity = {
  key: Activity_Serialize["kind"];
  /** "Analysis", "TMDB lookup", "Syncing 2 subtitles". */
  label: string;
  /** What it does now, e.g. "Analysed 120 of 451 files"; null when nothing more is known. */
  detail: string | null;
  /** 0 to 1; null when unknown. */
  progress: number | null;
  /** The jobs "Cancel" stops. */
  cancel: number[];
};

function waitingOr(activity: Activity_Serialize, fallback: string): string {
  return activity.queued ? "Waiting…" : (activity.message ?? fallback);
}

function part(activity: Activity_Serialize): Activity {
  const { count, progress, cancel } = activity;
  switch (activity.kind) {
    case "analysis":
      return { key: "analysis", label: "Analysis", detail: waitingOr(activity, "Starting…"), progress, cancel };
    case "tmdb":
      return { key: "tmdb", label: "TMDB lookup", detail: waitingOr(activity, "Starting…"), progress, cancel };
    case "subtitles":
      return {
        key: "subtitles",
        label: count === 1 ? "Saving a subtitle" : `Saving ${count} subtitles`,
        detail: activity.queued ? "Waiting…" : activity.title,
        progress,
        cancel,
      };
    case "sync":
      return {
        key: "sync",
        label: count === 1 ? "Syncing a subtitle" : `Syncing ${count} subtitles`,
        detail: waitingOr(activity, activity.title),
        progress,
        cancel,
      };
    case "subtitleProcess":
      return {
        key: "subtitleProcess",
        label: count === 1 ? "Processing a subtitle" : `Processing ${count} subtitles`,
        detail: waitingOr(activity, activity.title),
        progress,
        cancel,
      };
    case "silero":
      return { key: "silero", label: "Setting up silero", detail: waitingOr(activity, "Starting…"), progress, cancel };
    case "audioAlign":
      return {
        key: "audioAlign",
        label: count === 1 ? "Lining up audio" : `Lining up ${count} audio tracks`,
        detail: waitingOr(activity, activity.title),
        progress,
        cancel,
      };
    case "audioMerge":
      return {
        key: "audioMerge",
        label: count === 1 ? "Adding audio" : `Adding ${count} audio tracks`,
        detail: waitingOr(activity, activity.title),
        progress,
        cancel,
      };
    case "audioSound":
      return {
        key: "audioSound",
        label: "Preparing audio to hear",
        detail: waitingOr(activity, activity.title),
        progress,
        cancel,
      };
  }
}

/**
 * The work running now besides remux and Quick-Edit, in the backend's order; the remux batch has
 * its own rows in the bottom bar ([`footerView`], D125).
 */
export function activities(view: WorkView_Serialize): Activity[] {
  return view.activities.map(part);
}

/** After an analysis that stopped with files left unanalysed: a notice with Retry. */
export function analysisStoppedNotice(view: WorkView_Serialize, onRetry: (id: number) => void): Notice | null {
  const stopped: StoppedWork_Serialize | null = view.analysisStopped;
  if (stopped === null) return null;
  const files = `${view.pending} ${view.pending === 1 ? "file is" : "files are"} not analysed`;
  return {
    key: `analysis-${stopped.job}-${stopped.state}`,
    text:
      stopped.state === "failed" && stopped.error
        ? `Analysis stopped: ${files}. ${stopped.error}`
        : `Analysis stopped: ${files}.`,
    tone: "warning",
    action: { label: "Retry", run: () => onRetry(stopped.job) },
  };
}

/** After a TMDB lookup that failed or was interrupted: a notice with Retry (D29). */
export function tmdbStoppedNotice(view: WorkView_Serialize, onRetry: (id: number) => void): Notice | null {
  const stopped = view.tmdbStopped;
  if (stopped === null) return null;
  const what = "TMDB lookup stopped; the remaining files keep the language from the file.";
  return {
    key: `tmdb-${stopped.job}-${stopped.state}`,
    text: stopped.error ? `${what} ${stopped.error}` : what,
    tone: "warning",
    action: { label: "Retry", run: () => onRetry(stopped.job) },
  };
}

/**
 * How a bar in the bottom bar looks: orange while it runs, green when done, amber when done but
 * the new file differs from the plan (D131), red on failure.
 */
export type FooterTone = "running" | "done" | "warning" | "failed" | "idle";

/** A small icon button at the end of a row in the bottom bar. */
export type FooterAction =
  | { kind: "cancel"; jobs: number[]; label: string }
  | { kind: "reveal"; path: string }
  | { kind: "copy"; text: string }
  | { kind: "retry"; job: number };

/** One of the two rows "Job" and "Batch" in the bottom bar (D125). */
export type FooterRow = {
  /** 0 to 1; null while it runs without a known share (the bar pulses). */
  value: number | null;
  tone: FooterTone;
  /** Shortened in the bar; the whole text is its tooltip. */
  text: string;
  actions: FooterAction[];
};

/** What the bottom bar shows on its left: the two rows and the other work running beside them. */
export type FooterView = {
  job: FooterRow;
  batch: FooterRow;
  /** Running work the rows do not show, behind "+N". */
  more: Activity[];
};

/**
 * The remux batch or the Quick-Edits seen last in this session (D125), so their result stays in
 * the bottom bar after they ended: the backend drops the batch once nothing waits or runs.
 * `active` says whether it still waited or ran at the last look.
 */
export type LastWrite = { kind: "remux" | "quickEdit"; ids: number[]; active: boolean };

/** A Quick-Edit that waits or runs. */
function activeQuickEdit(work: FileWork_Serialize): boolean {
  return (work.state === "waiting" || work.state === "running") && work.kind === "quickEdit";
}

function activeQuickEdits(view: WorkView_Serialize): number[] {
  return view.files.flatMap((file) =>
    (file.work.state === "waiting" || file.work.state === "running") && file.work.kind === "quickEdit"
      ? [file.work.job]
      : [],
  );
}

/**
 * The next `LastWrite` after a new view: a running batch replaces it; Quick-Edits started while
 * others still run join them; once nothing writes, the last one stays and is marked as ended.
 * Returns `prev` itself when nothing changed.
 */
export function trackLastWrite(prev: LastWrite | null, view: WorkView_Serialize): LastWrite | null {
  let next: LastWrite | null;
  if (view.batch !== null) {
    next = { kind: "remux", ids: view.batch.ids, active: true };
  } else {
    const quick = activeQuickEdits(view);
    if (quick.length > 0) {
      const ids =
        prev !== null && prev.kind === "quickEdit" && prev.active
          ? [...quick, ...prev.ids.filter((id) => !quick.includes(id))]
          : quick;
      next = { kind: "quickEdit", ids, active: true };
    } else {
      next = prev === null ? null : { ...prev, active: false };
    }
  }
  const same =
    next !== null &&
    prev !== null &&
    next.kind === prev.kind &&
    next.active === prev.active &&
    next.ids.length === prev.ids.length &&
    next.ids.every((id, i) => id === prev.ids[i]);
  return same || next === prev ? prev : next;
}

/** What the bottom bar needs of the listed files: the name, and where a remux wrote it. */
export type FileNames = Pick<LibraryFile_Serialize, "path" | "name" | "remuxed">[];

function fileName(path: string, files: FileNames): string {
  return files.find((f) => f.path === path)?.name ?? path.split(/[\\/]/).pop() ?? path;
}

/** How the remuxed file at `path` differs from the plan (D131); empty when it is as planned. */
function differencesOf(path: string, files: FileNames): string[] {
  return files.find((f) => f.path === path)?.remuxed?.differences ?? [];
}

const IDLE_ROW: FooterRow = { value: 0, tone: "idle", text: "", actions: [] };

function filesText(n: number): string {
  return `${n} ${n === 1 ? "file" : "files"}`;
}

/** The rows of a running remux batch: the file being written, and the whole batch. */
function remuxRows(
  view: WorkView_Serialize,
  batch: NonNullable<WorkView_Serialize["batch"]>,
  jobs: Job_Serialize[],
  files: FileNames,
): [FooterRow, FooterRow] {
  // The same view as the batch, so the file's share and the total never disagree.
  const running = view.files.find((file) => file.work.state === "running" && file.work.job === batch.running);
  const job: FooterRow =
    running === undefined || running.work.state !== "running"
      ? { value: 0, tone: "running", text: "Waiting…", actions: [] }
      : {
          value: running.work.progress,
          tone: "running",
          text: `Remuxing ${fileName(running.path, files)}`,
          actions: [{ kind: "cancel", jobs: [running.work.job], label: "Cancel this file" }],
        };
  const failed = jobs.filter(
    (j) => batch.ids.includes(j.id) && (j.state === "failed" || j.state === "interrupted"),
  ).length;
  const current = Math.min(batch.ended + 1, batch.total);
  return [
    job,
    {
      value: batch.progress,
      tone: "running",
      text: `${current} of ${filesText(batch.total)}${failed > 0 ? ` · ${failed} failed` : ""}`,
      actions: [{ kind: "cancel", jobs: batch.active, label: "Cancel all" }],
    },
  ];
}

/** The rows of Quick-Edits that wait or run; a running one has no Cancel (D28). */
function quickEditRows(view: WorkView_Serialize, files: FileNames): [FooterRow, FooterRow] {
  const active = view.files.filter((file) => activeQuickEdit(file.work));
  const running = active.find((file) => file.work.state === "running");
  const shown = running ?? active[0];
  const name = fileName(shown.path, files);
  const job: FooterRow =
    running !== undefined
      ? { value: null, tone: "running", text: `Editing ${name} in place`, actions: [] }
      : {
          value: 0,
          tone: "running",
          text: `Waiting to edit ${name} in place`,
          actions: shown.work.state === "waiting" ? [{ kind: "cancel", jobs: [shown.work.job], label: "Cancel this file" }] : [],
        };
  const batch: FooterRow =
    active.length > 1 ? { ...IDLE_ROW, text: `${filesText(active.length)} left` } : IDLE_ROW;
  return [job, batch];
}

/** The rows of other work (analysis, TMDB, subtitles, sync, silero): the backend knows no total. */
function activityRows(activity: Activity, raw: Activity_Serialize): [FooterRow, FooterRow] {
  const several = raw.count > 1;
  const job: FooterRow = {
    value: activity.progress,
    tone: "running",
    text: activity.detail === null ? activity.label : `${activity.label} · ${activity.detail}`,
    actions: [{ kind: "cancel", jobs: several ? [raw.job] : activity.cancel, label: `Cancel ${activity.label}` }],
  };
  const batch: FooterRow = several
    ? { ...IDLE_ROW, text: `${raw.count} jobs left`, actions: [{ kind: "cancel", jobs: activity.cancel, label: "Cancel all" }] }
    : IDLE_ROW;
  return [job, batch];
}

/** The rows after the last remux batch or Quick-Edits ended: their result, until new work starts. */
function resultRows(
  last: LastWrite,
  jobs: Job_Serialize[],
  files: FileNames,
): [FooterRow, FooterRow] | null {
  const ended = jobs.filter((job) => last.ids.includes(job.id));
  if (ended.length === 0) return null;
  const failed = ended.filter((job) => job.state === "failed" || job.state === "interrupted");
  const succeeded = ended.filter((job) => job.state === "succeeded");
  const cancelled = ended.filter((job) => job.state === "cancelled").length;
  const differing = succeeded.filter((job) => differencesOf(job.subject ?? "", files).length > 0);
  const newest = (list: Job_Serialize[]) =>
    list.reduce((a, b) => ((b.updatedAt ?? 0) > (a.updatedAt ?? 0) ? b : a));
  let job: FooterRow;
  if (failed.length > 0) {
    const shown = newest(failed);
    const name = fileName(shown.subject ?? "", files);
    const error = shown.error ?? "no reason given";
    const what = shown.state === "interrupted" ? "Interrupted" : "Failed";
    job = {
      value: shown.progress ?? 0,
      tone: "failed",
      text: `${what} · ${name}: ${error}`,
      actions: [
        { kind: "copy", text: error },
        { kind: "retry", job: shown.id },
      ],
    };
  } else if (differing.length > 0) {
    // Written, but not as planned (D131): the differences, whole in the tooltip and to copy.
    const shown = newest(differing);
    const path = shown.subject ?? "";
    const list = differencesOf(path, files);
    job = {
      value: 1,
      tone: "warning",
      text: `Differs from the plan · ${fileName(path, files)}: ${list.join(" ")}`,
      actions: [
        { kind: "copy", text: list.join("\n") },
        { kind: "reveal", path },
      ],
    };
  } else if (succeeded.length > 0) {
    const shown = newest(succeeded);
    const path = shown.subject ?? "";
    const name = fileName(path, files);
    const output = files.find((f) => f.path === path)?.remuxed?.output;
    const text =
      last.kind === "quickEdit"
        ? `Done · ${name} edited in place`
        : output === undefined
          ? `Done · ${name}`
          : `Done · ${name} → ${output}`;
    job = { value: 1, tone: "done", text, actions: [{ kind: "reveal", path }] };
  } else {
    job = { value: 0, tone: "idle", text: last.kind === "quickEdit" ? "Edit in place cancelled" : "Remux cancelled", actions: [] };
  }
  const parts = [`${succeeded.length} of ${filesText(ended.length)} done`];
  if (failed.length > 0) parts.push(`${failed.length} failed`);
  if (differing.length > 0) parts.push(`${differing.length} ${differing.length === 1 ? "differs" : "differ"} from the plan`);
  if (cancelled > 0) parts.push(`${cancelled} cancelled`);
  const batch: FooterRow = {
    value: succeeded.length + failed.length > 0 ? 1 : 0,
    tone:
      failed.length > 0 ? "failed" : differing.length > 0 ? "warning" : succeeded.length > 0 ? "done" : "idle",
    text: parts.join(" · "),
    actions: [],
  };
  return [job, batch];
}

/**
 * The left of the bottom bar (D125): one piece of work in two rows, "Job" for what runs now and
 * "Batch" for all of it. A remux batch comes first, then Quick-Edits, then the other work as the
 * backend lists it; the rest goes behind "+N". With nothing running, the result of the last
 * remux or Quick-Edit stays until new work starts.
 */
export function footerView(
  view: WorkView_Serialize,
  jobs: Job_Serialize[],
  files: FileNames,
  last: LastWrite | null,
): FooterView {
  const others = activities(view);
  if (view.batch !== null) {
    const [job, batch] = remuxRows(view, view.batch, jobs, files);
    return { job, batch, more: others };
  }
  if (activeQuickEdits(view).length > 0) {
    const [job, batch] = quickEditRows(view, files);
    return { job, batch, more: others };
  }
  if (others.length > 0) {
    const [job, batch] = activityRows(others[0], view.activities[0]);
    return { job, batch, more: others.slice(1) };
  }
  const result = last === null || last.active ? null : resultRows(last, jobs, files);
  if (result !== null) return { job: result[0], batch: result[1], more: [] };
  return { job: { ...IDLE_ROW, text: "Nothing running" }, batch: IDLE_ROW, more: [] };
}
