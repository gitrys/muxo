/**
 * What runs in the background and what stopped (D38): the bar at the bottom of Main shows what
 * runs, a toast tells what stopped. The backend says what that is (D83, D84); here only the
 * words are made.
 */
import type { Activity_Serialize, StoppedWork_Serialize, WorkView_Serialize } from "@/bindings";
import type { Notice } from "@/lib/toasts";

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
    case "silero":
      return { key: "silero", label: "Setting up silero", detail: waitingOr(activity, "Starting…"), progress, cancel };
  }
}

/** What runs now, in this order: remux, then the others as the backend lists them. */
export function activities(view: WorkView_Serialize): Activity[] {
  const running: Activity[] = [];
  const batch = view.batch;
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
  return [...running, ...view.activities.map(part)];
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
