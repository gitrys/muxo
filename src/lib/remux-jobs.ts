import type { LibraryFile_Serialize, QuickEditBlocker, RemuxStarted } from "@/bindings";
import { joinAll, type ListJoin } from "@/lib/short-list";
import type { Work } from "@/lib/work";

/** One sentence about what starting the remux did. */
export function describeRemuxStarted(result: RemuxStarted, join: ListJoin = joinAll): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Remuxing ${result.queued} ${result.queued === 1 ? "file" : "files"}.`);
  }
  if (result.skipped.length > 0) {
    const list = join(result.skipped.map((s) => `${s.name} (${s.reason})`));
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file is ready to remux." : parts.join(" ");
}

/** One sentence about what starting Quick-Edit did. */
export function describeQuickEditStarted(result: RemuxStarted, join: ListJoin = joinAll): string {
  const parts: string[] = [];
  if (result.queued > 0) {
    parts.push(`Editing ${result.queued} ${result.queued === 1 ? "file" : "files"} in place.`);
  }
  if (result.skipped.length > 0) {
    const list = join(result.skipped.map((s) => `${s.name} (${s.reason})`));
    parts.push(`${result.skipped.length} skipped: ${list}.`);
  }
  return parts.length === 0 ? "No file can be edited in place." : parts.join(" ");
}

/** Why Quick-Edit cannot write the proposal, for the button's explanation. */
export const QUICK_EDIT_BLOCKER_TEXT: Record<QuickEditBlocker, string> = {
  external: "Subtitle files are added, which needs a remux.",
  removed: "Tracks are removed, which needs a remux.",
  moved: "Tracks are reordered, which needs a remux.",
  nothing: "Nothing to change: the file already has these values.",
};

/**
 * Where the dialog for the output folder starts (ta_01 point 7, #8): in the output folder chosen
 * so far, else in the folder of the file at hand; `undefined` leaves it to the system.
 */
export function outputDirDialogStart(outputDir: string | null, nearFile: string | null): string | undefined {
  if (outputDir !== null && outputDir !== "") return outputDir;
  if (nearFile === null) return undefined;
  const cut = Math.max(nearFile.lastIndexOf("/"), nearFile.lastIndexOf("\\"));
  if (cut <= 0) return undefined;
  // "C:\film.mkv" lies in "C:\", not in "C:".
  return nearFile.slice(0, cut).endsWith(":") ? nearFile.slice(0, cut + 1) : nearFile.slice(0, cut);
}

/**
 * What the remux button at the bottom takes (D125, D126): the selected files, a shown series or
 * season, or all ready files ("all" while one file is open, which has its own Remux, ta_01).
 */
export type RemuxScope = "selected" | "season" | "series" | "all" | "ready";

/** The files the remux button takes, and what it leaves out of the ones it stands for (D221). */
export type RemuxChoice = {
  /** The files the backend calls ready, in list order. */
  paths: string[];
  /** How many of them need review. */
  review: number;
  /** Left out: written already, being written, or without an analysis. */
  left: { done: number; busy: number; notAnalysed: number };
};

/**
 * One rule for a selection, a season, a series and all files (D221): the button takes what the
 * backend calls ready. A file that is done is written again only by its own "Remux again" or the
 * right-click menu, never because it is still selected.
 */
export function remuxChoice(candidates: readonly LibraryFile_Serialize[], work: Work): RemuxChoice {
  const ready = new Set(work.view.ready);
  const wanted = new Set(candidates.map((file) => file.path));
  const choice: RemuxChoice = {
    paths: work.view.ready.filter((path) => wanted.has(path)),
    review: 0,
    left: { done: 0, busy: 0, notAnalysed: 0 },
  };
  for (const file of candidates) {
    if (ready.has(file.path)) {
      if (file.facts.needsReview) choice.review += 1;
    } else if (work.locked(file.path)) choice.left.busy += 1;
    else if (work.of(file.path)?.state === "done") choice.left.done += 1;
    else choice.left.notAnalysed += 1;
  }
  return choice;
}

/** "3 done, 1 not analysed", or `null` when nothing is left out. */
function leftOutText({ done, busy, notAnalysed }: RemuxChoice["left"]): string | null {
  const parts = [
    done > 0 ? `${done} done` : null,
    busy > 0 ? `${busy} being written` : null,
    notAnalysed > 0 ? `${notAnalysed} not analysed` : null,
  ].filter((part) => part !== null);
  return parts.length === 0 ? null : parts.join(", ");
}

/** The tooltip of the remux button: what it leaves out and what to look at first; `undefined` for nothing to say. */
export function remuxButtonTitle({ paths, review, left }: RemuxChoice): string | undefined {
  const parts: string[] = [];
  const out = leftOutText(left);
  if (paths.length === 0 && out === null) return "No file is ready to remux.";
  if (review > 0) {
    parts.push(`${review} of ${paths.length} ${review === 1 ? "needs" : "need"} review: see “Review” above the file list.`);
  }
  if (out !== null) parts.push(`Left out: ${out}.`);
  if (left.done > 0) parts.push("To write a done file again, right-click it and choose Remux.");
  return parts.length === 0 ? undefined : parts.join(" ");
}

/** The words on the remux button at the bottom; `review`: how many of the files need review (D221). */
export function remuxButtonText(count: number, scope: RemuxScope, review = 0): string {
  if (count === 0) return "Nothing to remux";
  const toReview = review > 0 ? ` (${review} to review)` : "";
  switch (scope) {
    case "selected":
      return `Remux ${count} selected${toReview}`;
    case "season":
      return `Remux ${count} in season${toReview}`;
    case "series":
      return `Remux ${count} in series${toReview}`;
    // "Ready" is the filter's word for files with nothing to review, so it only stands without any.
    case "all":
      return review > 0 ? `Remux all ${count}${toReview}` : `Remux all ${count} ready`;
    case "ready":
      return review > 0 ? `Remux ${count}${toReview}` : `Remux ${count} ready`;
  }
}
