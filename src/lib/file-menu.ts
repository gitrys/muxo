import type { FileActions_Serialize, LibraryFile_Serialize, QuickEditRefusal } from "@/bindings";
import { QUICK_EDIT_BLOCKER_TEXT } from "./remux-jobs";
import type { Work } from "./work";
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
  /** The original language can be set: none of the files waits for or is in a remux (D27). */
  originalLanguage: boolean;
  /** Files with an uncertain TMDB match to confirm (D185); the entry shows only with one. */
  confirmTmdb: string[];
  /** A single file that can take a subtitle file or be shown in its folder. */
  addSubtitle: boolean;
  reveal: boolean;
};

/** The entries, as the backend allows them for each file (D84); only the texts are made here. */
export function fileMenu(files: LibraryFile_Serialize[], work: Work): FileMenu {
  const allowed = (key: Exclude<keyof FileActions_Serialize, "quickEdit">) =>
    files.filter((f) => work.actions(f.path)?.[key] === true).map((f) => f.path);
  const single = files.length === 1 ? (files[0] ?? null) : null;
  const quickEdit = files.filter((f) => work.quickEditable(f.path)).map((f) => f.path);
  const singleActions = single === null ? undefined : work.actions(single.path);
  return {
    single,
    count: files.length,
    remux: allowed("remux"),
    quickEdit,
    quickEditWhy: quickEdit.length > 0 ? null : quickEditWhy(single !== null, singleActions?.quickEdit ?? null),
    reanalyze: allowed("reanalyse"),
    revert: allowed("revert"),
    originalLanguage: files.every((f) => !work.locked(f.path)),
    confirmTmdb: files.filter((f) => f.facts.tmdbUncertain).map((f) => f.path),
    addSubtitle: singleActions?.addSubtitle === true,
    reveal: singleActions?.reveal === true,
  };
}

function quickEditWhy(single: boolean, refusal: QuickEditRefusal | null): string {
  if (!single) return "None of these files can be edited in place.";
  switch (refusal?.reason) {
    case "busy":
      return "The file is being remuxed, edited in place or given an audio track.";
    case "notAnalysed":
      return "The file is not analysed yet.";
    case "blocked":
      return QUICK_EDIT_BLOCKER_TEXT[refusal.blocker];
    default:
      return "Not possible for this file.";
  }
}

/** The question before files leave the list from the context menu (D118). */
export function removeFilesQuestion(names: string[]): { title: string; description: string } {
  const one = names.length === 1 ? names[0] : undefined;
  return one !== undefined
    ? {
        title: `Remove ${one} from the list?`,
        description: "Its changes to the tracks and the subtitles added to it go. The file on disk stays as it is.",
      }
    : {
        title: `Remove ${names.length} files from the list?`,
        description: "Their changes to the tracks and the subtitles added to them go. The files on disk stay as they are.",
      };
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
