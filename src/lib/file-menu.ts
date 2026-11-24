import type { Job_Serialize, LibraryFile_Serialize } from "@/bindings";
import { isRemuxing, QUICK_EDIT_BLOCKER_TEXT, quickEditable, remuxOf } from "./remux-jobs";
import type { MultiSelection } from "./selection";

/**
 * The files a right-click on the row `path` acts on (D52), as in Explorer: the whole selection when
 * the row is part of it, else just that row, which then becomes the selection (`select`).
 */
export function rowMenuTargets(selection: MultiSelection, path: string): { paths: string[]; select: boolean } {
  const inSelection = selection.ids.size > 1 && selection.ids.has(path);
  return inSelection ? { paths: [...selection.ids], select: false } : { paths: [path], select: true };
}

/** What the context menu of the file list offers for `files` (D52); each list holds the paths it applies to. */
export type FileMenu = {
  /** The one file, for the entries that only make sense for one. */
  single: LibraryFile_Serialize | null;
  count: number;
  remux: string[];
  quickEdit: string[];
  /** Why no file can be edited in place, for the disabled entry's tooltip. */
  quickEditWhy: string | null;
  reanalyze: string[];
  /** Files with changes by hand to take back. */
  revert: string[];
  /** A single file that can take a subtitle file or be shown in its folder. */
  addSubtitle: boolean;
  reveal: boolean;
};

export function fileMenu(files: LibraryFile_Serialize[], jobs: Map<string, Job_Serialize>): FileMenu {
  const locked = (f: LibraryFile_Serialize) => isRemuxing(remuxOf(f, jobs.get(f.path)));
  const single = files.length === 1 ? (files[0] ?? null) : null;
  const quickEdit = quickEditable(files, jobs).map((f) => f.path);
  return {
    single,
    count: files.length,
    remux: files.filter((f) => f.status.status === "ready" && !locked(f)).map((f) => f.path),
    quickEdit,
    quickEditWhy: quickEdit.length > 0 ? null : quickEditWhy(single, single !== null && locked(single)),
    reanalyze: files.filter((f) => f.status.status !== "pending" && !locked(f)).map((f) => f.path),
    revert: files
      .filter((f) => f.status.status === "ready" && f.status.proposal.editCount > 0 && !locked(f))
      .map((f) => f.path),
    addSubtitle: single !== null && single.status.status !== "missing" && !locked(single),
    reveal: single !== null && single.status.status !== "missing",
  };
}

function quickEditWhy(single: LibraryFile_Serialize | null, locked: boolean): string {
  if (single === null) return "None of these files can be edited in place.";
  if (locked) return "The file is being remuxed or edited.";
  if (single.status.status !== "ready") return "The file is not analysed yet.";
  const blocker = single.status.proposal.quickEdit.blocker;
  return blocker === null ? "Not possible for this file." : QUICK_EDIT_BLOCKER_TEXT[blocker];
}

/** " (3)" after an entry that acts on several files; nothing for one. */
export function countSuffix(n: number): string {
  return n > 1 ? ` (${n})` : "";
}

/**
 * Resolves once no menu is in the page any more. A dialog opened from a menu waits for it: a menu
 * closing while a dialog opens can leave Radix's page lock (pointer-events: none) behind, as in the
 * old app (`menu-wait.ts`). At the latest after `maxMs`.
 */
export function afterMenuCloses(maxMs = 1000, stepMs = 25): Promise<void> {
  const started = Date.now();
  return new Promise((resolve) => {
    const check = () => {
      if (!document.querySelector('[role="menu"]') || Date.now() - started >= maxMs) resolve();
      else window.setTimeout(check, stepMs);
    };
    window.setTimeout(check, stepMs);
  });
}
